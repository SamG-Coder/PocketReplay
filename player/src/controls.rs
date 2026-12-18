//! Infer physical keyboard codes from GM events, action arguments and common
//! GML calls. Dynamic expressions stay available via the player's key editor.
use instance_format::{Action, Project};
use std::collections::BTreeSet;

#[derive(Default)]
struct Keys {
    keys: BTreeSet<u8>,
    mouse: bool,
}
impl Keys {
    fn add(&mut self, k: i32) {
        if matches!(k,8|9|13|16..=18|27|32..=40|45..=46|48..=57|65..=90|96..=123) {
            self.keys.insert(k as u8);
        }
    }
    fn code(&mut self, code: &str) {
        let lower = code.to_ascii_lowercase();
        let code = lower.as_str();
        self.mouse |= code.contains("mouse_");
        let names = [
            ("left", 37),
            ("up", 38),
            ("right", 39),
            ("down", 40),
            ("space", 32),
            ("enter", 13),
            ("shift", 16),
            ("control", 17),
            ("escape", 27),
            ("alt", 18),
            ("backspace", 8),
            ("tab", 9),
            ("delete", 46),
            ("home", 36),
            ("end", 35),
        ];
        for part in code.split("vk_").skip(1) {
            let token = part
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or("");
            if let Some((_, k)) = names.iter().find(|(name, _)| token == *name) {
                self.add(*k);
            }
            if let Some(n) = token
                .strip_prefix('f')
                .and_then(|s| s.parse::<i32>().ok())
                .filter(|n| (1..=12).contains(n))
            {
                self.add(111 + n);
            }
        }
        // Many games feed keyboard_check a configurable variable. Pick up
        // default bindings, including multiple assignments on one line.
        for (at, _) in code.match_indices('=') {
            let name = code[..at]
                .trim_end_matches([' ', ':', '\t'])
                .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or("");
            if !(name.starts_with("k_")
                || name.starts_with("key_")
                || name.ends_with("_key")
                || name.starts_with("opkeybtn_"))
            {
                continue;
            }
            let arg = code[at + 1..].trim_start();
            if let Some(s) = arg
                .strip_prefix("ord(")
                .or_else(|| arg.strip_prefix("pr_gm7_ord("))
            {
                let s = s.trim_start().as_bytes();
                if s.len() >= 3 && matches!(s[0], b'\'' | b'"') && s[2] == s[0] {
                    self.add(s[1].to_ascii_uppercase() as i32);
                }
            } else if let Some(s) = arg.split(|c: char| !c.is_ascii_digit()).next() {
                if let Ok(k) = s.parse() {
                    self.add(k);
                }
            }
        }
        for part in code.split("keyboard_check").skip(1) {
            if let Some((_, arg)) = part.split_once('(') {
                let arg = arg.trim_start();
                if let Some(s) = arg
                    .strip_prefix("ord")
                    .or_else(|| arg.strip_prefix("pr_gm7_ord"))
                    .and_then(|s| s.trim_start().strip_prefix('('))
                {
                    if let Some(c) = s.trim().trim_start_matches(['\'', '"']).as_bytes().first() {
                        self.add(c.to_ascii_uppercase() as i32);
                    }
                } else if let Ok(k) = arg.split(')').next().unwrap_or("").trim().parse() {
                    self.add(k);
                }
            }
        }
    }
    fn actions(&mut self, actions: &[Action]) {
        for a in actions {
            self.code(&a.code);
            for arg in &a.args {
                self.code(arg);
            }
            if a.function_name.contains("keyboard") || a.function_name == "action_if_key" {
                if let Some(k) = a.args.first().and_then(|s| s.parse().ok()) {
                    self.add(k);
                }
            }
        }
    }
}
pub fn detect(p: &Project) -> String {
    let mut result = Keys::default();
    for o in p.objects.iter().flatten() {
        for e in &o.events {
            match e.event_type {
                5 | 9 | 10 => result.add(e.number),
                6 => result.mouse = true,
                _ => (),
            }
            result.actions(&e.actions);
        }
    }
    for t in p.timelines.iter().flatten() {
        for m in &t.moments {
            result.actions(&m.actions);
        }
    }
    for s in p.scripts.iter().flatten() {
        result.code(&s.code);
    }
    for r in p.rooms.iter().flatten() {
        result.code(&r.creation_code);
        for i in &r.instances {
            result.code(&i.creation_code);
        }
    }
    serde_json::json!({"keys":result.keys,"mouse":result.mouse}).to_string()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configurable_keys() {
        let mut k = Keys::default();
        k.code(
            "global.p1attack_key=pr_gm7_ord(\"B\") global.k_left1=ord('A') opkeybtn_up=38 score=70",
        );
        assert_eq!(k.keys.into_iter().collect::<Vec<_>>(), vec![38, 65, 66]);
    }
    #[test]
    fn detects_keys_after_legacy_conversion() {
        let mut k = Keys::default();
        k.code("keyboard_check_pressed(pr_gm7_ord(\"Z\"))");
        assert!(k.keys.contains(&90));
    }
    #[test]
    fn quoted_keys_and_constants() {
        let mut k = Keys::default();
        k.code("keyboard_check_pressed(ord('z')) + keyboard_check(vk_left) + keyboard_check(13) + mouse_x");
        assert_eq!(k.keys.into_iter().collect::<Vec<_>>(), [13, 37, 90]);
        assert!(k.mouse);
    }
}
