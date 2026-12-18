//! GM7 builtins whose argument lists changed in GM8. Wrappers preserve
//! evaluation order, even for the old preload and precise-mask arguments.
use instance_format::*;
use std::collections::BTreeSet;

// Only the pre-GM6 runner uses the old drawing and sound signatures.
const CLASSIC: &[(&str, &str)] = &[
    ("draw_circle", ""),
    ("draw_ellipse", ""),
    ("draw_rectangle", ""),
    ("draw_sprite_ext", "draw_sprite_ext(argument0,argument1,argument2,argument3,argument4,argument5,0,c_white,argument6)"),
    ("draw_sprite_stretched_ext", "draw_sprite_stretched_ext(argument0,argument1,argument2,argument3,argument4,argument5,c_white,argument6)"),
    ("draw_polygon_begin", ""),
    ("draw_polygon_vertex", "draw_vertex(argument0,argument1)"),
    ("draw_polygon_end", ""),
    ("sound_add", "sound_add(argument0,argument1,argument3)"),
    // The browser follows room sizes and never changes desktop resolution.
    ("set_graphics_mode", "display_reset(false)"),
    ("screen_gamma", ""),
];
const SHIMS: &[(&str, &str)] = &[
    ("ord",""),
    // The browser keeps decoded resources resident across resolution changes.
    ("display_reset","display_reset(false)"),
    ("draw_text_sprite",""),
    ("sprite_restore","sprite_exists(argument0)"),
    ("background_restore","background_exists(argument0)"),
    ("sound_restore","sound_exists(argument0)"),
    ("sprite_set_precise","sprite_collision_mask(argument0,false,2,sprite_get_bbox_left(argument0),sprite_get_bbox_right(argument0),sprite_get_bbox_top(argument0),sprite_get_bbox_bottom(argument0),!argument1,0)"),
    ("sprite_get_precise","false"),
    ("move_contact", "move_contact_solid(argument0, -1)"),
    ("sprite_create_from_screen","sprite_create_from_screen(argument0,argument1,argument2,argument3,argument5,argument6,argument8,argument9)"),
    ("sprite_create_from_surface","sprite_create_from_surface(argument0,argument1,argument2,argument3,argument4,argument6,argument7,argument9,argument10)"),
    ("sprite_add_from_screen","sprite_add_from_screen(argument0,argument1,argument2,argument3,argument4,true,false)"),
    ("make_color","make_color_rgb(argument0,argument1,argument2)"),
    ("background_create_from_screen","background_create_from_screen(argument0,argument1,argument2,argument3,argument4,argument5)"),
    ("background_create_from_surface","background_create_from_surface(argument0,argument1,argument2,argument3,argument4,argument5,argument6)"),
    (
        "sprite_add",
        "sprite_add(argument0,argument1,argument3,argument4,argument6,argument7)",
    ),
    (
        "sprite_replace",
        "sprite_replace(argument0,argument1,argument2,argument4,argument5,argument7,argument8)",
    ),
    (
        "sprite_add_alpha",
        "sprite_add(argument0,argument1,false,false,argument4,argument5)",
    ),
    (
        "sprite_replace_alpha",
        "sprite_replace(argument0,argument1,argument2,false,false,argument5,argument6)",
    ),
    (
        "background_add",
        "background_add(argument0,argument1,argument2)",
    ),
    (
        "background_replace",
        "background_replace(argument0,argument1,argument2,argument3)",
    ),
    (
        "background_add_alpha",
        "background_add(argument0,false,false)",
    ),
    (
        "background_replace_alpha",
        "background_replace(argument0,argument1,false,false)",
    ),
("sprite_set_bbox_mode","sprite_collision_mask(argument0,false,argument1,sprite_get_bbox_left(argument0),sprite_get_bbox_right(argument0),sprite_get_bbox_top(argument0),sprite_get_bbox_bottom(argument0),0,0)"),
// GM7 supplies left, top, right, bottom. Instance's collision-mask
// builtin consumes the horizontal pair followed by the vertical pair.
("sprite_set_bbox","sprite_collision_mask(argument0,false,2,argument1,argument3,argument2,argument4,0,0)"),
];
#[derive(Default)]
struct Edits {
    used: BTreeSet<usize>,
    variable: bool,
    classic: bool,
}
#[test]
fn legacy_hit_box_axes_stay_together() {
    let mut p = Project::default();
    p.scripts.push(Some(Script {
        code: "sprite_set_bbox(portrait,0,0,127,159);".into(),
        ..Default::default()
    }));
    upgrade(&mut p, false);
    let shim = p
        .scripts
        .iter()
        .flatten()
        .find(|s| s.name == "pr_gm7_sprite_set_bbox")
        .unwrap();
    assert!(shim
        .code
        .contains("2,argument1,argument3,argument2,argument4,"));
}
impl Edits {
    fn change(&mut self, s: &mut String) {
        let bytes = s.as_bytes();
        let (mut i, mut prev) = (0, 0);
        let mut result = String::new();
        while i < bytes.len() {
            let b = bytes[i];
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
            } else if b.is_ascii_alphabetic() || b == b'_' {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let name = &s[start..i];
                if s[i..].trim_start().starts_with('(') {
                    let Some(index) = SHIMS
                        .iter()
                        .chain(CLASSIC.iter().filter(|_| self.classic))
                        .position(|(n, _)| *n == name)
                    else {
                        continue;
                    };
                    self.used.insert(index);
                } else if let Some(updated) = match (self.classic, name) {
                    // Projects ported to later runners still read this legacy
                    // property, including in draw events before any writes.
                    (_, "image_single") => Some("pr_classic_single"),
                    // Both GM6 and GM7 start timelines on assignment.
                    (_, "timeline_index") => Some("pr_classic_timeline"),
                    (true, "brush_style") => Some("global.pr_brush_style"),
                    (true, "brush_color") => Some("global.pr_brush_color"),
                    (true, "pen_color") => Some("global.pr_pen_color"),
                    (true, "bs_solid") => Some("0"),
                    (true, "bs_hollow") => Some("1"),
                    (true, "view_left") => Some("view_xview"),
                    (true, "view_top") => Some("view_yview"),
                    (true, "view_width") => Some("view_wview"),
                    (true, "view_height") => Some("view_hview"),
                    _ => None,
                } {
                    result.push_str(&s[prev..start]);
                    result.push_str(updated);
                    prev = i;
                    continue;
                } else if !(self.variable && name == "max")
                    && !matches!(name, "power" | "cos" | "sin" | "choose")
                {
                    continue;
                }
                result.push_str(&s[prev..start]);
                result.push_str("pr_gm7_");
                prev = start;
            } else {
                i += 1;
            }
        }
        if !result.is_empty() {
            result.push_str(&s[prev..]);
            *s = result;
        }
    }
    fn action(&mut self, a: &mut Action) {
        self.change(&mut a.code);
        for (i, s) in a.args.iter_mut().enumerate() {
            if matches!(a.kind, action_kind::CODE | action_kind::VARIABLE)
                || a.arg_kinds.get(i) == Some(&arg_kind::EXPRESSION)
            {
                self.change(s);
            }
        }
    }
}

