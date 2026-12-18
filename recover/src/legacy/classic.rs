//! Game Maker 4.20 and 5.x Windows data sections. No native code is loaded.
//! These pre-DirectX formats carry a serialized project after the runner.
use super::*;

pub(crate) fn detect(bytes: &[u8]) -> Option<R<Recovery>> {
    for offset in [1_100_000, 1_250_000, 1_500_000] {
        let Some(block) = bytes.get(offset..) else {
            break;
        };
        let five = block.starts_with(&1230500u32.to_le_bytes());
        if !five && offset != 1_100_000 {
            continue;
        }
        let base = if five { 4 } else { 0 };
        let Some(seed) = block.get(base..base + 4) else {
            continue;
        };
        let seed = u32::from_le_bytes(seed.try_into().unwrap()) as usize % 254;
        let mut inv = std::array::from_fn::<_, 256, _>(|i| i as u8);
        for i in (1..=10000).rev() {
            let j = i * seed % 254 + 1;
            inv.swap(j, j + 1);
        }
        let raw = &block[base + 4..];
        let byte = |v: &u8| inv[*v as usize];
        let head: Vec<_> = raw.iter().take(300).map(byte).collect();
        let mut r = Reader::new(&head);
        if five && (r.i().is_err() || r.block().is_err()) {
            continue;
        }
        let pos = r.p;
        if r.i() != Ok(1234321) {
            continue;
        }
        let version = match r.i() {
            Ok(v @ (420 | 500 | 530)) => v,
            _ => continue,
        };
        let raw = &raw[pos..];
        let data: Vec<_> = raw.iter().map(byte).collect();
        return Some(read(&data, raw, version));
    }
    None
}

// Settings may contain a splash screen, icon and variable-length author
// information. Validate the sound table up to the next section before
// allocating or inflating any game resources.
fn sound_table(data: &[u8], version: i32) -> R<usize> {
    let plausible = |s: &[u8]| -> R<()> {
        let mut r = Reader::new(s);
        let n = r.count()?;
        if n > 16384 {
            return Err("sound count".into());
        }
        for _ in 0..n {
            match r.i()? {
                0 => continue,
                1 => {}
                _ => return Err("sound flag".into()),
            }
            r.block()?;
            r.check(version)?;
            if r.i()? >= 0 {
                r.block()?;
                r.block()?;
            }
            r.take(12)?;
        }
        r.check(400)
    };
    for (pos, v) in data
        .windows(4)
        .enumerate()
        .skip(80)
        .filter(|(_, s)| *s == 400i32.to_le_bytes())
        .take(4096)
    {
        if plausible(&data[pos + v.len()..]).is_ok() {
            return Ok(pos);
        }
    }
    Err("Unsupported classic sound table".into())
}

