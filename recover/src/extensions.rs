//! Convert the portable parts of a shipped extension into ordinary project
//! scripts and constants. Never load code from Windows DLLs.
use crate::Recovery;
use gm8exe::asset::extension::{Extension, FileKind};
use instance_format::{text, Constant, Project, Script};
use std::collections::{BTreeMap, HashSet};

pub fn annotate(result: &mut Recovery, native: Vec<String>) -> Result<(), String> {
    let mut report: serde_json::Value =
        serde_json::from_str(&result.report).map_err(|e| e.to_string())?;
    report["extensions"] = native.len().into();
    report["nativePackages"] = serde_json::json!(native);
    result.report = report.to_string();
    Ok(())
}

fn sections(source: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut name = None;
    for line in source.trim_matches('\0').lines() {
        if let Some(section) = line.trim_start().strip_prefix("#define") {
            name = section.split_whitespace().next();
        } else if let Some(n) = name {
            let body = out.entry(n.to_owned()).or_insert_with(String::new);
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}
pub fn install(p: &mut Project, extensions: &[Extension]) -> Vec<String> {
    let mut names = p
        .scripts
        .iter()
        .flatten()
        .map(|s| s.name.clone())
        .collect::<HashSet<_>>();
    let mut native = vec![];
    let mut initialize = String::new();
    for pkg in extensions {
        let package = pkg.name.to_string();
        p.extension_packages.retain(|n| *n != package);
        for file in &pkg.files {
            for c in &file.consts {
                p.constants.push(Constant {
                    name: c.name.to_string(),
                    value: c.value.to_string(),
                });
            }
            if file.kind == FileKind::DynamicLibrary && !native.contains(&package) {
                native.push(package.clone());
            }
            if file.kind == FileKind::DynamicLibrary {
                for function in &file.functions {
                    let name = function.name.to_string();
                    if let Some(body) = translated(&name) {
                        if names.insert(name.clone()) {
                            p.scripts.push(Some(Script {
                                name,
                                code: body.into(),
                                ..Default::default()
                            }));
                        }
                    }
                }
            }
            if file.kind != FileKind::GmlScript {
                continue;
            }
            let source = text::decode_cp1252(&file.contents);
            let mut code = sections(&source);
            for f in &file.functions {
                let alias = f.external_name.to_string();
                if let Some(body) = code.get(&alias).cloned() {
                    code.insert(f.name.to_string(), body);
                }
            }
            let init = file.initializer.to_string();
            if !init.is_empty() && code.contains_key(&init) {
                initialize.push_str(&format!("{init}();\n"));
            }
            for (name, code) in code {
                if !names.insert(name.clone()) {
                    continue;
                }
                p.scripts.push(Some(Script {
                    name,
                    code,
                    ..Default::default()
                }));
            }
        }
    }
    if !initialize.is_empty() {
        if let Some(room) = p
            .room_order
            .first()
            .and_then(|&n| p.rooms.get_mut(n as usize))
            .and_then(Option::as_mut)
        {
            room.creation_code = initialize + &room.creation_code;
        }
    }
    for (k, i, n) in p.missing_from_tree() {
        if let Some(root) = p.resource_tree.iter_mut().find(|a| a.kind == k) {
            root.children.push(instance_format::TreeNode::leaf(k, i, n));
        }
    }
    native
}

// Map the portable subset of sound extensions to the player's own browser
// audio API. Other native functions remain unavailable, with an explicit warning.
fn translated(name: &str) -> Option<&'static str> {
    Some(match name {
        "saud_load" => {
            r#"var file, slot, handle;
    if is_string(argument0) && file_exists(string(argument0)) {file=argument0; slot=argument1;} else {file=argument1; slot=argument0;}
    handle=sound_add(string(file),0,true);
    variable_global_set("pr_audio_"+string(slot),handle);
    return handle;"#
        }
        "saud_play" => r#"return sound_play(variable_global_get("pr_audio_"+string(argument0)));"#,
        "saud_loop" => r#"return sound_loop(variable_global_get("pr_audio_"+string(argument0)));"#,
        "saud_stop" => r#"sound_stop(variable_global_get("pr_audio_"+string(argument0)));"#,
        "saud_status" => {
            r#"return sound_isplaying(variable_global_get("pr_audio_"+string(argument0)));"#
        }
        "saud_close" => r#"sound_delete(variable_global_get("pr_audio_"+string(argument0)));"#,
        "saud_stop_all" | "saud_close_all" | "SS_Unload" => "sound_stop_all();",
        "SS_Init" => "sound_global_volume(1); return true;",
        "SS_LoadSound" => "return sound_add(argument0,0,true);",
        "SS_PlaySound" => "if sound_exists(argument0) return sound_play(argument0); return false;",
        "SS_LoopSound" => "if sound_exists(argument0) return sound_loop(argument0); return false;",
        "SS_StopSound" => "if sound_exists(argument0) sound_stop(argument0);",
        "SS_FreeSound" => "if sound_exists(argument0) sound_delete(argument0);",
        "SS_IsSoundPlaying" => "return sound_isplaying(argument0);",
        "SS_SetSoundVol" => "if sound_exists(argument0) sound_volume(argument0,argument1);",
        "SS_SetSoundPan" => "if sound_exists(argument0) sound_pan(argument0,argument1);",
        "wd_open_dialog_set_option" => "global.pr_open_options[argument0]=argument1;",
        "wd_open_dialog_set_folder" => "global.pr_open_folder=argument0;",
        "wd_open_dialog_set_filter" => "global.pr_open_filter=argument0;",
        "wd_open_dialog_set_file" => "global.pr_open_file=argument0;",
        "wd_open_dialog_get_file" => "return global.pr_open_file;",
        // The browser has no Windows printer context. Report cancellation
        // to callers, including the image-loading stage of print wrappers.
        "__pr_print_image_setfile"
        | "__pr_print_image_simple"
        | "__pr_print_image_scale"
        | "__pr_print_image_part"
        | "__pr_print_image_stretch"
        | "__pr_print_image_free" => "return false;",
        "__pr_print_dialog_show"
        | "__pr_printer_setup_dialog_show"
        | "__wd_open_dialog_show"
        | "__wd_save_dialog_show"
        | "__wd_open_picture_show"
        | "__wd_save_picture_show"
        | "__wd_color_dialog_show"
        | "__wd_font_dialog_show"
        | "__wd_find_dialog_show"
        | "__wd_find_dialog_show_pos"
        | "__wd_replace_dialog_show"
        | "__wd_replace_dialog_show_pos" => {
            "show_message('This Windows dialog is unavailable in the browser.'); return false;"
        }
        "__wd_message_simple" | "__wd_message_show" | "__wd_message_show_pos" => {
            "show_message(string(argument0)); return 1;"
        }
        "__wd_input_box" | "__wd_input_query" => {
            "return get_string(string(argument1),string(argument2));"
        }
        // The HRT extension measures microseconds. Millisecond deltas make
        // camera motion, gravity and walking about a thousand times too slow.
        "hrt_time_now" => "return current_time*1000;",
        "__hrt_marker_set" => {
            r#"var stamp; stamp=argument1;
            if argument_count<2 or argument2 stamp+=current_time*1000;
            variable_global_set("pr_marker_"+string(argument0),stamp); return stamp;"#
        }
        "hrt_time_delta" => {
            r#"var t, delta; t=current_time*1000;
            if !variable_global_exists('pr_previous_tick') global.pr_previous_tick=t;
            delta=t-global.pr_previous_tick; global.pr_previous_tick=t; return max(0,delta);"#
        }
        _ => return None,
    })
}
