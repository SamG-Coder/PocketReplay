use crate::{Recovery, LIMIT};
use instance_format::{self as fmt, FormatVersion::*};
use serde_json::json;
use std::io::{Cursor, Read};
use zip::ZipArchive;

pub fn project(data: Vec<u8>, extras: Vec<fmt::IncludedFile>) -> Result<Recovery, String> {
    let (mut p, mut v) =
        fmt::read_project_versioned(&data).map_err(|e| format!("Project reader: {e}"))?;
    let mut bytes = data;
    if !extras.is_empty() {
        p.included_files.extend(extras);
        if v == V701 {
            v = V800;
        }
        bytes = fmt::write_project(&p, v).map_err(|e| e.to_string())?;
    }
    if p.room_order.is_empty() {
        return Err("This project has no starting room.".into());
    }
    let mut rooms = Vec::new();
    for id in &p.room_order {
        let r = p
            .rooms
            .get(*id as usize)
            .and_then(Option::as_ref)
            .ok_or("Invalid room order")?;
        rooms.push(
            json!({"id":id,"name":r.name,"caption":r.caption,"width":r.width,"height":r.height,
            "speed":r.speed,"instances":r.instances.len(),"tiles":r.tiles.len()}),
        );
    }
    let (version, ext) = match v {
        V701 => ("7.0", "gmk"),
        V800 => ("8.0", "gmk"),
        V810 => ("8.1", "gm81"),
    };
    macro_rules! names {
        ($list:ident) => {
            p.$list
                .iter()
                .flatten()
                .map(|x| &x.name)
                .collect::<Vec<_>>()
        };
    }
    let report = json!({"version":version,"ext":ext,"id":p.game_id,"rooms":rooms,"repaired":0,
        "extensions":p.extension_packages.len(),"includedFiles":p.included_files.len(),
        "resources":{"Sprites":names!(sprites),"Objects":names!(objects),"Sounds":names!(sounds),
        "Backgrounds":names!(backgrounds),"Scripts":names!(scripts),"Fonts":names!(fonts),
        "Paths":names!(paths),"Timelines":names!(timelines)},
        "events":p.objects.iter().flatten().map(|o|o.events.len()).sum::<usize>(),
        "midi":fmt::web::uses_midi(&p)})
    .to_string();
    Ok(Recovery {
        project: bytes,
        report,
    })
}

type Archive = ZipArchive<Cursor<Vec<u8>>>;
fn read(z: &mut Archive, index: usize, left: &mut usize) -> Result<Vec<u8>, String> {
    let file = z.by_index(index).map_err(|e| e.to_string())?;
    if file.size() > *left as u64 {
        return Err("ZIP contents exceed 128 MiB.".into());
    }
    let mut buf = Vec::new();
    file.take(*left as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    *left = left
        .checked_sub(buf.len())
        .ok_or("ZIP expanded past its limit")?;
    Ok(buf)
}

// Never extract a ZIP to disk. Test project files first, then the largest EXEs.
// Only game data under the selected program's directory goes into the VFS.
pub fn unpack(data: Vec<u8>) -> Result<Recovery, String> {
    let mut z = ZipArchive::new(Cursor::new(data)).map_err(|e| format!("Invalid ZIP ({e})"))?;
    if z.len() > 4096 {
        return Err("This ZIP has more than 4,096 entries.".into());
    }
    let mut candidates = vec![];
    let mut resources = vec![];
    for i in 0..z.len() {
        let Ok(file) = z.by_index_raw(i) else {
            continue;
        };
        let path = file.name().replace('\\', "/");
        if path.starts_with("__MACOSX/")
            || path.contains(':')
            || path
                .split('/')
                .any(|s| s.is_empty() || s == "." || s == "..")
        {
            continue;
        }
        let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match ext.as_str() {
            "gmk" | "gm81" | "exe" | "gb1" | "g80" | "g70" => {
                candidates.push((ext == "exe", std::cmp::Reverse(file.size()), i, path))
            }
            "tga" | "script" | "chr" | "trn" | "cfg" | "mp3" | "wav" | "ogg" | "mid" | "midi"
            | "png" | "jpg" | "jpeg" | "bmp" | "gif" | "ini" | "dat" | "txt" | "xml" | "map"
            | "lvl" | "csv" | "gml" | "mod" | "obj" | "mtl" | "d3d" | "gmmod" | "wlv" | "mnc" => {
                resources.push((i, path))
            }
            // Some older projects kept recordings and scores in plain text
            // without a suffix. Keep the same path checks and expansion cap.
            _ if file.size() <= 1024 * 1024
                && path.rsplit('/').next().is_some_and(|s| !s.contains('.')) =>
            {
                resources.push((i, path))
            }
            _ => (),
        }
    }
    candidates.sort_unstable();
    let mut failure = String::from("No supported EXE, GMK or GM81 found in this ZIP.");
    let mut left = LIMIT;
    for (_, _, index, path) in candidates.into_iter().take(12) {
        let result = read(&mut z, index, &mut left).and_then(crate::single);
        let Ok(r) = result else {
            failure = result.err().unwrap();
            continue;
        };
        let prefix = path
            .rsplit_once('/')
            .map_or("", |(dir, _)| &path[..dir.len() + 1]);
        let mut extras = vec![];
        for (i, file) in resources {
            if let Some(name) = file.strip_prefix(prefix) {
                let data = read(&mut z, i, &mut left)?;
                if !name.rsplit('/').next().unwrap_or("").contains('.')
                    && !data
                        .iter()
                        .all(|b| b.is_ascii_graphic() || b.is_ascii_whitespace())
                {
                    continue;
                }
                extras.push(fmt::IncludedFile {
                    file_name: name.into(),
                    original_size: data.len() as i32,
                    original_file_chosen: true,
                    data: Some(data),
                    export_kind: 2,
                    ..Default::default()
                });
            }
        }
        if extras.is_empty() {
            return Ok(r);
        }
        let original: serde_json::Value =
            serde_json::from_str(&r.report).map_err(|e| e.to_string())?;
        let mut merged = project(r.project, extras)?;
        let mut info: serde_json::Value =
            serde_json::from_str(&merged.report).map_err(|e| e.to_string())?;
        for key in [
            "version",
            "repaired",
            "projectVersion",
            "extensions",
            "nativePackages",
        ] {
            info[key] = original[key].clone();
        }
        merged.report = info.to_string();
        return Ok(merged);
    }
    Err(format!("No playable game found in ZIP. {failure}"))
}
