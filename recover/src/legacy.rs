//! Legacy standard Windows runners to an editable GM8 project.
//! Parse only resource data. Do not load the embedded DirectX helper.
use crate::{package, Recovery};
use flate2::read::ZlibDecoder;
use instance_format::*;
use std::io::Read;
pub(crate) mod classic;
type R<T> = Result<T, String>;
struct Reader<'a> {
    b: &'a [u8],
    p: usize,
    remaining: usize,
}
impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self {
            b,
            p: 0,
            remaining: 360 * 1024 * 1024,
        }
    }
    fn take(&mut self, n: usize) -> R<&'a [u8]> {
        let b = self
            .b
            .get(self.p..)
            .and_then(|s| s.get(..n))
            .ok_or_else(|| format!("Truncated legacy block at {}", self.p))?;
        self.p += n;
        Ok(b)
    }
    fn i(&mut self) -> R<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f(&mut self) -> R<f64> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn yes(&mut self) -> R<bool> {
        Ok(self.i()? != 0)
    }
    fn count(&mut self) -> R<usize> {
        let n = self.i()? as usize;
        if n > 250000 || n > self.b.len() / 4 {
            return Err(format!("Invalid count at {}", self.p));
        }
        Ok(n)
    }
    fn check(&mut self, v: i32) -> R<()> {
        let x = self.i()?;
        if x != v {
            return Err(format!(
                "Legacy section at {} expected {v}, found {x}",
                self.p - 4
            ));
        }
        Ok(())
    }
    fn block(&mut self) -> R<&'a [u8]> {
        let n = self.i()? as usize;
        self.take(n)
    }
    fn text(&mut self) -> R<String> {
        Ok(text::decode_cp1252(self.block()?))
    }
    fn inflate(&mut self) -> R<Vec<u8>> {
        let mut out = vec![];
        let max = self.remaining.min(192 * 1024 * 1024);
        ZlibDecoder::new(self.block()?)
            .take(max as u64 + 1)
            .read_to_end(&mut out)
            .map_err(|e| e.to_string())?;
        if out.len() > max {
            return Err("Legacy game exceeds memory budget".into());
        }
        self.remaining -= out.len();
        Ok(out)
    }
    fn list<T>(
        &mut self,
        section: i32,
        version: i32,
        mut f: impl FnMut(&mut Self, String) -> R<T>,
    ) -> R<Vec<Option<T>>> {
        self.check(section)?;
        let mut out = vec![];
        for _ in 0..self.count()? {
            if self.yes()? {
                let name = self.text()?;
                self.check(version)?;
                out.push(Some(f(self, name)?));
            } else {
                out.push(None);
            }
        }
        Ok(out)
    }
    fn picture(&mut self) -> R<RgbaImage> {
        self.check(540)?;
        if !self.yes()? {
            return Ok(RgbaImage::default());
        }
        let width = self.i()? as u32;
        let height = self.i()? as u32;
        let mut data = self.inflate()?;
        if width > 16384 || height > 16384 || width as usize * height as usize * 4 != data.len() {
            return Err("Invalid GM7 frame".into());
        }
        for c in data.chunks_exact_mut(4) {
            c.swap(0, 2);
        }
        Ok(RgbaImage {
            width,
            height,
            data,
        })
    }
    fn actions(&mut self) -> R<Vec<Action>> {
        self.check(400)?;
        let mut actions = vec![];
        for _ in 0..self.count()? {
            self.check(440)?;
            let mut a = Action {
                library_id: self.i()?,
                action_id: self.i()?,
                kind: self.i()?,
                may_be_relative: self.yes()?,
                is_question: self.yes()?,
                has_applies_to: self.yes()?,
                exe_type: self.i()?,
                function_name: self.text()?,
                code: self.text()?,
                argument_count: self.i()?,
                ..Default::default()
            };
            for _ in 0..self.count()? {
                a.arg_kinds.push(self.i()?);
            }
            a.applies_to = self.i()?;
            a.relative = self.yes()?;
            for _ in 0..self.count()? {
                a.args.push(self.text()?);
            }
            a.negate = self.yes()?;
            actions.push(a);
        }
        Ok(actions)
    }
    fn room(&mut self, name: String, version: i32) -> R<Room> {
        let caption = self.text()?;
        let (width, height) = (self.i()?, self.i()?);
        if version < 541 {
            self.take(if version >= 520 { 12 } else { 8 })?;
        }
        let mut m = Room {
            name,
            caption,
            width,
            height,
            speed: self.i()?,
            persistent: self.yes()?,
            background_color: self.i()? as u32,
            draw_background_color: self.yes()?,
            creation_code: self.text()?,
            backgrounds: vec![],
            views: vec![],
            ..Default::default()
        };
        for _ in 0..self.count()? {
            m.backgrounds.push(RoomBackground {
                visible: self.yes()?,
                is_foreground: self.yes()?,
                background: self.i()?,
                x: self.i()?,
                y: self.i()?,
                tile_h: self.yes()?,
                tile_v: self.yes()?,
                hspeed: self.i()?,
                vspeed: self.i()?,
                stretch: version >= 520 && self.yes()?,
            });
        }
        m.views_enabled = self.yes()?;
        for _ in 0..self.count()? {
            let (visible, view_x, view_y, view_w, view_h, port_x, port_y) = (
                self.yes()?,
                self.i()?,
                self.i()?,
                self.i()?,
                self.i()?,
                self.i()?,
                self.i()?,
            );
            m.views.push(View {
                visible,
                view_x,
                view_y,
                view_w,
                view_h,
                port_x,
                port_y,
                port_w: if version >= 541 { self.i()? } else { view_w },
                port_h: if version >= 541 { self.i()? } else { view_h },
                h_border: self.i()?,
                v_border: self.i()?,
                h_speed: self.i()?,
                v_speed: self.i()?,
                follow_object: self.i()?,
            });
        }
        for _ in 0..self.count()? {
            m.instances.push(Instance {
                x: self.i()?,
                y: self.i()?,
                object: self.i()?,
                id: self.i()?,
                creation_code: if version >= 500 {
                    self.text()?
                } else {
                    String::new()
                },
                locked: (500..541).contains(&version) && self.yes()?,
            });
        }
        for _ in 0..self.count()? {
            m.tiles.push(Tile {
                x: self.i()?,
                y: self.i()?,
                background: self.i()?,
                tile_x: self.i()?,
                tile_y: self.i()?,
                width: self.i()?,
                height: self.i()?,
                depth: self.i()?,
                id: self.i()?,
                locked: (520..541).contains(&version) && self.yes()?,
            });
        }
        if (500..541).contains(&version) {
            self.take(80)?;
        }
        Ok(m)
    }
}

