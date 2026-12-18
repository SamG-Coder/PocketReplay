//! Small compatibility translations for the browser only. Do not change the
//! original recovered project or pass any extension path to the operating system.
use instance_format::{action_kind, arg_kind, Action, Object, Project, Script};

const ROUTES:&[(&str,&str,&str)]=&[
 ("make_color","pr_make_color","return make_color_rgb(argument0,argument1,argument2);"),
 // A room may assign the camera's path only after the Create event.
 ("path_add_point","pr_path_point","if argument0>=0 && path_exists(argument0) path_add_point(argument0,argument1,argument2,argument3);"),
 ("make_colour","pr_make_colour","return make_color_rgb(argument0,argument1,argument2);"),
 // Optional resources sometimes use a numeric INVALID sentinel for no path.
 ("file_exists","pr_file_exists",r#"if !is_string(argument0) return false;
     var lib; lib=string_lower(filename_name(argument0));
     if lib=="supersound.dll" or lib=="ultracrypt.dll" return true;
     return file_exists(argument0);"#),
 ("external_define","pr_browser_define",r#"
   if !variable_global_exists("pr_dll_count") global.pr_dll_count=0;
   var slot; slot=global.pr_dll_count;
   global.pr_dll_count+=1;
   global.pr_string_result[slot]=(argument3==ty_string);
   global.pr_browser_exports[slot]=string_lower(argument1);
   global.pr_browser_library[slot]=string_lower(filename_name(argument0));
   return slot;
 "#),
 ("external_call","pr_browser_call",include_str!("audio.gml")),
 // Some GM8 projects retained this one-argument collision helper.
 ("move_contact","pr_move_contact","move_contact_solid(argument0,-1);"),
 // The pre-handle text API used one global stream. Keep it inside the
 // same isolated browser filesystem as file_text_*.
 ("file_open_write","pr_open_write","global.pr_text_stream=file_text_open_write(argument0); return global.pr_text_stream;"),
 ("file_open_read","pr_open_read","global.pr_text_stream=file_text_open_read(argument0); return global.pr_text_stream;"),
 ("file_write_string","pr_write_string","file_text_write_string(global.pr_text_stream,argument0);"),
 ("file_write_real","pr_write_real","file_text_write_real(global.pr_text_stream,argument0);"),
 ("file_writeln","pr_writeln","file_text_writeln(global.pr_text_stream);"),
 ("file_close","pr_close","file_text_close(global.pr_text_stream); global.pr_text_stream=-1;"),
 ("file_read_string","pr_read_string","return file_text_read_string(global.pr_text_stream);"),
 ("file_read_real","pr_read_real","return file_text_read_real(global.pr_text_stream);"),
 ("file_readln","pr_readln","file_text_readln(global.pr_text_stream);"),
 ("file_eof","pr_eof","return file_text_eof(global.pr_text_stream);"),
 ("external_free","pr_browser_free","if variable_global_exists('pr_music') { if sound_exists(global.pr_music) sound_stop(global.pr_music); }"),
 // One local DirectPlay host. A session has a private shared-data table
 // and no peers. Never claim delivery to remote players or invent packets.
 ("mplay_init_tcpip","pr_lan_init",r#"global.pr_lan_open=true; global.pr_lan_host=false;
     show_message("Offline practice. Only this player can enter the session."); return true;"#),
 ("mplay_ipaddress","pr_lan_ip","return '127.0.0.1';"),
 ("mplay_connect_status","pr_lan_status","if !variable_global_exists('pr_lan_open') return 0; return global.pr_lan_open;"),
 ("mplay_session_create","pr_lan_create",r#"if !variable_global_exists('pr_lan_open') return false;
     if !global.pr_lan_open return false;
     global.pr_lan_host=true; global.pr_lan_name=argument2; return true;"#),
 ("mplay_session_status","pr_lan_active","if !variable_global_exists('pr_lan_host') return 0; return global.pr_lan_host;"),
 ("mplay_session_find","pr_lan_find","return 0;"),
 ("mplay_session_join","pr_lan_join","return false;"),
 ("mplay_player_find","pr_lan_players","if !variable_global_exists('pr_lan_host') return 0; return global.pr_lan_host;"),
 ("mplay_player_name","pr_lan_get_name","if !variable_global_exists('pr_lan_name') return ''; if argument0!=0 return ''; return global.pr_lan_name;"),
 ("mplay_data_write","pr_lan_write",r#"if !variable_global_exists('pr_lan_data') global.pr_lan_data=ds_map_create();
     if global.pr_lan_data<0 global.pr_lan_data=ds_map_create();
     if ds_map_exists(global.pr_lan_data,argument0) ds_map_replace(global.pr_lan_data,argument0,argument1);
     else ds_map_add(global.pr_lan_data,argument0,argument1); return true;"#),
 ("mplay_data_read","pr_lan_read",r#"if !variable_global_exists('pr_lan_data') return 0;
     if global.pr_lan_data<0 return 0;
     if ds_map_exists(global.pr_lan_data,argument0) return ds_map_find_value(global.pr_lan_data,argument0);
     return 0;"#),
 ("mplay_message_send","pr_lan_send","return false;"),
 ("mplay_message_send_guaranteed","pr_lan_ack","return false;"),
 ("mplay_message_receive","pr_lan_recv","return false;"),
 ("mplay_end","pr_lan_end",r#"if variable_global_exists('pr_lan_data') { if global.pr_lan_data>=0 ds_map_destroy(global.pr_lan_data); }
    global.pr_lan_data=-1; global.pr_lan_host=false; global.pr_lan_name=''; global.pr_lan_open=false;"#),
 ("part_system_depth","pr_browser_depth","if part_system_exists(argument0) part_system_depth(argument0,argument1);"),
 ("part_particles_clear","pr_clear_particles","if part_system_exists(argument0) part_particles_clear(argument0);"),
 ("part_system_destroy","pr_destroy_particles","if part_system_exists(argument0) part_system_destroy(argument0);"),
 ("part_system_clear","pr_clear_system","if part_system_exists(argument0) part_system_clear(argument0);"),
 ("part_emitter_destroy","pr_destroy_emitter","if part_system_exists(argument0) { if part_emitter_exists(argument0,argument1) part_emitter_destroy(argument0,argument1); }"),
 ("display_mouse_get_x","pr_look_x","if !variable_local_exists('pr_look_ready') return display_get_width()/2; return display_mouse_get_x();"),
 ("display_mouse_get_y","pr_look_y","if !variable_local_exists('pr_look_ready') return display_get_height()/2; return display_mouse_get_y();"),
 ("display_mouse_set","pr_look_set","pr_look_ready=true; display_mouse_set(argument0,argument1);")
];

fn identifier(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
// A legacy declaration could use whitespace between variables and omit
// the semicolon. Only rewrite complete lists on a single line.
fn declaration(bytes: &[u8], mut i: usize) -> Option<(usize, String)> {
    let mut list = Vec::new();
    loop {
        let start = i;
        while matches!(bytes.get(i), Some(b' ' | b'\t')) {
            i += 1;
        }
        if matches!(bytes.get(i), None | Some(b';' | b'\r' | b'\n'))
            || bytes[i..].starts_with(b"//")
        {
            return (list.len() > 1).then(|| (start, format!(" {}", list.join(", "))));
        }
        if start == i
            || !bytes
                .get(i)
                .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        {
            return None;
        }
        let name = i;
        while bytes.get(i).is_some_and(|&b| identifier(b)) {
            i += 1;
        }
        list.push(std::str::from_utf8(&bytes[name..i]).ok()?);
    }
}
#[derive(Default)]
struct Translate {
    has_move_contact: bool,
    default_zero: bool,
    deleted_scripts: std::collections::HashSet<usize>,
    used: std::collections::BTreeSet<usize>,
    libraries: std::collections::BTreeMap<String, String>,
    numeric_objects: std::collections::HashMap<String, usize>,
    shadowed_objects: std::collections::HashMap<String, usize>,
}
impl Translate {
    fn rewrite(&mut self, s: &mut String) {
        let recentres = s.contains("display_mouse_set")
            && s.contains("display_get_width")
            && s.contains("display_get_height");
        let bytes = s.as_bytes();
        let (mut i, mut prev) = (0, 0);
        let mut result = String::new();
        // Some legacy projects give an object and a sprite the same name.
        // The VM resolves the sprite first. Qualify direct object references
        // only, leaving sprite arguments, strings and local fields alone.
        let mut calls: Vec<(&str, usize, usize)> = Vec::new();
        while i < bytes.len() {
            let b = bytes[i];
            if !self.shadowed_objects.is_empty() {
                match b {
                    b'(' | b'[' => {
                        let name = s[..i]
                            .trim_end()
                            .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                            .next()
                            .unwrap_or("");
                        calls.push((if b == b'(' { name } else { "" }, 0, i + 1));
                    }
                    b',' => {
                        if let Some((_, n, at)) = calls.last_mut() {
                            *n += 1;
                            *at = i + 1;
                        }
                    }
                    b')' | b']' => {
                        calls.pop();
                    }
                    _ => {}
                }
            }
            if b == b'\'' || b == b'"' {
                i += 1;
                while i < bytes.len() && bytes[i] != b {
                    i += 1;
                }
                i += 1;
            } else if bytes[i..].starts_with(b"//") {
                i += s[i..].find(['\r', '\n']).unwrap_or(bytes.len() - i);
            } else if bytes[i..].starts_with(b"/*") {
                i += 2;
                i += s[i..].find("*/").map_or(bytes.len() - i, |n| n + 2);
            } else if (b == b',' && s[i + 1..].trim_start().starts_with([')', ';']))
                || (b == b';' && s[i + 1..].trim_start().starts_with(')'))
            {
                result.push_str(&s[prev..i]);
                i += 1;
                prev = i;
            } else if b.is_ascii_digit() && !self.numeric_objects.is_empty() {
                let start = i;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1
                }
                // A legacy object can literally be called "1". A numeric
                // literal (1.25) must remain a number. Only qualify members.
                if bytes.get(i) == Some(&b'.')
                    && bytes
                        .get(i + 1)
                        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                    && (start == 0 || !identifier(bytes[start - 1]) && bytes[start - 1] != b'.')
                {
                    if let Some(id) = self.numeric_objects.get(&s[start..i]) {
                        result.push_str(&s[prev..start]);
                        result.push_str(&format!("({id})"));
                        prev = i;
                    }
                }
            } else if b.is_ascii_alphabetic() || b == b'_' {
                let start = i;
                while i < bytes.len() && identifier(bytes[i]) {
                    i += 1;
                }
                let name = &s[start..i];
                // Some menu scripts use an assignment in place of the
                // alignment setter. Only accept a single alignment constant.
                if matches!(name, "draw_set_halign" | "draw_set_valign")
                    && s[..start]
                        .rsplit(['\n', '\r', ';', '{'])
                        .next()
                        .unwrap_or("")
                        .trim()
                        .is_empty()
                {
                    let rest = s[i..].trim_start_matches([' ', '\t']);
                    if let Some(rhs) = rest.strip_prefix('=') {
                        let value = rhs
                            .split(['\n', '\r', ';', '/'])
                            .next()
                            .unwrap_or("")
                            .trim();
                        if matches!(
                            value,
                            "fa_left"
                                | "fa_right"
                                | "fa_center"
                                | "fa_top"
                                | "fa_middle"
                                | "fa_bottom"
                        ) {
                            result.push_str(&s[prev..i]);
                            result.push_str(&format!("({value})"));
                            i = s.len() - rhs.len() + rhs.find(value).unwrap() + value.len();
                            prev = i;
                            continue;
                        }
                    }
                }
                if let Some(id) = self.shadowed_objects.get(name) {
                    let direct = calls.last().is_some_and(|&(func, index, at)| {
                        matches!(
                            (func, index),
                            (
                                "with"
                                    | "instance_exists"
                                    | "instance_number"
                                    | "instance_find"
                                    | "instance_change",
                                0
                            ) | (
                                "instance_create"
                                    | "place_meeting"
                                    | "instance_place"
                                    | "instance_nearest"
                                    | "instance_furthest"
                                    | "collision_point",
                                2
                            ) | (
                                "collision_line" | "collision_rectangle" | "collision_ellipse",
                                4
                            ) | ("collision_circle", 3)
                        ) && s[at..start].trim().is_empty()
                            && s[i..].trim_start().starts_with([',', ')'])
                    });
                    if direct
                        || (s[i..].trim_start().starts_with('.')
                            && !s[..start].trim_end().ends_with('.'))
                    {
                        result.push_str(&s[prev..start]);
                        result.push_str(&format!("({id})"));
                        prev = i;
                        continue;
                    }
                }
                if matches!(name, "var" | "globalvar") {
                    // Repair a wrapped final identifier in a comma list only
                    // when the joined spelling is assigned later in the script.
                    if let Some((head, tail)) = s[i..].split_once('\n') {
                        let head = head.trim_end_matches('\r');
                        if let Some((_, last)) = head.rsplit_once(',') {
                            if let Some((suffix, rest)) = tail.split_once(';') {
                                let valid = |w: &str| !w.is_empty() && w.bytes().all(identifier);
                                if suffix.len() == 1
                                    && valid(suffix)
                                    && valid(last)
                                    && head.split(',').all(|w| valid(w.trim()))
                                    && rest.lines().any(|l| {
                                        l.trim_start()
                                            .strip_prefix(&format!("{last}{suffix}"))
                                            .is_some_and(|v| v.trim_start().starts_with('='))
                                    })
                                {
                                    result.push_str(&s[prev..i]);
                                    result.push_str(head);
                                    i = s.len() - tail.len();
                                    prev = i;
                                    continue;
                                }
                            }
                        }
                    }
                    if let Some((end, decl)) = declaration(bytes, i) {
                        result.push_str(&s[prev..i]);
                        result.push_str(&decl);
                        i = end;
                        prev = i;
                    }
                } else if let Some(index) = ROUTES.iter().position(|r| r.0 == name) {
                    if self.has_move_contact && name == "move_contact" {
                        continue;
                    }
                    if (recentres || !name.starts_with("display_mouse_"))
                        && s[i..].trim_start().starts_with('(')
                    {
                        self.used.insert(index);
                        result.push_str(&s[prev..start]);
                        result.push_str(ROUTES[index].1);
                        prev = i;
                    }
                }
            } else {
                i += 1;
            }
        }
        if prev != 0 {
            result.push_str(&s[prev..]);
            *s = result;
        }
    }
    fn actions(&mut self, actions: &mut Vec<Action>) {
        group_conditions(actions);
        for a in actions {
            // In zero-default games, absent mode selectors are tested as
            // unset. Only fold a direct field equality against literal zero.
            if self.default_zero
                && a.has_applies_to
                && a.applies_to >= 0
                && a.function_name == "action_if_variable"
                && a.is_question
                && !a.negate
                && a.args.len() >= 3
                && a.args[1] == "0"
                && a.args[2] == "0"
                && a.args[0].starts_with(|c: char| c.is_ascii_alphabetic())
                && a.args[0].bytes().all(identifier)
                && !matches!(a.args[0].as_str(), "x" | "y")
            {
                let target = a.applies_to;
                let field = &a.args[0];
                a.args = vec![format!(
                    "!instance_exists({target}) || (({target}).{field} == 0)"
                )];
                a.arg_kinds = vec![arg_kind::EXPRESSION];
                a.argument_count = 1;
                a.function_name = "action_if".into();
                a.has_applies_to = false;
                a.applies_to = -1;
            }
            // Retain the statement slot (including in if/else blocks) when
            // a DnD call points into a deleted script slot. Existing scripts
            // with compilation failures must still report their errors.
            if a.function_name == "action_execute_script"
                && !a.is_question
                && a.args
                    .first()
                    .and_then(|s| s.parse::<usize>().ok())
                    .is_some_and(|i| self.deleted_scripts.contains(&i))
            {
                a.function_name.clear();
                a.exe_type = instance_format::exe_type::CODE;
                a.code = "{ }".into();
                a.argument_count = 0;
                a.args.clear();
                a.arg_kinds.clear();
                continue;
            }
            self.rewrite(&mut a.code);
            for (i, arg) in a.args.iter_mut().enumerate() {
                if a.kind == action_kind::CODE || a.arg_kinds.get(i) == Some(&arg_kind::EXPRESSION)
                {
                    self.rewrite(arg);
                }
            }
            // Drag-and-drop library code has its own evaluated arguments.
            // A normal Execute Code action instead sees the calling event's
            // arguments. Use the script call path for parameterised bodies so
            // the VM binds argument0..15 and argument_relative correctly.
            if a.exe_type == instance_format::exe_type::CODE
                && a.kind != action_kind::CODE
                && a.kind != action_kind::VARIABLE
                && a.argument_count > 0
                && !a.code.trim().is_empty()
            {
                let n = self.libraries.len();
                a.function_name = self
                    .libraries
                    .entry(std::mem::take(&mut a.code))
                    .or_insert_with(|| format!("pr_lib_action_{n}"))
                    .clone();
                a.exe_type = instance_format::exe_type::FUNCTION;
            }
        }
    }
}
// In legacy DnD a pair of adjacent variable tests may guard a block with
// a single alternate block. Keep separate nested else branches intact.
fn group_conditions(actions: &mut Vec<Action>) {
    fn end_of_group(a: &[Action], start: usize) -> Option<usize> {
        if a.get(start)?.kind != action_kind::BEGIN_GROUP {
            return None;
        }
        let mut depth = 0;
        for (i, act) in a.iter().enumerate().skip(start) {
            if act.kind == action_kind::BEGIN_GROUP {
                depth += 1;
            }
            if act.kind == action_kind::END_GROUP {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
        }
        None
    }
    fn test(a: &Action) -> Option<String> {
        if !a.is_question || a.args.len() < 3 {
            return None;
        }
        if a.function_name == "action_if_object" {
            if a.has_applies_to && a.applies_to != -1 {
                return None;
            }
            let id = a.args[0].trim().parse::<u32>().ok()?;
            let x = a.args[1].trim().parse::<i32>().ok()?;
            let y = a.args[2].trim().parse::<i32>().ok()?;
            let pos = if a.relative {
                format!("x+({x}),y+({y})")
            } else {
                format!("{x},{y}")
            };
            return Some(format!(
                "{}place_meeting({pos},{id})",
                if a.negate { "!" } else { "" }
            ));
        }
        if a.function_name != "action_if_variable" {
            return None;
        }
        let op = match a.args[2].as_str() {
            "0" => "==",
            "1" => "<",
            "2" => ">",
            _ => return None,
        };
        // A paired condition can use a controller's coordinate as the
        // first test and the calling instance's position as the second.
        // Qualify just a direct field against a literal to avoid moving
        // arbitrary expressions into a different execution context.
        let mut left = a.args[0].clone();
        let mut guard = String::new();
        if a.has_applies_to && a.applies_to != -1 {
            let target = a.applies_to;
            if target < 0
                || !matches!(left.trim(), "x" | "y")
                || a.args[1].trim().parse::<i32>().is_err()
            {
                return None;
            }
            left = format!("({target}).{}", left.trim());
            guard = format!("instance_exists({target}) && ");
        }
        Some(format!(
            "{guard}{}(({}) {op} ({}))",
            if a.negate { "!" } else { "" },
            left,
            a.args[1]
        ))
    }
    for i in (0..actions.len().saturating_sub(2)).rev() {
        let Some(left) = test(&actions[i]) else {
            continue;
        };
        let Some(right) = test(&actions[i + 1]) else {
            continue;
        };
        let Some(alt) = end_of_group(actions, i + 2) else {
            continue;
        };
        if !actions
            .get(alt)
            .is_some_and(|a| a.kind == action_kind::ELSE)
        {
            continue;
        }
        let Some(next) = end_of_group(actions, alt + 1) else {
            continue;
        };
        if actions
            .get(next)
            .is_some_and(|a| a.kind == action_kind::ELSE)
        {
            continue;
        }
        // A floor check can span several kinds of solid tiles. Keep all
        // consecutive tests in the guard of the single shared else branch.
        let mut start = i;
        let mut expr = format!("{left} && {right}");
        while start > 0 {
            let Some(prev) = test(&actions[start - 1]) else {
                break;
            };
            start -= 1;
            expr = format!("{prev} && {expr}");
        }
        let a = &mut actions[start];
        a.function_name = "action_if".into();
        a.has_applies_to = false;
        a.applies_to = -1;
        a.argument_count = 1;
        a.arg_kinds = vec![arg_kind::EXPRESSION];
        a.args = vec![expr];
        a.relative = false;
        a.negate = false;
        actions.drain(start + 1..=i + 1);
    }
}
// Old typewriter dialogs redraw and wait for a key synchronously. No input
// events can arrive while WASM is running. Forward the full unpaginated
// argument to the browser dialog. Keep choices out of the message path.
fn dialog_argument(code: &str) -> Option<u8> {
    // Match code tokens only. Some GM6 tutorials put a block comment
    // between the while condition, opening brace and io_handle call.
    let mut source = code;
    let mut body = String::new();
    while let Some(c) = source.chars().next() {
        if let Some(t) = source.strip_prefix("/*") {
            let Some((_, rest)) = t.split_once("*/") else {
                return None;
            };
            source = rest;
        } else if source.starts_with("//") {
            source = source.split_once(['\r', '\n']).map_or("", |(_, rest)| rest);
        } else if matches!(c, '\'' | '"') {
            let Some((_, rest)) = source[1..].split_once(c) else {
                return None;
            };
            source = rest;
            body.push_str("\"\"");
        } else {
            if !c.is_ascii_whitespace() {
                body.push(c);
            }
            source = &source[c.len_utf8()..];
        }
    }
    if !(!body.contains("return")
        && body.contains("string_length(text)")
        && body.contains("draw_text(")
        && body.contains("string_copy(")
        && body.contains("screen_refresh()")
        && body.contains("io_clear()"))
    {
        return None;
    }
    if body.contains("text=argument2;")
        && body.contains("while(1){io_handle()")
        && body.contains("keyboard_check(continue_key)")
        && body.contains("draw_sprite(continue_sprite,")
    {
        return Some(2);
    }
    ((body.contains("whileshowing=1{io_handle()") || body.contains("while(showing){io_handle()"))
        && body.contains("string(argument[0])")
        && body.contains("keyboard_check_pressed("))
    .then_some(0)
}

pub fn adapt(p: &mut Project) {
    let mut edits = Translate::default();
    edits.default_zero = p.settings.treat_uninitialized_as_zero;
    edits.deleted_scripts = p
        .scripts
        .iter()
        .enumerate()
        .filter_map(|(id, s)| s.is_none().then_some(id))
        .collect();
    edits.has_move_contact = p.scripts.iter().flatten().any(|s| s.name == "move_contact");
    let sprite_names: std::collections::HashSet<_> = p
        .sprites
        .iter()
        .flatten()
        .map(|s| s.name.as_str())
        .collect();
    for (id, o) in p.objects.iter().enumerate() {
        if let Some(o) = o {
            if o.name.parse::<u32>().is_ok() {
                edits.numeric_objects.insert(o.name.clone(), id);
            }
            if sprite_names.contains(o.name.as_str()) {
                edits.shadowed_objects.entry(o.name.clone()).or_insert(id);
            }
        }
    }
    for s in p.scripts.iter_mut().flatten() {
        // A synchronous yes/no typewriter uses its third argument for
        // text. Preserve the caller's branch via the browser confirm UI.
        if s.code.contains("io_handle()")
            && s.code.contains("keyboard_check(yes_key)")
            && s.code.contains("keyboard_check(no_key)")
            && s.code.contains("return (result)")
            && s.code.contains("text     = argument2;")
            && s.code.contains("while (1)")
        {
            s.code = "io_clear(); return show_question(string(argument2));".into();
            continue;
        }
        // Some legacy one-call DLL getters rely on the last call's return.
        if s.name.starts_with("get_body_") {
            let mut lines = s
                .code
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with("//"));
            if let Some(call) = lines.next() {
                if call.starts_with("external_call(")
                    && lines.next().is_none()
                    && call.matches(';').count() <= 1
                {
                    s.code = format!("return {call}");
                }
            }
        }
        if let Some(index) = s
            .code
            .contains("io_handle")
            .then(|| dialog_argument(&s.code))
            .flatten()
        {
            s.code = format!("io_clear(); show_message(string(argument{index}));");
            continue;
        }
        // The adapter provides the tracker API without installing a DLL.
        if s.name.eq_ignore_ascii_case("jbfmod_init")
            && s.code.to_ascii_lowercase().contains("jbfmod.dll")
        {
            s.code = s
                .code
                .replace("file_exists(DLL)", "true")
                .replace("file_exists('fmod.dll')", "true");
        }
        edits.rewrite(&mut s.code);
    }
    for s in p.rooms.iter_mut().flatten() {
        // A room has no instance to move. A standalone restore of its
        // previous position cannot affect any of the placed objects.
        if s.creation_code.split_whitespace().collect::<String>() == "x=xprevious;y=yprevious;" {
            s.creation_code.clear();
        }
        edits.rewrite(&mut s.creation_code);
        for inst in &mut s.instances {
            edits.rewrite(&mut inst.creation_code);
        }
    }
    for o in p.objects.iter_mut().flatten() {
        // A draw-only follower may outlive the instance it picked during
        // creation. Guard paired position reads after the target despawns.
        let targets: Vec<String> = o
            .events
            .iter()
            .filter(|e| e.event_type == 0)
            .flat_map(|e| &e.actions)
            .filter(|a| a.kind == action_kind::CODE)
            .filter_map(|a| a.args.first())
            .flat_map(|s| s.lines())
            .filter_map(|line| {
                let (name, rhs) = line.split_once('=')?;
                let name = name.trim();
                (!name.is_empty()
                    && name.bytes().all(identifier)
                    && rhs
                        .trim_start_matches([' ', '('])
                        .starts_with("instance_nearest(x,y,"))
                .then(|| name.to_owned())
            })
            .collect();
        for e in &mut o.events {
            if e.event_type == 8 {
                for a in e.actions.iter_mut().filter(|a| a.kind == action_kind::CODE) {
                    if let Some(code) = a.args.first_mut() {
                        for t in &targets {
                            if code.lines().any(|l| l.trim() == format!("x={t}.x"))
                                && code.lines().any(|l| l.trim() == format!("y={t}.y"))
                            {
                                *code = format!("if !instance_exists({t}) exit;\n{code}");
                            }
                        }
                    }
                }
            }
            edits.actions(&mut e.actions);
        }
    }
    for m in p
        .timelines
        .iter_mut()
        .flatten()
        .flat_map(|t| &mut t.moments)
    {
        edits.actions(&mut m.actions);
    }
    for (code, name) in edits.libraries {
        p.scripts.push(Some(Script {
            code,
            name,
            ..Default::default()
        }));
    }
    for index in edits.used {
        let (_, name, body) = ROUTES[index];
        let code = body.to_owned();
        p.scripts.push(Some(Script {
            name: name.to_string(),
            code,
            ..Default::default()
        }));
    }
    // The legacy runner gives room creation code a temporary self, even in
    // an empty room. Instance normally starts the code in a noone context.
    if let Some(room) = p
        .room_order
        .first()
        .and_then(|&id| p.rooms.get_mut(id as usize))
        .and_then(Option::as_mut)
    {
        if !room.creation_code.trim().is_empty() {
            let id = p.objects.len();
            p.objects.push(Some(Object {
                name: "pr_room_context".to_string(),
                visible: false,
                ..Default::default()
            }));
            room.creation_code = format!(
                "with(instance_create(0,0,{id})) {{\n{}\ninstance_destroy();\n}}",
                room.creation_code
            );
        }
    }
}
#[test]
fn alignment_assignments_are_limited_to_simple_setters() {
    let mut code="draw_set_halign = fa_left\n// draw_set_halign = fa_right\nif draw_set_halign == fa_left exit; draw_set_valign=fa_top;".to_owned();
    Translate::default().rewrite(&mut code);
    assert_eq!(code,"draw_set_halign(fa_left)\n// draw_set_halign = fa_right\nif draw_set_halign == fa_left exit; draw_set_valign(fa_top);");
}

#[test]
fn blocking_message_is_distinct_from_a_menu() {
    let typewriter_dialog = |code: &str| dialog_argument(code) == Some(0);
    let portrait = "text=argument2; draw_text(x,y,string_copy(text,1,string_length(text)));
    while(1) { io_handle(); if keyboard_check(continue_key) break;
    draw_sprite(continue_sprite,0,x,y); screen_refresh(); } io_clear()";
    assert_eq!(dialog_argument(portrait), Some(2));
    assert_eq!(
        dialog_argument(&format!("{portrait};return selection")),
        None
    );
    let display = "text=string(argument[0]); while(showing) { io_handle();
        draw_text(0,0,string_copy(text,1,string_length(text))); screen_refresh();
        if keyboard_check_pressed(vk_anykey) showing=false; } io_clear()";
    assert!(typewriter_dialog(display));
    assert!(typewriter_dialog(
        &display.replace(" { io", " /* return */ { // wait\n io")
    ));
    assert!(!typewriter_dialog(&format!(
        "/* {display} */ return choice"
    )));
    assert!(!typewriter_dialog(&format!("{display}; return choice")));
    assert!(!typewriter_dialog(
        "while (showing) { io_handle(); screen_refresh() }"
    ));
}
#[test]
fn object_arguments_disambiguate_duplicate_sprite_names() {
    let mut t = Translate::default();
    t.shadowed_objects.insert("dart".into(), 15);
    let mut s = "instance_create(max(x,y),a[1,2],dart); with (dart) a=dart.x;".to_string();
    t.rewrite(&mut s);
    assert_eq!(
        s,
        "instance_create(max(x,y),a[1,2],(15)); with ((15)) a=(15).x;"
    );
    let mut s = "sprite_index=dart; draw_sprite(dart,0,x,y); instance_create(x,y,global.dart); // with(dart)".to_string();
    let unchanged = s.clone();
    t.rewrite(&mut s);
    assert_eq!(s, unchanged);
}

#[test]
fn numeric_resource_qualifies_only_field_access() {
    let mut t = Translate::default();
    t.numeric_objects.insert("1".to_owned(), 3);
    let mut code = "1.x = 1.5; foo1.x='1.x'; // 1.y".to_string();
    t.rewrite(&mut code);
    assert_eq!(code, "(3).x = 1.5; foo1.x='1.x'; // 1.y");
}

#[test]
fn library_body_binds_its_own_arguments() {
    let mut t = Translate::default();
    let a = Action {
        code: "return argument0;".into(),
        exe_type: instance_format::exe_type::CODE,
        argument_count: 1,
        args: vec!["20".into()],
        ..Default::default()
    };
    let mut actions = vec![
        a.clone(),
        a.clone(),
        Action {
            kind: action_kind::CODE,
            ..a
        },
    ];
    t.actions(&mut actions);
    assert_eq!(t.libraries.len(), 1);
    assert_eq!(actions[0].exe_type, instance_format::exe_type::FUNCTION);
    assert_eq!(actions[0].function_name, actions[1].function_name);
    assert_eq!(actions[0].args, ["20"]);
    assert_eq!(actions[2].exe_type, instance_format::exe_type::CODE);
}

#[test]
fn only_combine_the_single_alternative() {
    let q = Action {
        function_name: "action_if_variable".into(),
        is_question: true,
        args: vec!["mode".into(), "1".into(), "0".into()],
        ..Default::default()
    };
    let kind = |kind| Action {
        kind,
        ..Default::default()
    };
    let yes = kind(action_kind::BEGIN_GROUP);
    let end = kind(action_kind::END_GROUP);
    let alt = kind(action_kind::ELSE);
    let mut single = vec![
        q.clone(),
        q,
        yes.clone(),
        end.clone(),
        alt.clone(),
        yes.clone(),
        end.clone(),
    ];
    let mut two = single.clone();
    let mut floor = single.clone();
    let tile = Action {
        function_name: "action_if_object".into(),
        is_question: true,
        relative: true,
        negate: true,
        args: vec!["5".into(), "0".into(), "2".into()],
        ..Default::default()
    };
    floor.splice(0..2, vec![tile; 4]);
    group_conditions(&mut floor);
    assert_eq!(
        floor[0].args[0]
            .matches("!place_meeting(x+(0),y+(2),5)")
            .count(),
        4
    );
    let mut targeted = single.clone();
    targeted[0].args[0] = "y".into();
    targeted[0].has_applies_to = true;
    targeted[0].applies_to = 65;
    group_conditions(&mut targeted);
    assert!(targeted[0].args[0].contains("instance_exists(65) && (((65).y)"));
    assert_eq!(targeted[0].applies_to, -1);
    two.extend([alt, yes, end]);
    group_conditions(&mut single);
    group_conditions(&mut two);
    assert_eq!(single.len(), 6);
    assert!(single[0].args[0].contains("&&"));
    assert_eq!(two.len(), 10);
}

#[test]
fn fixes_syntax_without_modifying_literals() {
    let mut wrapped = "var x1,c_dar\r\nk;\nc_dark=0;".to_string();
    Translate::default().rewrite(&mut wrapped);
    assert_eq!(wrapped, "var x1,c_dark;\nc_dark=0;");
    let mut source =
        "var x1 y2; // var x y;\nglobalvar one two; choose(1,2,); x1='external_call('".to_string();
    let mut t = Translate::default();
    t.rewrite(&mut source);
    assert_eq!(
        source,
        "var x1, y2; // var x y;\nglobalvar one, two; choose(1,2); x1='external_call('"
    );
    assert!(t.used.is_empty());
}

#[test]
fn legacy_declarations_stop_at_line_boundaries() {
    let mut code = "globalvar one two three\r\nvar a b // c\nvar x y=4\nvar end1 end2".to_owned();
    Translate::default().rewrite(&mut code);
    assert_eq!(
        code,
        "globalvar one, two, three\r\nvar a, b // c\nvar x y=4\nvar end1, end2"
    );
}

#[test]
fn legacy_for_loop_and_trailing_declaration_comma() {
    let mut code = "var a, b, ; for (a=0;a<4;a+=1;) b+=a;".to_owned();
    Translate::default().rewrite(&mut code);
    assert_eq!(code, "var a, b ; for (a=0;a<4;a+=1) b+=a;");
}
