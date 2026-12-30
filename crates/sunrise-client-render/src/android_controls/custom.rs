// Adapted from Horizon Android at fa548eb7abe91c194d3780e4580b9746323cd606 (MIT).
// Copyright (c) 2026 Ludovic Marie and the Horizon contributors.
// See THIRD_PARTY_NOTICES.md and LICENSE.
//! User-added keys share drawing/hit geometry and retain per-finger ownership.
use super::*;
use layout::Placement;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomButton {
    pub key: String,
    #[serde(default)]
    pub second_key: String,
    #[serde(default)]
    pub third_key: String,
    #[serde(default)]
    pub custom_label: String,
    #[serde(default)]
    pub always_visible: bool,
    pub layouts: [Placement; 3],
}
impl CustomButton {
    pub fn new(key: String, index: usize) -> Self {
        Self {
            key,
            second_key: String::new(),
            third_key: String::new(),
            custom_label: String::new(),
            always_visible: false,
            layouts: [Placement::new(
                0.68 + (index % 3) as f32 * 0.1,
                0.35 + (index / 3 % 3) as f32 * 0.12,
                0.105,
            ); 3],
        }
    }
    pub fn valid_token(token: &str) -> bool {
        token == "key.keyboard.unknown"
            || crate::keybinds::key_code(token).is_some()
            || crate::keybinds::mouse_button(token).is_some()
            || matches!(
                token,
                "mouse.scroll.up"
                    | "mouse.scroll.down"
                    | "mouse.virtual.toggle"
                    | "mouse.look"
                    | "mouse.keyboard"
            )
            || token
                .strip_prefix("action:")
                .is_some_and(|name| crate::keybinds::MAPPINGS.iter().any(|m| m.0 == name))
    }
    pub fn is_keyboard_binding(token: &str) -> bool {
        !token.is_empty()
            && token != "key.keyboard.unknown"
            && crate::keybinds::key_code(token).is_some()
    }
    pub fn is_mouse_binding(token: &str) -> bool {
        !token.is_empty()
            && token != "key.keyboard.unknown"
            && !Self::is_keyboard_binding(token)
            && Self::valid_token(token)
    }
    /// Sets a single exclusive binding (Keyboard OR Mouse), clearing any secondary/tertiary slots.
    pub fn set_exclusive_binding(&mut self, token: String) {
        self.key = token;
        self.second_key.clear();
        self.third_key.clear();
    }
    pub fn event_slot(&self, slot: usize) -> &str {
        match slot {
            0 => &self.key,
            1 => &self.second_key,
            _ => &self.third_key,
        }
    }
    pub fn set_event_slot(&mut self, slot: usize, token: String) {
        match slot {
            0 => {
                self.key = if token.is_empty() {
                    "key.keyboard.unknown".into()
                } else {
                    token
                };
            }
            1 => {
                if (self.key.is_empty() || self.key == "key.keyboard.unknown")
                    && !token.is_empty()
                    && token != "key.keyboard.unknown"
                {
                    self.key = token;
                } else {
                    self.second_key = token;
                }
            }
            _ => {
                if (self.key.is_empty() || self.key == "key.keyboard.unknown")
                    && !token.is_empty()
                    && token != "key.keyboard.unknown"
                {
                    self.key = token;
                } else {
                    self.third_key = token;
                }
            }
        }
    }
    pub fn active_tokens(&self) -> Vec<String> {
        let mut out = Vec::new();
        for t in [&self.key, &self.second_key, &self.third_key] {
            if !t.is_empty()
                && t != "key.keyboard.unknown"
                && Self::valid_token(t)
                && !out.contains(t)
            {
                out.push(t.clone());
            }
        }
        out
    }
    pub fn label(&self) -> String {
        if !self.custom_label.trim().is_empty() {
            return self.custom_label.trim().to_owned();
        }
        let tokens = self.active_tokens();
        if tokens.is_empty() {
            return "Button".into();
        }
        let parts: Vec<String> = tokens.iter().map(|t| friendly_token_name(t)).collect();
        parts.join("+")
    }
}