// The script payload uses a separate legacy character map. Object and room
// code is already plain Windows-1252. Preserve unknown bytes in script strings.
fn script(data: &[u8]) -> String {
    let mut map = std::array::from_fn::<u8, 256, _>(|i| i as u8);
    for x in 9..=126 {
        let k = match x {
            119 => 1,
            122 => 2,
            125 => 5,
            9..=43 if x % 3 == 0 => (120 - x) / 2,
            9..=43 => x + 58 + usize::from(x % 3 == 2),
            44..=96 if x % 3 == 1 => (121 - x) / 2,
            44..=96 => x + 58 + usize::from(x % 3 == 0),
            _ if x % 3 == 2 => (122 - x) / 2,
            _ => x + 58 + usize::from(x % 3 == 1),
        };
        map[k] = x as u8;
    }
    text::decode_cp1252(
        &data
            .iter()
            .skip(4)
            .map(|&x| map[x as usize])
            .collect::<Vec<_>>(),
    )
}
fn assets(r: &mut Reader, p: &mut Project, six: bool) -> R<()> {
    p.sounds = r.list(400, 600, |s, name| {
        Ok(Sound {
            name,
            kind: s.i()?,
            file_type: s.text()?,
            file_name: s.text()?,
            data: if s.yes()? { Some(s.inflate()?) } else { None },
            effects: s.i()?,
            volume: s.f()?,
            pan: s.f()?,
            preload: s.yes()?,
            ..Default::default()
        })
    })?;
    p.sprites = r.list(400, 542, |s, name| {
        s.take(8)?;
        let mut a = Sprite {
            name,
            bbox_left: s.i()?,
            bbox_right: s.i()?,
            bbox_bottom: s.i()?,
            bbox_top: s.i()?,
            ..Default::default()
        };
        s.take(12)?;
        a.bbox_mode = s.i()?;
        a.collision_shape = i32::from(!s.yes()?);
        a.origin_x = s.i()?;
        a.origin_y = s.i()?;
        for _ in 0..s.count()? {
            a.frames.push(s.picture()?);
        }
        Ok(a)
    })?;
    p.backgrounds = r.list(400, 543, |s, name| {
        s.take(20)?;
        let mut b = Background {
            name,
            ..Default::default()
        };
        if s.yes()? {
            b.image = s.picture()?;
        }
        Ok(b)
    })?;
    paths(r, p, 530)?;
    scripts(r, p, false)?;
    p.fonts = r.list(540, 540, |s, name| {
        let f = Font {
            name,
            font_name: s.text()?,
            size: s.i()?,
            bold: s.yes()?,
            italic: s.yes()?,
            range_start: s.i()? as u16,
            range_end: s.i()?,
            ..Default::default()
        };
        s.take(6144 + 8)?;
        s.block()?;
        Ok(f)
    })?;
    timelines(r, p)?;
    objects(r, p, false)?;
    read_modern_rooms(r, p, six)
}
fn paths(r: &mut Reader, p: &mut Project, version: i32) -> R<()> {
    p.paths = r.list(420, version, |s, name| {
        let mut a = Path {
            name,
            connection_kind: s.i()?,
            closed: s.yes()?,
            precision: s.i()?,
            ..Default::default()
        };
        for _ in 0..s.count()? {
            a.points.push(PathPoint {
                x: s.f()?,
                y: s.f()?,
                speed: s.f()?,
            });
        }
        Ok(a)
    })?;
    Ok(())
}
fn scripts(r: &mut Reader, p: &mut Project, plain: bool) -> R<()> {
    p.scripts = r.list(400, 400, |s, name| {
        Ok(Script {
            name,
            code: if plain {
                s.text()?
            } else {
                script(&s.inflate()?)
            },
            ..Default::default()
        })
    })?;
    Ok(())
}
fn timelines(r: &mut Reader, p: &mut Project) -> R<()> {
    p.timelines = r.list(500, 500, |s, name| {
        let mut t = Timeline {
            name,
            ..Default::default()
        };
        for _ in 0..s.count()? {
            t.moments.push(Moment {
                step: s.i()?,
                actions: s.actions()?,
            });
        }
        Ok(t)
    })?;
    Ok(())
}
fn objects(r: &mut Reader, p: &mut Project, four: bool) -> R<()> {
    p.objects = r.list(400, if four { 400 } else { 430 }, |s, name| {
        let mut o = Object {
            name,
            sprite: s.i()?,
            solid: s.yes()?,
            visible: s.yes()?,
            depth: s.i()?,
            persistent: s.yes()?,
            parent: s.i()?,
            mask_sprite: s.i()?,
            ..Default::default()
        };
        if !four {
            s.check(10)?;
        }
        for event_type in 0..=if four { 8 } else { 10 } {
            loop {
                let number = s.i()?;
                if number < 0 {
                    break;
                }
                o.events.push(Event {
                    event_type,
                    number,
                    actions: if four {
                        classic::actions(s)?
                    } else {
                        s.actions()?
                    },
                });
            }
        }
        Ok(o)
    })?;
    Ok(())
}
fn read_modern_rooms(r: &mut Reader, p: &mut Project, six: bool) -> R<()> {
    p.rooms = r.list(420, 541, |s, name| s.room(name, 541))?;
    p.last_instance_id = r.i()?;
    p.last_tile_id = r.i()?;
    if !six {
        r.check(620)?;
        for _ in 0..r.count()? {
            r.check(620)?;
            let mut f = IncludedFile {
                file_name: r.text()?,
                original_path: r.text()?,
                original_file_chosen: r.yes()?,
                original_size: r.i()?,
                ..Default::default()
            };
            if r.yes()? {
                f.data = Some(r.inflate()?);
            }
            f.export_kind = r.i()?;
            f.export_folder = r.text()?;
            f.overwrite_existing = r.yes()?;
            f.free_memory_after_export = r.yes()?;
            f.remove_at_game_end = r.yes()?;
            p.included_files.push(f);
        }
    }
    r.check(600)?;
    r.take(8)?;
    p.game_info.window_caption = r.text()?;
    r.take(32)?;
    p.game_info.rtf = text::decode_cp1252(&r.inflate()?);
    r.check(500)?;
    for _ in 0..r.count()? {
        p.library_init_code.push(r.text()?);
    }
    r.check(if six { 540 } else { 700 })?;
    for _ in 0..r.count()? {
        p.room_order.push(r.i()?);
    }
    finish(p, false);
    Ok(())
}
fn finish(p: &mut Project, classic: bool) {
    crate::upgrade::upgrade(p, classic);
    for (k, i, n) in p.missing_from_tree() {
        if let Some(root) = p.resource_tree.iter_mut().find(|a| a.kind == k) {
            root.children.push(TreeNode::leaf(k, i, n));
        }
    }
}
pub fn gm7(bytes: &[u8]) -> R<Recovery> {
    let block = &bytes[1980000..];
    let dll = block
        .windows(9)
        .position(|a| a == b"D3DX8.dll")
        .ok_or("Unrecognised GM7 runner")?;
    let mut body = Reader::new(&block[dll + 9..]);
    body.block()?;
    let mut data = body.inflate()?;
    let mut r = Reader::new(&data);
    let n = r.count()?;
    let m = r.count()?;
    r.take(n * 4)?;
    let seed = r.i()? as u32;
    r.take(m * 4)?;
    let pos = r.p;
    let (_, inv) = gmk::make_table(seed);
    for (i, b) in data.iter_mut().enumerate().skip(pos) {
        *b = inv[*b as usize].wrapping_sub(i as u8);
    }
    let mut r = Reader::new(&data[pos..]);
    r.take(4)?;
    let mut p = Project {
        game_id: r.i()?,
        guid: r.take(16)?.try_into().unwrap(),
        ..Default::default()
    };
    let mut settings = Reader::new(&block[16..]);
    p.settings.start_fullscreen = settings.yes()?;
    p.settings.interpolate_pixels = settings.yes()?;
    p.settings.dont_draw_border = settings.yes()?;
    p.settings.display_cursor = settings.yes()?;
    p.settings.scaling = settings.i()?;
    settings.take(44)?;
    p.settings.let_esc_end_game = settings.yes()?;
    p.settings.treat_uninitialized_as_zero = true;
    // Constants follow the optional loading-bar and splash images in the runner header.
    let mut tail = Reader::new(
        block
            .get(104..dll.saturating_sub(4))
            .ok_or("Short GM7 settings")?,
    );
    let images = if tail.yes()? { 3 } else { 1 };
    for _ in 0..images {
        if tail.yes()? {
            tail.block()?;
        }
    }
    tail.take(28)?;
    for _ in 0..tail.count()? {
        p.constants.push(Constant {
            name: tail.text()?,
            value: tail.text()?,
        });
    }
    r.check(700)?;
    let count = r.count()?;
    let pos = pos + r.p;
    let mut cursor = std::io::Cursor::new(&mut data[pos..]);
    let mut extensions = Vec::new();
    for _ in 0..count {
        let ext = gm8exe::asset::extension::Extension::read(&mut cursor, true)
            .map_err(|e| format!("GM7 extension: {e}"))?;
        extensions.push(ext);
    }
    let pos = pos + cursor.position() as usize;
    let mut r = Reader::new(data.get(pos..).ok_or("Incomplete GM7 extension")?);
    assets(&mut r, &mut p, false)?;
    let native = crate::extensions::install(&mut p, &extensions);
    let mut result = emit(p, "7.0")?;
    crate::extensions::annotate(&mut result, native)?;
    Ok(result)
}

