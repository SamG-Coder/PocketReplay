mod collision;
mod extensions;
mod gmk;
mod legacy;
mod package;
mod upgrade;
mod zlib;

use gm8exe::{asset::CodeAction, GameAssets, GameVersion};
use serde_json::json;
use wasm_bindgen::prelude::*;

const LIMIT: usize = 128 * 1024 * 1024;

#[wasm_bindgen]
pub struct Recovery {
    project: Vec<u8>,
    report: String,
}

#[wasm_bindgen]
impl Recovery {
    pub fn report(&self) -> String {
        self.report.clone()
    }
    pub fn take_project(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.project)
    }
}

#[wasm_bindgen]
pub fn convert(bytes: Vec<u8>) -> Result<Recovery, JsValue> {
    recover(bytes).map_err(|msg| JsValue::from_str(&msg))
}

pub fn recover(bytes: Vec<u8>) -> Result<Recovery, String> {
    if bytes.len() > LIMIT {
        return Err("Please choose a game under 128 MiB.".into());
    }
    if bytes.starts_with(b"PK\x03\x04") {
        return package::unpack(bytes);
    }
    single(bytes)
}

fn single(bytes: Vec<u8>) -> Result<Recovery, String> {
    if bytes.starts_with(&1234321u32.to_le_bytes()) {
        return package::project(bytes, vec![]);
    }
    if bytes.len() < 64 || !bytes.starts_with(b"MZ") {
        return Err(
            "Expected a Game Maker executable, a GMK / GM81 project, or a ZIP containing one."
                .into(),
        );
    }
    let pe = u32::from_le_bytes(bytes[60..64].try_into().unwrap()) as usize;
    if pe > bytes.len() - 24 || !bytes[pe..].starts_with(b"PE\0\0\x4c\x01") {
        return Err("This is not a 32-bit Game Maker executable.".into());
    }
    if bytes.get(1980000..1980008) == Some(b"\x91\xd5\x12\0\xbc\x02\0\0") {
        return legacy::gm7(&bytes);
    }
    if let Some(offset) = [700000usize, 800000, 1600000]
        .into_iter()
        .find(|&offset| bytes.get(offset..offset + 8) == Some(b"\x91\xd5\x12\0\x58\x02\0\0"))
    {
        return legacy::gm6(&bytes[offset..]);
    }
    if let Some(project) = legacy::classic::detect(&bytes) {
        return project;
    }
    // Avoid Rayon worker creation in a single-threaded wasm instance.
    let mut a = gm8exe::reader::from_exe(bytes, None::<fn(&str)>, true, false)
        .map_err(|e| format!("Could not read a Game Maker 8.0 or 8.1 game ({e})."))?;
    if a.room_order.is_empty()
        || a.room_order
            .iter()
            .any(|&i| !matches!(a.rooms.get(i as usize), Some(Some(_))))
    {
        return Err("Missing or invalid room order.".into());
    }
    let mut repaired = 0;
    let mut fix = |action: &mut CodeAction| {
        if action.action_kind == 7
            && action.execution_type == 2
            && (action.id, action.lib_id) != (603, 1)
        {
            action.id = 603;
            action.lib_id = 1;
            repaired += 1;
        }
    };
    for obj in a.objects.iter_mut().flatten() {
        for (_, actions) in obj.events.iter_mut().flatten() {
            actions.iter_mut().for_each(&mut fix);
        }
    }
    for timeline in a.timelines.iter_mut().flatten() {
        for (_, actions) in &mut timeline.moments {
            actions.iter_mut().for_each(&mut fix);
        }
    }
    let (version, ext) = match a.version {
        GameVersion::GameMaker8_0 => ("8.0", "gmk"),
        GameVersion::GameMaker8_1 => ("8.1", "gm81"),
    };
    let rooms: Vec<_> = a.room_order.iter().map(|&id| {
        let r = a.rooms[id as usize].as_ref().unwrap();
        json!({"id":id,"name":r.name.to_string(),"caption":r.caption.to_string(),
            "width":r.width,"height":r.height,"speed":r.speed,"instances":r.instances.len(),"tiles":r.tiles.len()})
    }).collect();
    macro_rules! names {
        ($list:ident) => {
            a.$list
                .iter()
                .flatten()
                .map(|x| x.name.to_string())
                .collect::<Vec<_>>()
        };
    }
    let report = json!({"version":version, "ext":ext, "id":a.game_id, "rooms":rooms, "repaired":repaired,
        "extensions":a.extensions.len(),"includedFiles":a.included_files.len(),
        "resources":{"Sprites":names!(sprites),"Objects":names!(objects),"Sounds":names!(sounds),
        "Backgrounds":names!(backgrounds),"Scripts":names!(scripts),"Fonts":names!(fonts),
        "Paths":names!(paths),"Timelines":names!(timelines)},
        "events":a.objects.iter().flatten().flat_map(|o| &o.events).map(Vec::len).sum::<usize>(),
        "midi":a.sounds.iter().flatten().any(|s| s.data.as_deref().is_some_and(|b| b.starts_with(b"MThd")))
    }).to_string();
    let project = write_project(&mut a).map_err(|e| e.to_string())?;
    if a.extensions.is_empty() {
        return Ok(Recovery { report, project });
    }
    let (mut p, v) =
        instance_format::read_project_versioned(&project).map_err(|e| e.to_string())?;
    let native = extensions::install(&mut p, &a.extensions);
    let bytes = instance_format::write_project(&p, v).map_err(|e| e.to_string())?;
    drop(p);
    let mut result = package::project(bytes, vec![])?;
    extensions::annotate(&mut result, native)?;
    Ok(result)
}

