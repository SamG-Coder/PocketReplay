#![cfg(target_arch = "wasm32")]
mod backend;
mod compat;
mod controls;
mod images;
use backend::BrowserGpu;
use instance_format as fmt;
use instance_runner::{frontend, input, vfs, Game, InputEvent, UiHooks};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=gmUI)]
    fn message(text: &str);
    #[wasm_bindgen(js_namespace=gmUI)]
    fn failure(text: &str);
    #[wasm_bindgen(js_namespace=gmUI)]
    fn gamma(red: f64, green: f64, blue: f64);
}

struct BrowserUi;
impl UiHooks for BrowserUi {
    fn message(&mut self, text: &str) {
        message(text);
    }
    fn error(&mut self, text: &str, _fatal: bool) -> bool {
        failure(text);
        true
    }
    fn question(&mut self, text: &str) -> bool {
        web_sys::window()
            .unwrap()
            .confirm_with_message(text)
            .unwrap_or(false)
    }
    fn get_string(&mut self, text: &str, default: &str) -> String {
        web_sys::window()
            .unwrap()
            .prompt_with_message_and_default(text, default)
            .ok()
            .flatten()
            .unwrap_or_else(|| default.to_string())
    }
    fn has_input(&self) -> bool {
        true
    }
    fn menu(&mut self, items: &[String]) -> Option<usize> {
        let labels = items
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{}  {v}", i + 1))
            .collect::<Vec<_>>();
        self.get_string(&labels.join("\n"), "")
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=items.len()).contains(n))
            .map(|n| n - 1)
    }
    fn buttons(&mut self, text: &str, labels: &[String]) -> i32 {
        let mut options = labels.to_vec();
        if let Some(first) = options.first_mut() {
            *first = format!("{first}\n\n{text}");
        }
        self.menu(&options).map_or(0, |i| i as i32 + 1)
    }
}

// The desktop high-score action uses a blocking modal loop. The browser can't
// process input there. Keep the same score store and replace just the dialog
// in the in-memory actions, leaving the user's recovered project intact.
fn browser_actions(actions: &mut [fmt::Action]) {
    for a in actions {
        if a.function_name == "action_highscore_show" && a.exe_type == fmt::exe_type::FUNCTION {
            a.kind = fmt::action_kind::CODE;
            a.exe_type = fmt::exe_type::CODE;
            a.args = vec![r##"
                var hsLine, hsText, hsName;
                if score > highscore_value(10) {
                    hsName = get_string("High score! Enter your name", "Player");
                    if hsName != "" highscore_add(hsName, score);
                }
                hsText = "High scores";
                for (hsLine=1; hsLine<=10; hsLine+=1) {
                    hsText += "#" + string(hsLine) + ".  " + highscore_name(hsLine)
                        + "      " + string(highscore_value(hsLine));
                }
                show_message(hsText);
            "##
            .into()];
            a.argument_count = 1;
        }
    }
}

#[wasm_bindgen]
pub struct Player {
    game: Game,
    vm: gml::Vm,
    mapping: String,
    recent_warp: u8,
    pointer_pos: (f64, f64),
    camera: Option<(i32, usize, f64, f64)>,
    display_rgb: [f64; 3],
}