fn read(data: &[u8], raw: &[u8], version: i32) -> R<Recovery> {
    let mut r = Reader::new(data);
    let four = version == 420;
    let mut p = Project::default();
    r.take(12)?;
    p.game_id = r.i()?;
    p.guid = r.take(16)?.try_into().unwrap();
    r.check(version)?;
    p.settings.start_fullscreen = r.yes()?;
    p.settings.dont_draw_border = r.yes()?;
    p.settings.display_cursor = r.yes()?;
    p.settings.scaling = r.i()?;
    p.settings.treat_uninitialized_as_zero = true;
    let sv = if four { 400 } else { 440 };
    r.p = sound_table(data, sv)?;
    p.sounds = r.list(400, sv, |s, name| {
        let kind = s.i()?;
        let mut sound = Sound {
            name,
            kind,
            volume: 1.,
            ..Default::default()
        };
        if kind >= 0 {
            sound.file_type = s.text()?;
            sound.data = Some(if four {
                s.block()?.to_vec()
            } else {
                s.inflate()?
            });
        }
        s.take(8)?;
        sound.preload = s.yes()?;
        Ok(sound)
    })?;
    p.sprites = r.list(400, 400, |s, name| {
        s.take(8)?;
        let mut a = Sprite {
            name,
            bbox_left: s.i()?,
            bbox_right: s.i()?,
            bbox_bottom: s.i()?,
            bbox_top: s.i()?,
            ..Default::default()
        };
        let transparent = s.yes()?;
        a.bbox_mode = s.i()?;
        a.collision_shape = i32::from(!s.yes()?);
        s.take(8)?;
        a.origin_x = s.i()?;
        a.origin_y = s.i()?;
        for _ in 0..s.count()? {
            a.frames.push(picture(s, raw, transparent)?)
        }
        Ok(a)
    })?;
    p.backgrounds = r.list(400, 400, |s, name| {
        s.take(8)?;
        let transparent = s.yes()?;
        s.take(8)?;
        let mut a = Background {
            name,
            ..Default::default()
        };
        if s.yes()? {
            a.image = picture(s, raw, transparent)?
        }
        Ok(a)
    })?;
    let path_version = if version >= 530 { 530 } else { 420 };
    p.paths = r.list(420, path_version, |s, name| {
        let mut a = Path {
            name,
            connection_kind: s.i()?,
            closed: s.yes()?,
            precision: s.i()?,
            ..Default::default()
        };
        if path_version >= 530 {
            s.take(12)?;
        }
        for _ in 0..s.count()? {
            a.points.push(PathPoint {
                x: s.f()?,
                y: s.f()?,
                speed: s.f()?,
            });
        }
        Ok(a)
    })?;
    scripts(&mut r, &mut p, true)?;
    if !four {
        r.check(440)?;
        for _ in 0..r.count()? {
            r.check(0)?;
        }
        timelines(&mut r, &mut p)?;
    }
    objects(&mut r, &mut p, four)?;
    // Classic games can bind Escape to their own menus and cutscenes.
    // Do not let the newer runner intercept those presses and exit.
    if p.objects
        .iter()
        .flatten()
        .flat_map(|o| &o.events)
        .any(|e| matches!(e.event_type, 5 | 9 | 10) && e.number == 27 && !e.actions.is_empty())
    {
        p.settings.let_esc_end_game = false;
    }
    // Classic Draw events use a typeface and size directly. Intern them once
    // during import so no dynamic font allocation is needed for each frame.
    for action in p
        .objects
        .iter_mut()
        .flatten()
        .flat_map(|o| &mut o.events)
        .flat_map(|e| &mut e.actions)
        .chain(
            p.timelines
                .iter_mut()
                .flatten()
                .flat_map(|t| &mut t.moments)
                .flat_map(|m| &mut m.actions),
        )
    {
        if action.function_name == "action_highscore" {
            action.function_name = "action_highscore_show".into();
        }
        if !(four && action.action_id == 38
            || matches!(
                action.function_name.as_str(),
                "action_draw_font" | "action_draw_font_old"
            ))
            || action.args.len() < 5
        {
            continue;
        }
        let font_name = action.args[0].trim_matches('"').to_owned();
        let size = action.args[1].parse::<i32>().unwrap_or(12).clamp(1, 256);
        let bold = action.args[if four { 2 } else { 3 }] == "1";
        let italic = action.args[if four { 3 } else { 4 }] == "1";
        let color = action.args[if four { 4 } else { 2 }]
            .parse::<u32>()
            .unwrap_or(0)
            & 0xffffff;
        let id = p
            .fonts
            .iter()
            .position(|x| {
                x.as_ref().is_some_and(|f| {
                    f.font_name == font_name
                        && f.size == size
                        && f.bold == bold
                        && f.italic == italic
                })
            })
            .unwrap_or(p.fonts.len());
        if id == p.fonts.len() {
            p.fonts.push(Some(Font {
                name: format!("pr_classic_font_{id}"),
                font_name,
                size,
                bold,
                italic,
                range_start: 32,
                range_end: 126,
                ..Default::default()
            }));
        }
        action.kind = action_kind::CODE;
        action.exe_type = exe_type::CODE;
        action.function_name.clear();
        action.argument_count = 1;
        action.args = vec![format!("draw_set_font({id}); draw_set_color({color});")];
        action.arg_kinds = vec![arg_kind::EXPRESSION];
    }
    let rv = version.min(520);
    p.rooms = r.list(420, rv, |s, name| s.room(name, rv))?;
    p.last_instance_id = r.i()?;
    p.last_tile_id = r.i()?;
    r.check(if four { 400 } else { 430 })?;
    r.take(if four { 4 } else { 8 })?;
    p.game_info.rtf = r.text()?;
    if !four {
        r.check(500)?;
        for _ in 0..r.count()? {
            p.library_init_code.push(r.text()?);
        }
    }
    r.check(if four { 420 } else { 500 })?;
    for _ in 0..r.count()? {
        let id = r.i()?;
        if p.rooms.get(id as usize).is_none_or(Option::is_none) {
            return Err(format!("Invalid classic room {id}"));
        }
        p.room_order.push(id);
    }
    finish(&mut p, true);
    emit(
        p,
        match version {
            420 => "4.20",
            500 => "5.0",
            _ => "5.3",
        },
    )
}