pub fn upgrade(p: &mut Project, classic: bool) {
    let mut edits = Edits {
        classic,
        ..Edits::default()
    };
    edits.variable = p
        .objects
        .iter()
        .flatten()
        .flat_map(|o| &o.events)
        .flat_map(|e| &e.actions)
        .any(|a| {
            a.kind == action_kind::VARIABLE && a.args.first().is_some_and(|s| s.trim() == "max")
        });
    for s in p.scripts.iter_mut().flatten() {
        edits.change(&mut s.code);
    }
    for s in p.rooms.iter_mut().flatten() {
        edits.change(&mut s.creation_code);
        for i in &mut s.instances {
            edits.change(&mut i.creation_code);
        }
    }
    for e in p.objects.iter_mut().flatten().flat_map(|o| &mut o.events) {
        for a in &mut e.actions {
            edits.action(a);
        }
    }
    for m in p
        .timelines
        .iter_mut()
        .flatten()
        .flat_map(|t| &mut t.moments)
    {
        for a in &mut m.actions {
            edits.action(a);
        }
    }
    for index in edits.used {
        let &(name, call) = SHIMS.iter().chain(CLASSIC).nth(index).unwrap();
        let code = match name {
            "draw_circle" | "draw_rectangle" | "draw_ellipse" => {
                let points=if name=="draw_circle" {"argument0,argument1,argument2"} else {"argument0,argument1,argument2,argument3"};
                format!(r#"var saved; saved=draw_get_color();
                if (!variable_global_exists('pr_brush_style') || global.pr_brush_style!=1) {{
                    draw_set_color(c_white);
                    if variable_global_exists('pr_brush_color') draw_set_color(global.pr_brush_color);
                    {name}({points},false);
                }}
                draw_set_color(c_black);
                if variable_global_exists('pr_pen_color') draw_set_color(global.pr_pen_color);
                {name}({points},true);
                draw_set_color(saved);"#)
            }
            "draw_polygon_begin" => "global.pr_saved_polygon_color=draw_get_color(); if variable_global_exists('pr_brush_color') draw_set_color(global.pr_brush_color); draw_primitive_begin(pr_trianglefan);".into(),
            "draw_polygon_end" => "draw_primitive_end(); if variable_global_exists('pr_saved_polygon_color') draw_set_color(global.pr_saved_polygon_color);".into(),
            "screen_gamma" => "global.pr_display_rgb[0]=argument0; global.pr_display_rgb[1]=argument1; global.pr_display_rgb[2]=argument2;".into(),
            // Older projects read bytes back with ord(chr(n)). The newer
            // runtime returns the first UTF-8 byte for high characters.
            // Keep the ASCII path cheap for keyboard checks.
            "ord" => r#"var b, ch, i;
                b=ord(argument0);
                if b<128 return b;
                ch=string_char_at(argument0,1);
                for (i=128; i<256; i+=1) {
                    if chr(i)==ch return i;
                }
                return b;"#.into(),
            "draw_text_sprite" => {
                let spacing=if classic {"0"} else {"argument7"};
                format!("var f,saved; saved=draw_get_color(); draw_set_color(c_white); f=font_add_sprite(argument5,argument6,false,{spacing}); draw_set_font(f); draw_text_ext(argument0,argument1,argument2,argument3,argument4); draw_set_font(-1); font_delete(f); draw_set_color(saved);")
            }
            "sprite_set_precise" => format!(
                "variable_global_set('pr_mask_'+string(argument0),argument1); return {call};"
            ),
            "sprite_get_precise" => {
                // A sprite created at runtime defaults to a precise mask. For
                // imported resources retain their actual project setting.
                let mut code = String::from("var key; key='pr_mask_'+string(argument0); if variable_global_exists(key) return variable_global_get(key); switch(argument0) {case -1: ");
                for (i, sprite) in p.sprites.iter().enumerate() {
                    if sprite.as_ref().is_some_and(|s| s.collision_shape != 0) {
                        code.push_str(&format!("case {i}: "));
                    }
                }
                code.push_str("return false; } return true;");
                code
            }
            _ => format!("return {call};"),
        };
        p.scripts.push(Some(Script {
            name: format!("pr_gm7_{name}"),
            code,
            ..Default::default()
        }));
    }
}
#[test]
fn classic_shapes_preserve_modern_outline_argument() {
    let original = "draw_rectangle(1,2,3,4,false);";
    let mut current = original.to_owned();
    Edits::default().change(&mut current);
    assert_eq!(current, original);
    let mut old = "draw_ellipse(1,2,3,4); // draw_rectangle()".to_owned();
    Edits {
        classic: true,
        ..Default::default()
    }
    .change(&mut old);
    assert_eq!(old, "pr_gm7_draw_ellipse(1,2,3,4); // draw_rectangle()");
}

#[test]
fn disambiguates_legacy_fields_and_function_calls() {
    let mut s = "unit.choose=1; if choose=1 then frame=choose(2,3);".to_owned();
    Edits::default().change(&mut s);
    assert_eq!(
        s,
        "unit.pr_gm7_choose=1; if pr_gm7_choose=1 then frame=choose(2,3);"
    );
}

#[test]
fn avoids_comments_strings_and_function_calls() {
    let mut edits = Edits {
        variable: true,
        ..Edits::default()
    };
    let mut s = "max=max(maxspeed,background_add_alpha('max',true)); // max\n/* max */".to_string();
    edits.change(&mut s);
    assert_eq!(
        s,
        "pr_gm7_max=max(maxspeed,pr_gm7_background_add_alpha('max',true)); // max\n/* max */"
    );
    assert_eq!(edits.used.len(), 1);
}

#[test]
fn rewrite_at_first_character() {
    let mut edits = Edits::default();
    let mut s = String::from("sprite_add_alpha('sprite',4,0,0,0,0)");
    edits.change(&mut s);
    assert!(s.starts_with("pr_gm7_sprite_add_alpha("));
}