fn emit(p: Project, version: &str) -> R<Recovery> {
    let bytes = write_project(&p, FormatVersion::V800).map_err(|e| e.to_string())?;
    drop(p);
    let mut result = package::project(bytes, vec![])?;
    let mut report: serde_json::Value =
        serde_json::from_str(&result.report).map_err(|e| e.to_string())?;
    report["version"] = version.into();
    report["projectVersion"] = "8.0".into();
    result.report = report.to_string();
    Ok(result)
}

// GM6 carries individually compressed companion files up to the READY marker.
// Its embedded project uses a static byte lookup, unlike GM7's position offset.
pub fn gm6(block: &[u8]) -> R<Recovery> {
    let dll = block
        .windows(9)
        .position(|s| s == b"D3DX8.dll")
        .ok_or("Unrecognised GM6 runner")?;
    let mut outer = Reader::new(&block[dll + 9..]);
    outer.block()?;
    let mut p = Project::default();
    for n in 0..=4096 {
        let name = outer.text()?.replace('\\', "/");
        if name == "READY" {
            break;
        }
        if n == 4096 {
            return Err("Too many GM6 included files".into());
        }
        if name.contains(':')
            || name
                .split('/')
                .any(|s| s.is_empty() || s == "." || s == "..")
            || name.to_ascii_lowercase().ends_with(".dll")
        {
            outer.block()?;
            continue;
        }
        let file = outer.inflate()?;
        p.included_files.push(IncludedFile {
            file_name: name,
            original_file_chosen: true,
            original_size: file.len() as i32,
            data: Some(file),
            export_kind: 2,
            ..Default::default()
        });
    }
    let mut data = outer.inflate()?;
    let mut head = Reader::new(&data);
    head.check(1230600)?;
    let n = head.count()?;
    let m = head.count()?;
    head.take(n * 4)?;
    let (_, inv) = gmk::make_table(head.i()? as u32);
    head.take(m * 4 + 16)?;
    let start = head.p;
    for value in &mut data[start..] {
        *value = inv[*value as usize];
    }
    let mut r = Reader::new(&data[start..]);
    r.remaining = outer.remaining;
    r.check(1234321)?;
    r.check(600)?;
    r.take(4)?;
    p.game_id = r.i()?;
    p.guid = r.take(16)?.try_into().unwrap();
    r.check(600)?;
    p.settings.start_fullscreen = r.yes()?;
    p.settings.interpolate_pixels = r.yes()?;
    p.settings.dont_draw_border = r.yes()?;
    p.settings.display_cursor = r.yes()?;
    p.settings.scaling = r.i()?;
    r.take(44)?;
    p.settings.let_esc_end_game = r.yes()?;
    r.take(12)?;
    let images = if r.yes()? { 3 } else { 1 };
    for _ in 0..images {
        if r.yes()? {
            r.block()?;
        }
    }
    r.take(12)?;
    p.settings.display_errors = r.yes()?;
    p.settings.write_errors_to_log = r.yes()?;
    p.settings.abort_on_all_errors = r.yes()?;
    p.settings.treat_uninitialized_as_zero = r.yes()?;
    for _ in 0..r.count()? {
        p.constants.push(Constant {
            name: r.text()?,
            value: r.text()?,
        });
    }
    assets(&mut r, &mut p, true)?;
    // GM6 embeds one group of companions without per-file destinations.
    // Some runners unpack the entire group to temp_directory. ZIP extras
    // remain in the working directory and are attached after this step.
    if !p.included_files.is_empty()
        && data[start..]
            .windows(b"temp_directory".len())
            .any(|w| w == b"temp_directory")
    {
        for file in &mut p.included_files {
            file.export_kind = 1;
        }
    }
    emit(p, "6.0")
}