fn picture(r: &mut Reader, raw: &[u8], transparent: bool) -> R<RgbaImage> {
    let mode = r.i()?;
    let mut image = match mode {
        -1 => return Ok(RgbaImage::default()),
        1 | 2 => {
            // The GM4 bitmap stream bypasses the project byte mapping.
            let mut stream = Reader::new(&raw[r.p..]);
            let palette = if mode == 2 {
                let n = stream.count()?;
                Some(stream.take(n * 3)?)
            } else {
                None
            };
            let (w, h) = (stream.i()? as usize, stream.i()? as usize);
            let mut img = allocate(r, w, h)?;
            for row in img.data.chunks_exact_mut(w * 4) {
                let n = stream.count()?;
                if n > w {
                    return Err("Too many classic bitmap runs".into());
                }
                let counts = stream.take(n)?;
                let mut x = 0;
                for &count in counts {
                    let bgr = if let Some(pal) = palette {
                        let i = stream.take(1)?[0] as usize * 3;
                        pal.get(i..i + 3).ok_or("Invalid palette entry")?
                    } else {
                        stream.take(3)?
                    };
                    let end = x + count as usize * 4;
                    for px in row
                        .get_mut(x..end)
                        .ok_or("Bitmap run exceeds row")?
                        .chunks_exact_mut(4)
                    {
                        px.copy_from_slice(&[bgr[2], bgr[1], bgr[0], 255]);
                    }
                    x = end;
                }
                if x != w * 4 {
                    return Err("Short bitmap scanline".into());
                }
            }
            r.p += stream.p;
            img
        }
        10 => {
            let bytes = r.inflate()?;
            let mut bmp = Reader::new(&bytes);
            if bmp.take(2)? != b"BM" {
                return Err("Invalid classic BMP".into());
            }
            bmp.take(8)?;
            let offset = bmp.i()? as usize;
            bmp.check(40)?;
            let w = bmp.i()? as usize;
            let h = bmp.i()? as usize;
            let depth = bmp.i()? >> 16;
            if !matches!(depth, 24 | 32) {
                return Err(format!("Unsupported {depth}-bit BMP"));
            }
            bmp.check(0)?;
            let mut img = allocate(r, w, h)?;
            let step = depth as usize / 8;
            let stride = (w * step + 3) & !3;
            bmp.p = offset;
            for row in img.data.chunks_exact_mut(w * 4).rev() {
                let src = bmp.take(stride)?;
                for (px, bgr) in row.chunks_exact_mut(4).zip(src.chunks_exact(step)) {
                    px.copy_from_slice(&[bgr[2], bgr[1], bgr[0], 255]);
                }
            }
            img
        }
        _ => return Err(format!("Unknown classic bitmap type {mode} at {}", r.p)),
    };
    if transparent {
        let k = image.data.len() - image.width as usize * 4;
        let key = [image.data[k], image.data[k + 1], image.data[k + 2]];
        for px in image.data.chunks_exact_mut(4) {
            if px[..3] == key {
                px[3] = 0
            }
        }
    }
    Ok(image)
}
fn allocate(r: &mut Reader, w: usize, h: usize) -> R<RgbaImage> {
    if w == 0 || h == 0 || w > 16384 || h > 16384 || w * h > r.remaining / 4 {
        return Err("Invalid classic bitmap dimensions".into());
    }
    r.remaining -= w * h * 4;
    Ok(RgbaImage {
        width: w as u32,
        height: h as u32,
        data: vec![0; w * h * 4],
    })
}

