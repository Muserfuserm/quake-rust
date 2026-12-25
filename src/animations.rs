use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use crate::animations_catalog::AURORA_ANIMATIONS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuroraGroup {
    PressAndTap,
    HoverAndFocus,
    ScreenAndSheet,
    ScrollAndReveal,
    NavAndTabs,
    IconsAndGlyphs,
    BadgesAndCounters,
    ImageAndGallery,
    TogglesAndSelectors,
    ChartsAndProgress,
    ModalsAndToasts,
    CalmAmbient,
}

impl AuroraGroup {
    pub const ALL: [Self; 12] = [
        Self::PressAndTap,
        Self::HoverAndFocus,
        Self::ScreenAndSheet,
        Self::ScrollAndReveal,
        Self::NavAndTabs,
        Self::IconsAndGlyphs,
        Self::BadgesAndCounters,
        Self::ImageAndGallery,
        Self::TogglesAndSelectors,
        Self::ChartsAndProgress,
        Self::ModalsAndToasts,
        Self::CalmAmbient,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            Self::PressAndTap => "press_and_tap",
            Self::HoverAndFocus => "hover_and_focus",
            Self::ScreenAndSheet => "screen_and_sheet",
            Self::ScrollAndReveal => "scroll_and_reveal",
            Self::NavAndTabs => "nav_and_tabs",
            Self::IconsAndGlyphs => "icons_and_glyphs",
            Self::BadgesAndCounters => "badges_and_counters",
            Self::ImageAndGallery => "image_and_gallery",
            Self::TogglesAndSelectors => "toggles_and_selectors",
            Self::ChartsAndProgress => "charts_and_progress",
            Self::ModalsAndToasts => "modals_and_toasts",
            Self::CalmAmbient => "calm_ambient",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::PressAndTap => "Press & Tap Feedback",
            Self::HoverAndFocus => "Hover & Focus Elevations",
            Self::ScreenAndSheet => "Screen & Sheet Transitions",
            Self::ScrollAndReveal => "Scroll & Reveal Micro-Motion",
            Self::NavAndTabs => "Navigation & Tab Gliders",
            Self::IconsAndGlyphs => "Icons & Glyph Micro-Gestures",
            Self::BadgesAndCounters => "Badges, Counters & Numbers",
            Self::ImageAndGallery => "Image & Gallery Continuity",
            Self::TogglesAndSelectors => "Toggles, Switches & Selectors",
            Self::ChartsAndProgress => "Data Charts & Progress Bars",
            Self::ModalsAndToasts => "Modals, Toasts & Banners",
            Self::CalmAmbient => "Calm Ambient Accents",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::PressAndTap => "0.975× touch scale & soft edge dims",
            Self::HoverAndFocus => "Gentle 1.5pt lift & whisper-light focus rings",
            Self::ScreenAndSheet => "Calm fade & 6pt rise transitions on open",
            Self::ScrollAndReveal => "Soft viewport entry reveals while browsing",
            Self::NavAndTabs => "Smooth gliding tab pills & sheet slide eases",
            Self::IconsAndGlyphs => "Restrained glyph confirmation pops & tints",
            Self::BadgesAndCounters => "Clean numeric refreshes on cart & balance",
            Self::ImageAndGallery => "Seamless shot crossfades, zooms & shimmers",
            Self::TogglesAndSelectors => "Silky switch knobs & selection ring fades",
            Self::ChartsAndProgress => "Smooth meter fill sweeps & graph highlights",
            Self::ModalsAndToasts => "Soft backdrop scrims & drifting feedback pills",
            Self::CalmAmbient => "Ultra-slow 8–13s low-alpha ambient waves",
        }
    }

    pub const fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::PressAndTap => [255, 112, 67],
            Self::HoverAndFocus => [66, 165, 245],
            Self::ScreenAndSheet => [139, 92, 246],
            Self::ScrollAndReveal => [38, 166, 154],
            Self::NavAndTabs => [92, 107, 192],
            Self::IconsAndGlyphs => [236, 64, 122],
            Self::BadgesAndCounters => [255, 167, 38],
            Self::ImageAndGallery => [41, 182, 246],
            Self::TogglesAndSelectors => [102, 187, 106],
            Self::ChartsAndProgress => [126, 87, 194],
            Self::ModalsAndToasts => [120, 144, 156],
            Self::CalmAmbient => [0, 188, 212],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuroraAnimDef {
    pub id: u16,
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub group: AuroraGroup,
    pub duration_ms: u16,
    pub is_ambient: bool,
    pub calm_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AuroraIntensity {
    Calm,
    #[default]
    Balanced,
    Crisp,
}

impl AuroraIntensity {
    pub const ALL: [Self; 3] = [Self::Calm, Self::Balanced, Self::Crisp];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Calm => "Calm",
            Self::Balanced => "Balanced",
            Self::Crisp => "Crisp",
        }
    }

    /// Scales displacement / amplitude softly so motion never feels dizzying.
    pub const fn motion_scale(self) -> f32 {
        match self {
            Self::Calm => 0.58,
            Self::Balanced => 1.0,
            Self::Crisp => 1.28,
        }
    }

    /// Scales animation duration smoothly (Calm is gentler; Crisp is snappier).
    pub const fn speed_scale(self) -> f32 {
        match self {
            Self::Calm => 1.22,
            Self::Balanced => 1.0,
            Self::Crisp => 0.80,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuroraPreset {
    AllOn,
    CalmQol,
    Minimal,
    AllOff,
}

impl AuroraPreset {
    pub const ALL: [Self; 4] = [Self::AllOn, Self::CalmQol, Self::Minimal, Self::AllOff];

    pub const fn label(self) -> &'static str {
        match self {
            Self::AllOn => "All On",
            Self::CalmQol => "Calm QOL",
            Self::Minimal => "Minimal",
            Self::AllOff => "All Off",
        }
    }
}

/// Persisted user selector controlling every single one of the 540 Aurora micro-animations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuroraConfig {
    #[serde(default)]
    pub disabled_groups: Vec<String>,
    #[serde(default)]
    pub disabled_anims: Vec<u16>,
    #[serde(default)]
    pub intensity: AuroraIntensity,
}