#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(project: &[u8]) -> Result<Self, JsValue> {
        console_error_panic_hook::set_once();
        let mut p = fmt::read_project(project).map_err(|e| e.to_string())?;
        let mapping = controls::detect(&p);
        compat::adapt(&mut p);
        images::normalize(&mut p.included_files);
        let ns = p
            .guid
            .iter()
            .map(|n| format!("{n:02x}"))
            .collect::<String>();
        vfs::set_namespace(&format!("{}-{ns}", p.game_id));
        for o in p.objects.iter_mut().flatten() {
            for e in &mut o.events {
                browser_actions(&mut e.actions);
            }
        }
        for t in p.timelines.iter_mut().flatten() {
            for m in &mut t.moments {
                browser_actions(&mut m.actions);
            }
        }
        let mut vm = gml::Vm::new();
        vm.settings.max_call_depth = instance_runner::MAX_CALL_DEPTH;
        let mut game = Game::new(p, &mut vm, false)?;
        game.working_directory = "/game".into();
        game.program_directory = "/game".into();
        game.export_included_files();
        game.gfx.set_backend(Box::<BrowserGpu>::default());
        game.gfx.present = Some(Box::new(|be| be.flush()));
        game.ui = Box::new(BrowserUi);
        game.start(&mut vm).map_err(|e| e.to_string())?;
        game.gfx.present_now();
        Ok(Self {
            game,
            vm,
            mapping,
            recent_warp: 0,
            pointer_pos: (0., 0.),
            camera: None,
            display_rgb: [0.; 3],
        })
    }

    pub fn step(&mut self) -> Result<f64, JsValue> {
        if self.game.ended {
            return Ok(-1.);
        }
        frontend::tick(&mut self.game, &mut self.vm).map_err(|e| e.to_string())?;
        // Legacy screen_gamma affects only the final display, never surfaces,
        // saved pixels, the player controls or the user's desktop.
        if let Some(id) = self.vm.lookup_var("pr_display_rgb") {
            let rgb = std::array::from_fn(|n| {
                self.vm
                    .globals()
                    .get_elem(id, 0, n)
                    .and_then(|v| v.as_real())
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.)
                    .clamp(-1., 1.)
            });
            if self.display_rgb != rgb {
                gamma(rgb[0], rgb[1], rgb[2]);
                self.display_rgb = rgb;
            }
        }
        // Game Maker's display_mouse_set is deferred to the next step.
        // The OS cursor is never moved. Future motion is relative while a
        // game repeatedly recentres the virtual cursor for mouse look.
        if let Some((x, y)) = self.game.win.set_mouse.take() {
            self.recent_warp = 2;
            self.pointer(x, y, 0);
        } else {
            self.recent_warp = self.recent_warp.saturating_sub(1);
        }
        if self.camera.is_some_and(|(id, ..)| id != self.game.room) {
            self.camera = None;
        }
        self.game.gfx.present_now();
        vfs::persist();
        if self.game.ended {
            return Ok(-1.);
        }
        let sleep = std::mem::take(&mut self.game.sleep_debt_ms);
        Ok(1000. / self.game.rs.speed.clamp(1., 1000.) + sleep.max(0.))
    }

    pub fn controls(&self) -> String {
        self.mapping.clone()
    }

    pub fn script_errors(&self) -> String {
        let errors: Vec<_> = self
            .game
            .scripts
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, s.as_ref()?.error.as_deref()?)))
            .collect();
        serde_json::to_string(&errors).unwrap()
    }

    // Read-only probe for the input replay tests. No evaluation of arbitrary GML.
    pub fn observe(&self, object: i32, keys: &str) -> String {
        let first = self
            .game
            .instances
            .iter()
            .find(|i| i.alive() && i.object_index == object);
        let vars = if object < 0 {
            self.vm.globals()
        } else if let Some(inst) = first {
            &inst.vars
        } else {
            return String::new();
        };
        let mut rows = Vec::new();
        for key in keys.split(',') {
            let (name, n) = key.split_once(':').unwrap_or((key, "0"));
            if let Some(v) = self
                .vm
                .lookup_var(name)
                .and_then(|id| vars.get_elem(id, 0, n.parse().unwrap_or(0)))
            {
                rows.push(format!("{key}={v:?}"));
            }
        }
        if let Some(inst) = first {
            let (x, y) = self.game.mouse_room_pos();
            rows.push(format!(
                "mouse={x:.1},{y:.1} bbox={:?} image={:?}",
                self.game.geo_at(inst, inst.x, inst.y).map(|g| g.bbox),
                self.game
                    .sprite(inst.sprite_index)
                    .map(|s| (&s.name, s.width, s.height, s.origin_x, s.origin_y))
            ));
            rows.push(format!(
                "sprite={} mask={} hover={} visible={}",
                inst.sprite_index, inst.mask_index, inst.mouse_over, inst.visible
            ));
        }
        rows.join(" ")
    }
    pub fn caption(&self) -> String {
        self.game.caption()
    }
    pub fn room(&self) -> i32 {
        self.game.room
    }
    // Keep the project's own transition semantics, including room start and end events.
    pub fn rooms(&self) -> String {
        serde_json::Value::Array(
            self.game
                .room_order
                .iter()
                .filter_map(|&id| {
                    let data = &self.game.rooms.get(id as usize)?.as_ref()?.data;
                    Some(serde_json::json!([id, data.name, data.width, data.height]))
                })
                .collect(),
        )
        .to_string()
    }
    // Only a single unrotated viewport anchored at the origin can safely
    // grow vertically without moving or overlapping another viewport.
    pub fn can_expand(&self) -> bool {
        let rs = &self.game.rs;
        let mut visible = rs.views.iter().filter(|v| v.visible);
        let Some(v) = visible.next() else {
            return false;
        };
        rs.views_enabled
            && visible.next().is_none()
            && v.xport == 0.
            && v.yport == 0.
            && v.angle == 0.
            && v.wport > 0.
            && v.hport > 0.
            && v.wview > 0.
            && v.hview > 0.
            && (self.camera.is_some() || (rs.height as f64) > v.hview)
    }
    pub fn expand(&mut self, aspect: f64) {
        if aspect <= 0. || !aspect.is_finite() {
            if let Some((id, i, hview, hport)) = self.camera.take() {
                if self.game.room == id {
                    let v = &mut self.game.rs.views[i];
                    v.hview = hview;
                    v.hport = hport;
                    self.game.compute_region();
                }
            }
            return;
        }
        if !self.can_expand() {
            return;
        }
        let rs = &mut self.game.rs;
        let Some((i, v)) = rs.views.iter_mut().enumerate().find(|(_, v)| v.visible) else {
            return;
        };
        let (_, _, hview, hport) =
            *self
                .camera
                .get_or_insert((self.game.room, i, v.hview, v.hport));
        let target = (v.wport / aspect)
            .round()
            .min(2048.)
            .min(hport * 2.)
            .min((rs.height as f64 * hport / hview).floor())
            .max(hport);
        if v.hport != target {
            v.hview = hview * target / hport;
            v.hport = target;
            self.game.compute_region();
        }
    }
    pub fn jump(&mut self, id: i32) -> Result<(), JsValue> {
        if !self.game.room_order.contains(&id) {
            return Err("Unknown room".into());
        }
        self.expand(0.);
        self.game.input.clear_all();
        self.game
            .goto_room(&mut self.vm, id, false)
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn cursor(&self) -> bool {
        frontend::view(&self.game).cursor_visible
    }
    pub fn diagnostics(&self) -> String {
        format!("{:?}", self.game.unsupported_calls)
    }
    pub fn instances(&self) -> String {
        let mut out = std::collections::BTreeMap::new();
        for i in self
            .game
            .instances
            .iter()
            .filter(|i| i.active && !i.destroyed)
        {
            let Some(o) = self
                .game
                .objects
                .get(i.object_index as usize)
                .and_then(Option::as_ref)
            else {
                continue;
            };
            let row =
                out.entry(&o.name)
                    .or_insert((i.object_index, 0, i.x, i.y, i.direction, i.speed));
            row.1 += 1;
        }
        serde_json::to_string(&out).unwrap_or_default()
    }
    pub fn mouse_look(&self) -> bool {
        self.recent_warp > 0
    }
    pub fn relative(&mut self, dx: f64, dy: f64, button: i32) {
        let (x, y) = self.pointer_pos;
        self.pointer(x + dx, y + dy, button);
    }
    pub fn position(&self, object: i32) -> Vec<f64> {
        self.game
            .instances
            .iter()
            .filter(|i| i.active && !i.destroyed && i.object_index == object)
            .flat_map(|i| [i.x, i.y])
            .collect()
    }
    pub fn key(&mut self, code: &str, text: &str, down: bool) {
        if let Some(v) = input::vk_from_code(code) {
            self.event(if down {
                InputEvent::KeyDown(v)
            } else {
                InputEvent::KeyUp(v)
            });
        }
        if down {
            if let Some(c) = text.chars().next() {
                self.event(InputEvent::Char(c));
            }
        }
    }
    pub fn pointer(&mut self, x: f64, y: f64, button: i32) {
        self.pointer_pos = (x, y);
        self.event(InputEvent::MouseMove(x, y));
        match button {
            1..=3 => self.event(InputEvent::MouseDown(button as u8)),
            -3..=-1 => self.event(InputEvent::MouseUp(-button as u8)),
            4 => self.event(InputEvent::Wheel(1)),
            -4 => self.event(InputEvent::Wheel(-1)),
            _ => (),
        }
    }
    pub fn focus(&mut self, on: bool) {
        self.event(InputEvent::Focus(on));
        if !on {
            self.game.input.clear_all();
            vfs::persist();
        }
    }
}
impl Player {
    fn event(&mut self, e: InputEvent) {
        self.game.input_event(&mut self.vm, e);
    }
}