/// GM4 stored numeric palette commands without the later library metadata.
pub(super) fn actions(r: &mut Reader) -> R<Vec<Action>> {
    r.check(400)?;
    let mut list = vec![];
    for _ in 0..r.count()? {
        r.check(400)?;
        let id = r.i()?;
        let mut a = Action {
            library_id: 1,
            action_id: id,
            applies_to: r.i()?,
            has_applies_to: true,
            may_be_relative: true,
            relative: r.yes()?,
            exe_type: exe_type::FUNCTION,
            ..Default::default()
        };
        r.check(8)?;
        for _ in 0..8 {
            a.args.push(r.text()?);
        }
        a.arg_kinds = vec![arg_kind::EXPRESSION; 8];
        let (function, n) = match id {
            1 => {
                a.arg_kinds[0] = arg_kind::STRING;
                ("move", 2)
            }
            2 => ("reverse_xdir", 0),
            3 => ("reverse_ydir", 0),
            4 => ("move_to", 2),
            9 => ("set_gravity", 2),
            12 => ("set_alarm", 2),
            14 => ("kill_object", 0),
            15 => ("change_object", 2),
            19 => ("restart_game", 0),
            20 => ("highscore_show", 0),
            21 => ("another_room", 2),
            26 => {
                a.is_question = true;
                a.args[2] = "1".into();
                ("if_number", 3)
            }
            28 => {
                // Position-free question. The two coordinates may be relative.
                a.is_question = true;
                ("if_empty", 3)
            }
            30 => {
                a.is_question = true;
                ("if", 1)
            }
            31..=33 => {
                a.kind = match id {
                    31 => action_kind::ELSE,
                    32 => action_kind::BEGIN_GROUP,
                    _ => action_kind::END_GROUP,
                };
                a.exe_type = exe_type::NONE;
                ("", 0)
            }
            34 | 35 => {
                a.kind = if id == 34 {
                    action_kind::CODE
                } else {
                    action_kind::VARIABLE
                };
                a.exe_type = exe_type::CODE;
                ("", id - 33)
            }
            37 => ("draw_text", 3),
            38 => ("set_font", 4),
            42 => ("next_room", 1),
            50 => ("move_point", 3),
            54 => ("draw_background", 4),
            66 => continue,
            67 => ("path", 4),
            _ => return Err(format!("Unsupported Game Maker 4 action {id}")),
        };
        if !function.is_empty() {
            a.function_name = format!("action_{function}");
        }
        a.argument_count = n;
        list.push(a);
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_scanlines_keep_order_and_use_lower_left_as_color_key() {
        // Two rows of three pixels, one solid run above two different runs.
        let mut raw = vec![
            2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 255, 255, 0, 0, 3, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, 3, 0,
            2, 0, 0, 0, 1, 2, 1, 0,
        ];
        let mut r = Reader::new(&raw);
        let image = picture(&mut r, &raw, true).unwrap();
        assert_eq!(r.p, raw.len());
        assert_eq!(&image.data[..4], &[255, 0, 0, 255]);
        assert_eq!(&image.data[12..16], &[0, 0, 255, 0]);
        assert_eq!(&image.data[20..], &[255, 0, 0, 255]);
        raw[26] = 4; // malformed run past right edge
        assert!(picture(&mut Reader::new(&raw), &raw, true).is_err());
        assert!(picture(&mut Reader::new(&raw[..19]), &raw[..19], true).is_err());
    }
    #[test]
    fn classic_collision_question_keeps_both_offsets() {
        let mut b = Vec::new();
        for x in [400i32, 1, 400, 28, -1, 1, 8] {
            b.extend(x.to_le_bytes())
        }
        for x in [b'0', b'3', b'0', b'0', b'0', b'0', b'0', b'0'] {
            b.extend(1i32.to_le_bytes());
            b.push(x);
        }
        let a = actions(&mut Reader::new(&b)).unwrap().remove(0);
        assert!(a.is_question && a.relative);
        assert_eq!(a.function_name, "action_if_empty");
        assert_eq!(&a.args[..2], ["0", "3"]);
    }
}