impl Default for AuroraConfig {
    fn default() -> Self {
        Self {
            disabled_groups: Vec::new(),
            disabled_anims: Vec::new(),
            intensity: AuroraIntensity::Balanced,
        }
    }
}

impl AuroraConfig {
    pub fn total_count() -> usize {
        AURORA_ANIMATIONS.len()
    }

    pub fn is_group_enabled(&self, group: AuroraGroup) -> bool {
        !self.disabled_groups.iter().any(|s| s == group.slug())
    }

    pub fn is_enabled(&self, id: u16) -> bool {
        let Some(def) = AURORA_ANIMATIONS.get(id as usize) else {
            return false;
        };
        self.is_group_enabled(def.group) && !self.disabled_anims.contains(&id)
    }

    pub fn active_count(&self) -> usize {
        AURORA_ANIMATIONS.iter().filter(|a| self.is_enabled(a.id)).count()
    }

    pub fn group_counts(&self, group: AuroraGroup) -> (usize, usize) {
        let mut active = 0usize;
        let mut total = 0usize;
        for a in AURORA_ANIMATIONS {
            if a.group == group {
                total += 1;
                if self.is_enabled(a.id) {
                    active += 1;
                }
            }
        }
        (active, total)
    }

    pub fn toggle_group(&mut self, group: AuroraGroup) {
        let slug = group.slug();
        if let Some(pos) = self.disabled_groups.iter().position(|s| s == slug) {
            self.disabled_groups.remove(pos);
            // Also re-enable individually muted items in this group when turning the group back on.
            self.disabled_anims.retain(|id| {
                AURORA_ANIMATIONS
                    .get(*id as usize)
                    .is_some_and(|a| a.group != group)
            });
        } else {
            self.disabled_groups.push(slug.to_owned());
        }
    }

    pub fn set_group_enabled(&mut self, group: AuroraGroup, enabled: bool) {
        let currently = self.is_group_enabled(group);
        if currently != enabled {
            self.toggle_group(group);
        } else if enabled {
            self.disabled_anims.retain(|id| {
                AURORA_ANIMATIONS
                    .get(*id as usize)
                    .is_some_and(|a| a.group != group)
            });
        }
    }

    pub fn toggle_anim(&mut self, id: u16) {
        let Some(def) = AURORA_ANIMATIONS.get(id as usize) else {
            return;
        };
        if !self.is_group_enabled(def.group) {
            // Turning on a single animation inside a muted group re-opens that group with just this item active.
            let slug = def.group.slug();
            self.disabled_groups.retain(|s| s != slug);
            for a in AURORA_ANIMATIONS {
                if a.group == def.group && a.id != id && !self.disabled_anims.contains(&a.id) {
                    self.disabled_anims.push(a.id);
                }
            }
            return;
        }
        if let Some(pos) = self.disabled_anims.iter().position(|x| *x == id) {
            self.disabled_anims.remove(pos);
        } else {
            self.disabled_anims.push(id);
        }
    }