pub fn friendly_token_name(token: &str) -> String {
    match token {
        "" | "key.keyboard.unknown" => "Unassigned".into(),
        "key.mouse.left" => "LMB (Attack)".into(),
        "key.mouse.right" => "RMB (Use)".into(),
        "key.mouse.middle" => "MMB (Pick)".into(),
        "key.mouse.4" => "Mouse 4".into(),
        "key.mouse.5" => "Mouse 5".into(),
        "mouse.scroll.up" => "Wheel Up".into(),
        "mouse.scroll.down" => "Wheel Down".into(),
        "mouse.virtual.toggle" => "Virtual Mouse".into(),
        "mouse.look" => "Mouse Look".into(),
        "mouse.keyboard" => "Keyboard".into(),
        _ => {
            if let Some(name) = token.strip_prefix("action:") {
                let tr = crate::text::Text::translate(name, &[]).plain();
                if tr == name || tr.starts_with("key.") {
                    match name {
                        "key.attack" => "Attack / Mine".into(),
                        "key.use" => "Use / Place".into(),
                        "key.forward" => "Walk Forward".into(),
                        "key.left" => "Strafe Left".into(),
                        "key.back" => "Walk Back".into(),
                        "key.right" => "Strafe Right".into(),
                        "key.jump" => "Jump".into(),
                        "key.sneak" => "Sneak".into(),
                        "key.sprint" => "Sprint".into(),
                        "key.drop" => "Drop Item".into(),
                        "key.inventory" => "Inventory".into(),
                        "key.chat" => "Open Chat".into(),
                        "key.playerlist" => "Player List".into(),
                        "key.pickItem" => "Pick Block".into(),
                        "key.command" => "Command /".into(),
                        "key.toggleGui" => "Hide HUD (F1)".into(),
                        "key.screenshot" => "Screenshot (F2)".into(),
                        "key.togglePerspective" => "Perspective (F5)".into(),
                        "key.swapOffhand" => "Swap Hands (F)".into(),
                        "key.advancements" => "Advancements (L)".into(),
                        "key.debug.overlay" => "Debug Info (F3)".into(),
                        other => other.trim_start_matches("key.").into(),
                    }
                } else {
                    tr
                }
            } else {
                let d = crate::keybinds::display_name(token).plain();
                if d.starts_with("key.keyboard.") {
                    token.trim_start_matches("key.keyboard.").to_uppercase()
                } else {
                    d
                }
            }
        }
    }
}