fn write_project(a: &mut GameAssets) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let v = a.version;
    gmk::write_header(&mut buf, v, a.game_id, a.guid)?;
    gmk::write_settings(&mut buf, &a.settings, a.ico_file_raw.take(), v)?;
    macro_rules! list {
        ($field:ident,$write:ident) => {
            gmk::write_asset_list(&mut buf, &a.$field, gmk::$write, v, false)?
        };
    }
    list!(triggers, write_trigger);
    gmk::write_timestamp(&mut buf)?;
    gmk::write_constants(&mut buf, &a.constants)?;
    list!(sounds, write_sound);
    list!(sprites, write_sprite);
    list!(backgrounds, write_background);
    list!(paths, write_path);
    list!(scripts, write_script);
    list!(fonts, write_font);
    list!(timelines, write_timeline);
    list!(objects, write_object);
    list!(rooms, write_room);
    gmk::write_room_editor_meta(&mut buf, a.last_instance_id, a.last_tile_id)?;
    gmk::write_included_files(&mut buf, &a.included_files)?;
    gmk::write_extensions(&mut buf, &a.extensions)?;
    gmk::write_game_information(&mut buf, &a.help_dialog)?;
    gmk::write_library_init_code(&mut buf, &a.library_init_strings)?;
    gmk::write_room_order(&mut buf, &a.room_order)?;
    gmk::write_resource_tree(&mut buf, a)?;
    Ok(buf)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_non_games() {
        for mut b in [vec![], vec![0; 200], b"MZ".to_vec(), vec![255; 100]] {
            if b.len() > 2 {
                b[..2].copy_from_slice(b"MZ");
            }
            assert!(recover(b).is_err());
        }
    }
    #[test]
    #[ignore = "Set GM_EXE to the local test game"]
    fn falling_in_style_ii() {
        let exe = std::fs::read(std::env::var_os("GM_EXE").unwrap()).unwrap();
        let r = recover(exe).unwrap();
        let (p, v) = instance_format::read_project_versioned(&r.project).unwrap();
        if let Some(file) = std::env::var_os("GM_BROWSER_PROJECT") {
            let browser_project =
                instance_format::read_project(&std::fs::read(file).unwrap()).unwrap();
            assert!(
                p == browser_project,
                "Browser project differs after decompression"
            );
        }
        assert_eq!(v.number(), 800);
        assert_eq!(p.room_order, [4, 2, 0, 1, 3, 5, 6, 7, 8, 9, 10, 11, 13, 15]);
        assert_eq!(p.objects.iter().flatten().count(), 34);
        assert_eq!(p.sprites.iter().flatten().count(), 34);
        assert_eq!(p.sounds.iter().flatten().count(), 3);
        assert_eq!(
            p.objects
                .iter()
                .flatten()
                .map(|o| o.events.len())
                .sum::<usize>(),
            57
        );
        assert_eq!(p.rooms[4].as_ref().unwrap().name, "menu");
        assert_eq!(p.rooms[0].as_ref().unwrap().instances.len(), 74);
    }
}
mod thumbnail;