    pub fn apply_preset(&mut self, preset: AuroraPreset) {
        self.disabled_groups.clear();
        self.disabled_anims.clear();
        match preset {
            AuroraPreset::AllOn => {
                self.intensity = AuroraIntensity::Balanced;
            }
            AuroraPreset::CalmQol => {
                self.intensity = AuroraIntensity::Calm;
                self.disabled_groups.push(AuroraGroup::CalmAmbient.slug().to_owned());
                for a in AURORA_ANIMATIONS {
                    if !a.is_ambient && !a.calm_default {
                        self.disabled_anims.push(a.id);
                    }
                }
            }
            AuroraPreset::Minimal => {
                self.intensity = AuroraIntensity::Calm;
                for g in [
                    AuroraGroup::ScrollAndReveal,
                    AuroraGroup::IconsAndGlyphs,
                    AuroraGroup::BadgesAndCounters,
                    AuroraGroup::CalmAmbient,
                    AuroraGroup::HoverAndFocus,
                ] {
                    self.disabled_groups.push(g.slug().to_owned());
                }
            }
            AuroraPreset::AllOff => {
                for g in AuroraGroup::ALL {
                    self.disabled_groups.push(g.slug().to_owned());
                }
            }
        }
    }
}

/// Runtime IDs used directly by UI widgets (mapped onto real entries in `AURORA_ANIMATIONS`).
pub mod ids {
    pub const PRESS_PRODUCT_CARD: u16 = 0;
    pub const PRESS_CART_CIRCLE: u16 = 3;
    pub const PRESS_AI_SPARKLE: u16 = 6;
    pub const PRESS_CAT_FAB: u16 = 9;
    pub const PRESS_CAT_CHIP: u16 = 12;
    pub const PRESS_HDR_PROFILE: u16 = 15;
    pub const PRESS_HDR_CART: u16 = 18;
    pub const PRESS_HDR_BRUSH: u16 = 21;
    pub const PRESS_HDR_SETTINGS: u16 = 24;
    pub const PRESS_GALLERY_THUMB: u16 = 27;
    pub const PRESS_ADD_CART_BAR: u16 = 30;
    pub const PRESS_WISHLIST_BTN: u16 = 33;
    pub const PRESS_SHARE_BTN: u16 = 36;
    pub const PRESS_PRIMARY_PILL: u16 = 42;
    pub const PRESS_NAV_TAB: u16 = 45;

    pub const HOVER_PRODUCT_CARD: u16 = 48;
    pub const HOVER_SEARCH_ROW: u16 = 54;
    pub const HOVER_AURORA_ROW: u16 = 90;

    pub const SCREEN_ENTER_FADE: u16 = 93;
    pub const SCREEN_ENTER_RISE: u16 = 94;

    pub const REVEAL_FEED_CARD_FADE: u16 = 139;
    pub const REVEAL_FEED_CARD_RISE: u16 = 140;

    pub const NAV_PILL_GLIDE: u16 = 187;
    pub const NAV_BOTTOM_BAR_SLIDE: u16 = 189;

    pub const ICON_SPARKLES_POP: u16 = 229;
    pub const ICON_CART_POP: u16 = 232;
    pub const ICON_HEART_POP: u16 = 238;

    pub const BADGE_CART_POP: u16 = 277;
    pub const BADGE_CATALOG_POP: u16 = 280;
    pub const BADGE_SHOT_CNT_POP: u16 = 286;
    pub const BADGE_AURORA_CNT_POP: u16 = 313;

    pub const GALLERY_HERO_CROSSFADE: u16 = 321;
    pub const GALLERY_HERO_ZOOM_EASE: u16 = 322;
    pub const GALLERY_SHIMMER: u16 = 323;
    pub const GALLERY_THUMB_RING: u16 = 336;

    pub const TOGGLE_KNOB_SLIDE: u16 = 367;
    pub const TOGGLE_TRACK_BLEND: u16 = 368;

    pub const CHART_CALORIES_SWEEP: u16 = 412;
    pub const CHART_BAR_SWEEP: u16 = 415;

    pub const MODAL_TOAST_DRIFT: u16 = 458;
    pub const MODAL_BACKDROP_FADE: u16 = 469;

    pub const AMBIENT_PLUS_TITLE: u16 = 499;
    pub const AMBIENT_PLUS_WASH: u16 = 502;
    pub const AMBIENT_QWIK_GLOW: u16 = 505;
    pub const AMBIENT_LIVE_DOT: u16 = 508;
    pub const AMBIENT_SRCH_GLINT: u16 = 511;
    pub const AMBIENT_CARD_RIM: u16 = 514;
}

/// Lightweight damped micro-animation engine shared across all screens.
/// Zero allocations on hot paths after keys warm up; requests repaints ONLY while a value is settling.
pub struct AuroraEngine {
    values: HashMap<u64, f32>,
    last_time: f64,
    dt: f32,
    now: f64,
    dirty: bool,
    master_enabled: bool,
    intensity: AuroraIntensity,
}