pub fn choices(raw_keys: bool) -> Vec<(String, String)> {
    if raw_keys {
        crate::keybinds::keyboard_keys()
            .iter()
            .map(|name| ((*name).into(), friendly_token_name(name)))
            .collect()
    } else {
        crate::keybinds::MAPPINGS
            .iter()
            .filter(|m| m.1 != "key.keyboard.unknown")
            .map(|(name, _, _)| {
                let tok = format!("action:{name}");
                let lbl = friendly_token_name(&tok);
                (tok, lbl)
            })
            .collect()
    }
}
impl TouchControls {
    pub(super) fn inventory_token(control: Control) -> Option<&'static str> {
        match control {
            Control::Sneak => Some("key.keyboard.left.shift"),
            Control::Attack => Some("action:key.attack"),
            Control::Use => Some("action:key.use"),
            _ => None,
        }
    }
    pub fn inventory_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if self.custom_fingers.contains_key(&id) || (started && self.custom_at(point).is_some()) {
            return self.custom_update(id, point, started, ended);
        }
        if started
            && self.custom_at(point).is_none()
            && let Some(token) = self.control_at(point).and_then(Self::inventory_token)
        {
            let pressed = !self.custom_fingers.values().any(|v| v == token);
            self.custom_fingers.insert(id, token.into());
            self.fingers.insert(id, (Role::Ignore, point));
            if pressed {
                self.custom_events.push((token.into(), true));
            }
            return true;
        }
        false
    }
    /// Handles touch input for `visible_in_menu` GoyControl buttons & auxiliary controls while any
    /// menu (Main Title Menu, Inventory, Container, Pause, Options) is open.
    pub fn menu_update(&mut self, id: u64, point: [f32; 2], started: bool, ended: bool) -> bool {
        if self.custom_fingers.contains_key(&id) || (started && self.custom_at(point).is_some()) {
            self.custom_update(id, point, started, ended)
        } else {
            self.inventory_update(id, point, started, ended)
        }
    }
    pub fn fit_placement(&self, mut p: Placement) -> Placement {
        p.size = (p.size * self.settings.button_scale)
            .min(self.aspect())
            .min(1.0);
        let half = [p.size / self.aspect() / 2.0, p.size / 2.0];
        for (i, half) in half.into_iter().enumerate() {
            p.center[i] = p.center[i].clamp(half, 1.0 - half);
        }
        self.keep_clear(p)
    }
    /// `p` moved out of the camera cutout's strip (#166) while the player keeps the controls
    /// clear of it. Only what reaches into the strip moves, and nothing on a screen without one;
    /// the saved layout stays as it is.
    pub(super) fn keep_clear(&self, mut p: Placement) -> Placement {
        if self.settings.avoid_cutout && self.safe != [0.0; 4] {
            let [dx, dy] = layout::safe_shift(p.rect(self.aspect()), self.safe);
            p.center[0] += dx;
            p.center[1] += dy;
        }
        p
    }
    pub fn custom_placement(&self, index: usize) -> Placement {
        let Some(btn) = self.settings.custom_buttons.get(index) else {
            return Placement::new(0.5, 0.5, 0.105);
        };
        let mut p = btn.layouts[self.settings.mode.index()];
        if self.settings.left_handed {
            p.center[0] = 1.0 - p.center[0];
        }
        self.fit_placement(p)
    }
    pub fn custom_visible_for_state(&self, index: usize, in_menu: bool) -> bool {
        if index >= self.settings.custom_buttons.len() {
            return false;
        }
        let p = self.custom_placement(index);
        // A button at 0 opacity is still there: it isn't drawn (`draw_custom`, the GoyControl
        // UI's pass) but takes its touches, as the built-in controls do at 0, and the layout
        // editor can still pick it. Hiding is the visible-in-game/menu switches' (#preview 02/12:
        // "whenever you put the buttons to 0 opacity you can't click them").
        if self.editor.is_some() {
            return true;
        }
        if self.settings.custom_buttons[index].key == "mouse.virtual.toggle"
            && (!self.settings.virtual_mouse_enabled
                || in_menu && self.settings.control_style == super::ControlStyle::Mcpe)
        {
            return false;
        }
        if in_menu {
            p.visible_in_menu
        } else {
            p.visible_in_game
        }
    }
    pub fn custom_at(&self, point: [f32; 2]) -> Option<usize> {
        (0..self.settings.custom_buttons.len()).rev().find(|&i| {
            self.custom_visible_for_state(i, self.in_menu)
                && layout::contains(self.custom_placement(i).rect(self.aspect()), point)
        })
    }
    pub(super) fn custom_update(
        &mut self,
        id: u64,
        point: [f32; 2],
        started: bool,
        ended: bool,
    ) -> bool {
        if self.custom_fingers.contains_key(&id) {
            if ended {
                self.fingers.remove(&id);
                self.release_finger(id);
                return true;
            }
            // If this custom button has Pass-through enabled in gameplay, let TouchControls::update
            // also compute camera look delta for this finger!
            let passthrough = !self.in_menu
                && self
                    .fingers
                    .get(&id)
                    .is_some_and(|(r, _)| matches!(r, Role::Look { .. }));
            // A finger that slides off its button onto another swipeable one lets go of the first
            // and presses the second, as a finger from outside does. Before, a held finger kept
            // its first button whatever it slid onto (#1173, #554: swiping from a hotbar + Use
            // button to the next did only the first). A pass-through button's finger turns the
            // view and stays.
            if !started
                && !passthrough
                && let Some(index) = self.custom_at(point)
                && self.custom_placement(index).swipeable
                && let Some(btn) = self.settings.custom_buttons.get(index)
            {
                let next = btn.active_tokens();
                if !next.is_empty()
                    && !self.button_down(&next)
                    && !self.latched_custom.contains(&next)
                {
                    self.slide_to(id, next);
                    self.clicked = true;
                }
            }
            return !passthrough;
        }
        // Swipeable custom buttons activate when a moving finger slides over them.
        if !started
            && !ended
            && let Some(index) = self.custom_at(point)
            && self.custom_placement(index).swipeable
            && let Some(btn) = self.settings.custom_buttons.get(index)
        {
            let tokens = btn.active_tokens();
            if !tokens.is_empty()
                && !self.button_down(&tokens)
                && !self.latched_custom.contains(&tokens)
            {
                self.press_button(id, tokens);
                self.clicked = true;
            }
        }
        if started
            && let Some(index) = self.custom_at(point)
            && let Some(btn) = self.settings.custom_buttons.get(index)
        {
            let tokens = btn.active_tokens();
            let Some(key) = tokens.first().cloned() else {
                return false;
            };
            let placement = self.custom_placement(index);
            self.clicked = true;
            if placement.toggleable && key != "mouse.virtual.toggle" {
                if self.latched_custom.remove(&tokens) {
                    for token in tokens {
                        self.release_token(token);
                    }
                } else {
                    self.custom_events
                        .extend(tokens.iter().map(|t| (t.clone(), true)));
                    self.latched_custom.insert(tokens);
                }
                if !placement.passthrough || self.in_menu {
                    self.fingers.insert(id, (Role::Ignore, point));
                    return true;
                }
                return false;
            }
            self.press_button(id, tokens);
            if placement.passthrough && !self.in_menu {
                self.fingers.insert(
                    id,
                    (
                        Role::Look {
                            start: point,
                            since: Instant::now(),
                            dragged: true,
                            held_use: false,
                            committed: false,
                        },
                        point,
                    ),
                );
            } else {
                self.fingers.insert(id, (Role::Ignore, point));
            }
            return true;
        }
        false
    }
    /// Finger `id` takes the button with these keys down. A second finger on a button already
    /// down presses nothing more; a button that only shares its first key with one that is down
    /// still presses its other keys.
    fn press_button(&mut self, id: u64, tokens: Vec<String>) {
        let down = self.button_down(&tokens) || self.latched_custom.contains(&tokens);
        let Some((first, rest)) = tokens.split_first() else {
            return;
        };
        if !down {
            if !self.token_held(first) {
                self.custom_events.push((first.clone(), true));
            }
            self.custom_events
                .extend(rest.iter().map(|t| (t.clone(), true)));
        }
        self.custom_fingers.insert(id, first.clone());
        self.custom_finger_extras.insert(id, rest.to_vec());
    }
    /// Finger `id` slides from its button onto the one with `next`. A first key they share stays
    /// down (W onto W+A keeps walking); every other key is let go and pressed again, so a swipe
    /// along hotbar + Use buttons uses each slot.
    fn slide_to(&mut self, id: u64, next: Vec<String>) {
        if self.custom_fingers.get(&id) != next.first() {
            self.release_finger(id);
            self.press_button(id, next);
            return;
        }
        for token in self.custom_finger_extras.remove(&id).unwrap_or_default() {
            self.release_token(token);
        }
        let rest = next[1..].to_vec();
        self.custom_events
            .extend(rest.iter().map(|t| (t.clone(), true)));
        self.custom_finger_extras.insert(id, rest);
    }
    /// Finger `id` lets go of its button.
    fn release_finger(&mut self, id: u64) {
        let first = self.custom_fingers.remove(&id);
        let rest = self.custom_finger_extras.remove(&id).unwrap_or_default();
        for token in first.into_iter().chain(rest) {
            self.release_token(token);
        }
    }
    /// Lets `token` go up, unless another finger or a latched button holds it.
    fn release_token(&mut self, token: String) {
        if !self.token_held(&token) {
            self.custom_events.push((token, false));
        }
    }
    fn token_held(&self, token: &str) -> bool {
        self.held_custom_tokens().any(|held| held == token)
    }
    /// Whether a finger holds the button with exactly these keys.
    fn button_down(&self, tokens: &[String]) -> bool {
        tokens.split_first().is_some_and(|(first, rest)| {
            self.custom_fingers.iter().any(|(id, held)| {
                held == first
                    && self
                        .custom_finger_extras
                        .get(id)
                        .map_or(&[][..], Vec::as_slice)
                        == rest
            })
        })
    }
    /// Whether a finger holds button `index` itself. Buttons are told apart by all their keys,
    /// so holding W does not show W+A down.
    pub fn custom_button_held(&self, index: usize) -> bool {
        self.settings
            .custom_buttons
            .get(index)
            .is_some_and(|b| self.button_down(&b.active_tokens()))
    }
    /// Whether toggle button `index` is on.
    pub fn custom_button_latched(&self, index: usize) -> bool {
        self.settings
            .custom_buttons
            .get(index)
            .is_some_and(|b| self.latched_custom.contains(&b.active_tokens()))
    }
    pub fn held_custom_tokens(&self) -> impl Iterator<Item = &str> {
        self.custom_fingers
            .values()
            .chain(self.latched_custom.iter().flatten())
            .chain(self.custom_finger_extras.values().flatten())
            .map(String::as_str)
    }
    pub fn has_pending_key_events(&self) -> bool {
        !self.custom_events.is_empty()
    }
    pub fn key_events(&mut self) -> Vec<(String, bool)> {
        std::mem::take(&mut self.custom_events)
    }
    pub(super) fn clear_custom(&mut self) {
        let mut all_tokens: std::collections::BTreeSet<String> =
            std::mem::take(&mut self.custom_fingers)
                .into_values()
                .collect();
        all_tokens.extend(
            std::mem::take(&mut self.latched_custom)
                .into_iter()
                .flatten(),
        );
        for extra in std::mem::take(&mut self.custom_finger_extras)
            .into_values()
            .flatten()
        {
            all_tokens.insert(extra);
        }
        self.custom_events
            .extend(all_tokens.into_iter().map(|k| (k, false)));
    }
    pub(super) fn draw_custom(&self, b: &mut HudBatch, a: &HudAtlas) {
        let hud_scale = if self.editor.is_some() {
            1.0
        } else {
            self.hud_opacity_scale.clamp(0.0, 1.0)
        };
        if hud_scale <= 0.001 && self.editor.is_none() {
            return;
        }
        for (i, button) in self.settings.custom_buttons.iter().enumerate() {
            if self.editor.is_none() && !self.custom_visible_for_state(i, self.in_menu) {
                continue;
            }
            let p = self.custom_placement(i);
            let is_goy =
                self.settings.control_style == layout::ControlStyle::GoyControl || p.use_goy_style;
            if is_goy && self.goy_rendered_by_ui && self.editor.is_none() {
                continue;
            }
            let [nx, ny, nw, nh] = p.rect(self.aspect());
            let rect = [nx * b.width, ny * b.height, nw * b.width, nh * b.height];
            let held = self.custom_button_held(i);
            let toggled = self.custom_button_latched(i);
            let pressed = held || toggled;
            let base_opacity = if self.editor.is_some() {
                p.opacity.max(0.25)
            } else {
                p.opacity
            };
            let opacity = (base_opacity * hud_scale).clamp(0.0, 1.0);
            if opacity <= 0.001 {
                continue;
            }
            if is_goy {
                draw_goy_static_button(b, a, rect, &p, &button.label(), held, toggled, opacity);
            } else {
                text_button(
                    b,
                    a,
                    rect,
                    &button.label(),
                    pressed,
                    rgba(255, 255, 255, (opacity * 255.0).round() as u8),
                    true,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_modifier_and_mouse_hold_independently_and_cancel_cleanly() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.inventory_mode = true;
        t.settings.mode = Mode::Crosshair;
        for (id, control, token) in [
            (1, Control::Sneak, "key.keyboard.left.shift"),
            (2, Control::Attack, "action:key.attack"),
            (3, Control::Use, "action:key.use"),
        ] {
            assert!(t.visible(control));
            assert!(t.inventory_update(id, t.placement(control).center, true, false));
            assert_eq!(t.key_events(), [(token.into(), true)]);
        }
        t.clear_world_gesture();
        assert_eq!(t.held_custom_tokens().count(), 3);
        assert_eq!(t.poll_state(), PadState::default());
        assert!(t.inventory_update(2, [0.0, 0.0], false, true));
        assert_eq!(t.key_events(), [("action:key.attack".into(), false)]);
        t.clear();
        let released = t.key_events();
        assert!(released.contains(&("key.keyboard.left.shift".into(), false)));
        assert!(released.contains(&("action:key.use".into(), false)));
    }
    #[test]
    fn inventory_overlay_preserves_configured_visibility_and_placements() {
        let mut touch = TouchControls::default();
        for mode in Mode::ALL {
            touch.settings.mode = mode;
            touch.settings.button_visibility[Control::Attack as usize] = 2;
            let before: Vec<_> = Control::ALL
                .into_iter()
                .map(|c| (c, touch.visible(c), touch.placement(c).center))
                .collect();
            touch.inventory_mode = true;
            for (control, visible, center) in before {
                assert_eq!(touch.visible(control), visible);
                assert_eq!(touch.placement(control).center, center);
            }
            touch.inventory_mode = false;
        }
    }
    #[test]
    fn unassigned_button_emits_no_input() {
        let mut touch = TouchControls::default();
        touch.viewport(1920, 1080);
        touch
            .settings
            .custom_buttons
            .push(CustomButton::new("key.keyboard.unknown".into(), 0));
        let point = touch.custom_placement(0).center;
        touch.update(1, point, true, false);
        assert!(touch.key_events().is_empty());
    }
    #[test]
    fn custom_keys_hold_through_motion_and_shared_keys_release_only_after_last_finger() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        t.settings
            .custom_buttons
            .push(CustomButton::new("key.keyboard.z".into(), 0));
        let p = t.custom_placement(0).center;
        t.update(1, p, true, false);
        t.update(2, p, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.z".into(), true)]);
        t.update(1, [0.99, 0.1], false, false);
        assert!(t.key_events().is_empty());
        t.update(1, p, false, true);
        assert!(t.key_events().is_empty());
        t.update(2, p, false, true);
        assert_eq!(t.key_events(), [("key.keyboard.z".into(), false)]);
    }
    #[test]
    fn cancellation_releases_all_custom_keys_and_scaling_preserves_saved_sizes() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        let mut btn = CustomButton::new("key.keyboard.z".into(), 0);
        btn.set_event_slot(1, "key.keyboard.x".into());
        btn.set_event_slot(2, "key.mouse.left".into());
        t.settings.custom_buttons.push(btn);
        let stored = t.settings.custom_buttons[0].layouts[0].size;
        t.settings.button_scale = 2.0;
        assert_eq!(t.custom_placement(0).size, stored * 2.0);
        t.update(1, t.custom_placement(0).center, true, false);
        let down = t.key_events();
        assert_eq!(down.len(), 3);
        t.clear();
        let up = t.key_events();
        assert!(up.contains(&("key.keyboard.z".into(), false)));
        assert!(up.contains(&("key.keyboard.x".into(), false)));
        assert!(up.contains(&("key.mouse.left".into(), false)));
        assert_eq!(t.settings.custom_buttons[0].layouts[0].size, stored);
    }
    #[test]
    fn a_held_finger_slides_onto_the_next_swipeable_button() {
        // #1173: a hotbar slot + Use button beside the next, both with Swipe on.
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        let mode = t.settings.mode.index();
        for (i, key) in ["key.keyboard.4", "key.keyboard.5", "key.keyboard.6"]
            .into_iter()
            .enumerate()
        {
            let mut btn = CustomButton::new(key.into(), i);
            btn.set_event_slot(1, "key.mouse.right".into());
            btn.layouts[mode].swipeable = i < 2;
            t.settings.custom_buttons.push(btn);
        }
        let [a, b, c] = [0, 1, 2].map(|i| t.custom_placement(i).center);
        t.update(1, a, true, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.4".into(), true),
                ("key.mouse.right".into(), true)
            ]
        );
        t.update(1, b, false, false);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.4".into(), false),
                ("key.mouse.right".into(), false),
                ("key.keyboard.5".into(), true),
                ("key.mouse.right".into(), true)
            ]
        );
        // Onto a button without Swipe the finger keeps the one it holds.
        t.update(1, c, false, false);
        assert!(t.key_events().is_empty());
        t.update(1, c, false, true);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.5".into(), false),
                ("key.mouse.right".into(), false)
            ]
        );
    }
    #[test]
    fn buttons_that_share_a_key_press_and_show_on_their_own() {
        let mut t = TouchControls::default();
        t.viewport(1920, 1080);
        let mode = t.settings.mode.index();
        for (i, second) in ["", "key.keyboard.a"].into_iter().enumerate() {
            let mut btn = CustomButton::new("key.keyboard.w".into(), i);
            btn.set_event_slot(1, second.into());
            btn.layouts[mode].swipeable = true;
            t.settings.custom_buttons.push(btn);
        }
        let [w, wa] = [0, 1].map(|i| t.custom_placement(i).center);
        t.update(1, w, true, false);
        assert!(t.custom_button_held(0) && !t.custom_button_held(1));
        assert_eq!(t.key_events(), [("key.keyboard.w".into(), true)]);
        t.update(2, wa, true, false);
        assert_eq!(t.key_events(), [("key.keyboard.a".into(), true)]);
        t.update(1, w, false, true);
        assert!(t.key_events().is_empty());
        assert!(!t.custom_button_held(0) && t.custom_button_held(1));
        // Sliding between them keeps the shared key down.
        t.update(2, w, false, false);
        assert_eq!(t.key_events(), [("key.keyboard.a".into(), false)]);
        t.update(2, wa, false, false);
        assert_eq!(t.key_events(), [("key.keyboard.a".into(), true)]);
        t.update(2, wa, false, true);
        assert_eq!(
            t.key_events(),
            [
                ("key.keyboard.w".into(), false),
                ("key.keyboard.a".into(), false)
            ]
        );
    }
}