impl Default for AuroraEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AuroraEngine {
    pub fn new() -> Self {
        Self {
            values: HashMap::with_capacity(256),
            last_time: 0.0,
            dt: 1.0 / 60.0,
            now: 0.0,
            dirty: false,
            master_enabled: true,
            intensity: AuroraIntensity::Balanced,
        }
    }

    pub fn begin_frame(&mut self, time: f64, master_enabled: bool, intensity: AuroraIntensity) {
        if self.last_time <= 0.0 {
            self.dt = 1.0 / 60.0;
        } else {
            self.dt = ((time - self.last_time) as f32).clamp(0.001, 0.05);
        }
        self.last_time = time;
        self.now = time;
        self.dirty = false;
        self.master_enabled = master_enabled;
        self.intensity = intensity;
        // Keep map bounded cleanly across long sessions with 3,000 items.
        if self.values.len() > 2400 {
            self.values.clear();
        }
    }

    pub fn needs_repaint(&self) -> bool {
        self.dirty
    }

    pub fn is_active(&self, cfg: &AuroraConfig, id: u16) -> bool {
        self.master_enabled && cfg.is_enabled(id)
    }

    pub fn now(&self) -> f64 {
        self.now
    }

    pub fn step_to(&mut self, key: u64, target: f32, duration_ms: f32, enabled: bool) -> f32 {
        if !enabled {
            self.values.insert(key, target);
            return target;
        }
        let dur_s = (duration_ms * self.intensity.speed_scale() / 1000.0).max(0.05);
        let cur = *self.values.entry(key).or_insert(target);
        let diff = target - cur;
        if diff.abs() < 0.002 {
            self.values.insert(key, target);
            return target;
        }
        // Exponential ease-out (frame-rate independent, calm zero-bounce settling).
        let k = 1.0 - (-self.dt * 5.2 / dur_s).exp();
        let next = cur + diff * k;
        self.values.insert(key, next);
        self.dirty = true;
        next
    }

    /// Starts a fresh 0→1 transition from 0 whenever `reset` is called (e.g. screen open or shot switch).
    pub fn restart(&mut self, key: u64) {
        self.values.insert(key, 0.0);
        self.dirty = true;
    }

    /// Smooth press scale (0.975× scaled subtly by intensity) when down or active.
    pub fn press_scale(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, down: bool) -> f32 {
        let on = self.is_active(cfg, id);
        let amp = 0.025 * self.intensity.motion_scale();
        let target = if down { 1.0 - amp } else { 1.0 };
        self.step_to(slot ^ ((id as u64) << 40), target, 125.0, on)
    }

    /// Gentle hover/focus lift (0..2.2pt scaled subtly by intensity).
    pub fn hover_lift(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, hovered: bool) -> f32 {
        let on = self.is_active(cfg, id);
        let target = if hovered { 2.0 * self.intensity.motion_scale() } else { 0.0 };
        self.step_to(slot ^ ((id as u64) << 40) ^ 0xA5, target, 175.0, on)
    }

    /// Reveal factor 0→1 for newly shown cards/rows/screens.
    pub fn reveal(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, duration_ms: f32) -> f32 {
        let key = slot ^ ((id as u64) << 40) ^ 0x5A;
        if !self.is_active(cfg, id) {
            self.values.insert(key, 1.0);
            return 1.0;
        }
        let cur = *self.values.entry(key).or_insert(0.0);
        if cur >= 0.998 {
            return 1.0;
        }
        let dur_s = (duration_ms * self.intensity.speed_scale() / 1000.0).max(0.08);
        let k = 1.0 - (-self.dt * 4.6 / dur_s).exp();
        let next = (cur + (1.0 - cur) * k).min(1.0);
        self.values.insert(key, next);
        self.dirty = true;
        next
    }

    /// Ultra-slow ambient wave in `[0.0, 1.0]` for subtle glows & live indicator dots.
    pub fn ambient_wave(&mut self, cfg: &AuroraConfig, id: u16, period_secs: f64, phase: f64) -> f32 {
        if !self.is_active(cfg, id) {
            return 0.5;
        }
        self.dirty = true;
        let p = period_secs.max(4.0);
        let t = (self.now / p) * std::f64::consts::TAU + phase;
        (0.5 + 0.5 * t.sin()) as f32
    }

    /// Subtle toggle knob position (`0.0` off → `1.0` on).
    pub fn switch_pos(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, on: bool) -> f32 {
        let enabled = self.is_active(cfg, id);
        self.step_to(slot ^ 0x3377, if on { 1.0 } else { 0.0 }, 165.0, enabled)
    }

    /// Smoothly glides an arbitrary position or progress value (e.g. nav pill X or bar width).
    pub fn glide(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, target: f32, duration_ms: f32) -> f32 {
        let enabled = self.is_active(cfg, id);
        self.step_to(slot ^ ((id as u64) << 36), target, duration_ms, enabled)
    }
}
