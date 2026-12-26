use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use crate::animations_catalog::AURORA_ANIMATIONS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuroraGroup {
    AuroraRibbons,
    ShimmerAndSheen,
    GlowAndAura,
    ParticlesAndSparkles,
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
    CommerceAndCart,
}

impl AuroraGroup {
    pub const ALL: [Self; 16] = [
        Self::AuroraRibbons,
        Self::ShimmerAndSheen,
        Self::GlowAndAura,
        Self::ParticlesAndSparkles,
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
        Self::CommerceAndCart,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            Self::AuroraRibbons => "aurora_ribbons",
            Self::ShimmerAndSheen => "shimmer_and_sheen",
            Self::GlowAndAura => "glow_and_aura",
            Self::ParticlesAndSparkles => "particles_and_sparkles",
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
            Self::CommerceAndCart => "commerce_and_cart",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::AuroraRibbons => "Aurora Sky & Light Ribbons",
            Self::ShimmerAndSheen => "Specular Shimmers & Sheens",
            Self::GlowAndAura => "Breathing Auras & Border Orbits",
            Self::ParticlesAndSparkles => "Drifting Sparkles & Motes",
            Self::PressAndTap => "Elastic Press & Tactile Springs",
            Self::HoverAndFocus => "Lift, Tilt & Focus Halos",
            Self::ScreenAndSheet => "Screen & Sheet Transitions",
            Self::ScrollAndReveal => "Cascade & Scroll Reveals",
            Self::NavAndTabs => "Gliding Nav Pills & Bar Motion",
            Self::IconsAndGlyphs => "Icon Pops & Twinkles",
            Self::BadgesAndCounters => "Badges, Price Rolls & Pops",
            Self::ImageAndGallery => "Gallery Slide & Ken Burns",
            Self::TogglesAndSelectors => "Switches, Variants & Steppers",
            Self::ChartsAndProgress => "Meters, Rings & Chart Sweeps",
            Self::ModalsAndToasts => "Toasts, Sheets & Drain Bars",
            Self::CommerceAndCart => "Cart, Bundle & Checkout Flair",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::AuroraRibbons => "Flowing northern-lights sky curtains",
            Self::ShimmerAndSheen => "Crisp diagonal light streaks on CTAs & cards",
            Self::GlowAndAura => "Luminous halo pulses & orbiting edge arcs",
            Self::ParticlesAndSparkles => "Gentle floating motes & twinkling starlight",
            Self::PressAndTap => "0.93× elastic press & springy release",
            Self::HoverAndFocus => "4pt buoyant lift & accent focus rims",
            Self::ScreenAndSheet => "20pt kinetic rise & translucent veil fades",
            Self::ScrollAndReveal => "Staggered 22pt cascade & pop-in reveals",
            Self::NavAndTabs => "Elastic gliding pills & smooth bar slides",
            Self::IconsAndGlyphs => "Energetic 1.14× tap pops & glyph nudges",
            Self::BadgesAndCounters => "Spring pops & flash washes on price/qty",
            Self::ImageAndGallery => "Real-photo slide crossfades & Ken Burns pan",
            Self::TogglesAndSelectors => "Stretchy thumb glides & glowing borders",
            Self::ChartsAndProgress => "Fluid 0->target% sweeps on basis changes",
            Self::ModalsAndToasts => "Spring drop-ins with live timer drain bars",
            Self::CommerceAndCart => "Variant rolls, bundle bursts & subscribe glow",
        }
    }

    pub const fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::AuroraRibbons => [0, 229, 195],
            Self::ShimmerAndSheen => [56, 189, 248],
            Self::GlowAndAura => [168, 85, 247],
            Self::ParticlesAndSparkles => [251, 191, 36],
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
            Self::CommerceAndCart => [249, 115, 22],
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
            Self::Crisp => "Vivid",
        }
    }

    /// Clearly visible amplitude scaling (Balanced feels unmistakably alive vs Default!).
    pub const fn motion_scale(self) -> f32 {
        match self {
            Self::Calm => 0.65,
            Self::Balanced => 1.15,
            Self::Crisp => 1.55,
        }
    }

    pub const fn speed_scale(self) -> f32 {
        match self {
            Self::Calm => 1.25,
            Self::Balanced => 0.96,
            Self::Crisp => 0.78,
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
            Self::CalmQol => "Showcase",
            Self::Minimal => "Minimal",
            Self::AllOff => "All Off",
        }
    }
}

/// Persisted user selector controlling every single one of the 1,000 Aurora animations.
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
                self.intensity = AuroraIntensity::Crisp;
            }
            AuroraPreset::Minimal => {
                self.intensity = AuroraIntensity::Calm;
                for g in [
                    AuroraGroup::AuroraRibbons,
                    AuroraGroup::ParticlesAndSparkles,
                    AuroraGroup::ShimmerAndSheen,
                    AuroraGroup::GlowAndAura,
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

/// Runtime animation IDs mapped directly into the 1,000-entry `AURORA_ANIMATIONS` catalog.
pub mod ids {
    // AuroraRibbons: 0..64
    pub const RIBBON_TOP_HEADER: u16 = 0;
    pub const RIBBON_QUAKE_PLUS: u16 = 4;
    pub const RIBBON_QWIK_SKY: u16 = 8;
    pub const RIBBON_BANNER: u16 = 16;
    pub const RIBBON_AURORA_UI: u16 = 20;
    pub const AMBIENT_PLUS_TITLE: u16 = 4;

    // ShimmerAndSheen: 64..128
    pub const SHIMMER_ADD_CART: u16 = 64;
    pub const SHIMMER_CARD: u16 = 68;
    pub const SHIMMER_ACTIVE_CHIP: u16 = 72;
    pub const SHIMMER_STICKY_BAR: u16 = 80;

    // GlowAndAura: 128..192
    pub const GLOW_NAV_PILL: u16 = 128;
    pub const GLOW_CTA: u16 = 132;
    pub const GLOW_FAB: u16 = 136;
    pub const GLOW_THUMB_RING: u16 = 140;
    pub const GLOW_QWIK_CARD: u16 = 144;
    pub const AMBIENT_LIVE_DOT: u16 = 156;

    // ParticlesAndSparkles: 192..256
    pub const PARTICLES_PLUS: u16 = 192;
    pub const PARTICLES_QWIK: u16 = 196;
    pub const PARTICLES_AURORA_UI: u16 = 200;
    pub const PARTICLES_VERIF: u16 = 204;

    // PressAndTap: 256..318
    pub const PRESS_PRODUCT_CARD: u16 = 256;
    pub const PRESS_CART_CIRCLE: u16 = 259;
    pub const PRESS_AI_SPARKLE: u16 = 262;
    pub const PRESS_CAT_FAB: u16 = 265;
    pub const PRESS_CAT_CHIP: u16 = 268;
    pub const PRESS_GALLERY_THUMB: u16 = 283;
    pub const PRESS_NAV_TAB: u16 = 301;
    pub const PRESS_VARIANT: u16 = 304;
    pub const PRESS_QTY: u16 = 307;

    // HoverAndFocus: 318..380
    pub const HOVER_PRODUCT_CARD: u16 = 318;

    // ScreenAndSheet: 380..442
    pub const SCREEN_ENTER_FADE: u16 = 380;
    pub const SCREEN_ENTER_RISE: u16 = 381;

    // ScrollAndReveal: 442..504
    pub const REVEAL_FEED_CARD_FADE: u16 = 442;
    pub const REVEAL_FEED_CARD_RISE: u16 = 443;

    // NavAndTabs: 504..566
    pub const NAV_PILL_GLIDE: u16 = 504;
    pub const NAV_BOTTOM_BAR_SLIDE: u16 = 506;
    pub const STICKY_BAR_SLIDE: u16 = 543;

    // IconsAndGlyphs: 566..628
    pub const ICON_POP: u16 = 566;

    // BadgesAndCounters: 628..690
    pub const BADGE_CART_POP: u16 = 628;

    // ImageAndGallery: 690..752
    pub const GALLERY_KEN_BURNS: u16 = 690;
    pub const GALLERY_HERO_CROSSFADE: u16 = 691;
    pub const GALLERY_SHIMMER: u16 = 692;

    // TogglesAndSelectors: 752..814
    pub const TOGGLE_KNOB_SLIDE: u16 = 752;

    // ChartsAndProgress: 814..876
    pub const CHART_CALORIES_SWEEP: u16 = 814;
    pub const CHART_BASIS_MORPH: u16 = 816;

    // ModalsAndToasts: 876..938
    pub const MODAL_TOAST_DRIFT: u16 = 876;
    pub const MODAL_TOAST_DRAIN: u16 = 877;

    // CommerceAndCart: 938..1000
    pub const COMMERCE_PRICE_ROLL: u16 = 938;
}

/// High-visibility, silky-smooth spring & ambient Aurora animation engine.
/// Completely inactive when `AnimationStyle::Default` is selected so Default vs Aurora is unmistakable!
pub struct AuroraEngine {
    values: HashMap<u64, f32>,
    velocities: HashMap<u64, f32>,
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
            values: HashMap::with_capacity(512),
            velocities: HashMap::with_capacity(256),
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
        if self.values.len() > 3000 {
            self.values.clear();
            self.velocities.clear();
        }
    }

    pub fn master_enabled(&self) -> bool {
        self.master_enabled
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

    /// Exponential ease-out (frame-rate independent).
    pub fn step_to(&mut self, key: u64, target: f32, duration_ms: f32, enabled: bool) -> f32 {
        if !enabled {
            self.values.insert(key, target);
            self.velocities.insert(key, 0.0);
            return target;
        }
        let dur_s = (duration_ms * self.intensity.speed_scale() / 1000.0).max(0.05);
        let cur = *self.values.entry(key).or_insert(target);
        let diff = target - cur;
        if diff.abs() < 0.0015 {
            self.values.insert(key, target);
            return target;
        }
        let k = 1.0 - (-self.dt * 4.8 / dur_s).exp();
        let next = cur + diff * k;
        self.values.insert(key, next);
        self.dirty = true;
        next
    }

    /// Under-damped spring producing a crisp tactile rebound (0.93x -> 1.03x -> 1.0x!).
    pub fn spring_to(&mut self, key: u64, target: f32, stiffness: f32, damping: f32, enabled: bool) -> f32 {
        if !enabled {
            self.values.insert(key, target);
            self.velocities.insert(key, 0.0);
            return target;
        }
        let cur = *self.values.entry(key).or_insert(target);
        let mut vel = *self.velocities.entry(key).or_insert(0.0);
        let dt = self.dt.min(0.033);
        let acc = (target - cur) * stiffness - vel * damping;
        vel += acc * dt;
        let next = cur + vel * dt;
        if (target - next).abs() < 0.001 && vel.abs() < 0.005 {
            self.values.insert(key, target);
            self.velocities.insert(key, 0.0);
            return target;
        }
        self.values.insert(key, next);
        self.velocities.insert(key, vel);
        self.dirty = true;
        next
    }

    pub fn restart(&mut self, key: u64) {
        self.values.insert(key, 0.0);
        self.velocities.insert(key, 0.0);
        self.dirty = true;
    }

    pub fn restart_prefix(&mut self, prefix_xor: u64) {
        self.values.insert(prefix_xor, 0.0);
        self.velocities.insert(prefix_xor, 0.0);
        self.dirty = true;
    }

    /// Noticeably tactile elastic press scale (0.93x down, gentle overshoot on release).
    pub fn press_scale(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, down: bool) -> f32 {
        let on = self.is_active(cfg, id);
        let amp = (0.068 * self.intensity.motion_scale()).min(0.11);
        let target = if down { 1.0 - amp } else { 1.0 };
        self.spring_to(slot ^ ((id as u64) << 40), target, 420.0, 22.0, on)
    }

    /// Clearly visible hover/focus lift (up to 4.5pt!).
    pub fn hover_lift(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, hovered: bool) -> f32 {
        let on = self.is_active(cfg, id);
        let target = if hovered { 4.0 * self.intensity.motion_scale() } else { 0.0 };
        self.spring_to(slot ^ ((id as u64) << 40) ^ 0xA5, target, 320.0, 22.0, on)
    }

    /// Noticeable cascade reveal (`0.0 -> 1.0` over ~360-540ms).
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
        let dur_s = (duration_ms * self.intensity.speed_scale() / 1000.0).max(0.10);
        let k = 1.0 - (-self.dt * 4.2 / dur_s).exp();
        let next = (cur + (1.0 - cur) * k).min(1.0);
        self.values.insert(key, next);
        self.dirty = true;
        next
    }

    /// Living ambient wave in `[0.0, 1.0]`. Requests smooth repaint when active.
    pub fn ambient_wave(&mut self, cfg: &AuroraConfig, id: u16, period_secs: f64, phase: f64) -> f32 {
        if !self.is_active(cfg, id) {
            return 0.5;
        }
        self.dirty = true;
        let p = (period_secs * self.intensity.speed_scale() as f64).max(1.8);
        let t = (self.now / p) * std::f64::consts::TAU + phase;
        (0.5 + 0.5 * t.sin()) as f32
    }

    /// Sweeping 0..1 sawtooth shimmer phase (pauses gently between sweeps so it looks classy).
    pub fn shimmer_phase(&mut self, cfg: &AuroraConfig, id: u16, period_secs: f64) -> Option<f32> {
        if !self.is_active(cfg, id) {
            return None;
        }
        self.dirty = true;
        let p = (period_secs * self.intensity.speed_scale() as f64).max(1.5);
        let frac = ((self.now % p) / p) as f32;
        if frac < 0.62 {
            Some(frac / 0.62)
        } else {
            None
        }
    }

    /// Strictly per-item one-shot shimmer sweep triggered ONLY on the specific hovered/held card.
    /// Returns `None` for every untouched card so holding one card NEVER shines across siblings.
    pub fn per_card_shimmer(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, active: bool, sweep_secs: f32) -> Option<f32> {
        if !self.is_active(cfg, id) {
            return None;
        }
        let key = slot ^ ((id as u64) << 40) ^ 0x5EED;
        if !active {
            self.values.insert(key, -1.0);
            return None;
        }
        let cur = *self.values.entry(key).or_insert(-1.0);
        if cur < 0.0 {
            self.values.insert(key, 0.0);
            self.dirty = true;
            return Some(0.0);
        }
        let dur = (sweep_secs * self.intensity.speed_scale()).max(0.35);
        if cur >= 1.0 {
            return None;
        }
        let next = (cur + self.dt / dur).min(1.0);
        self.values.insert(key, next);
        self.dirty = true;
        Some(next)
    }

    pub fn switch_pos(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, on: bool) -> f32 {
        let enabled = self.is_active(cfg, id);
        self.spring_to(slot ^ 0x3377, if on { 1.0 } else { 0.0 }, 380.0, 24.0, enabled)
    }

    pub fn glide(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, target: f32, duration_ms: f32) -> f32 {
        let enabled = self.is_active(cfg, id);
        self.step_to(slot ^ ((id as u64) << 36), target, duration_ms, enabled)
    }

    pub fn spring_glide(&mut self, cfg: &AuroraConfig, id: u16, slot: u64, target: f32) -> f32 {
        let enabled = self.is_active(cfg, id);
        self.spring_to(slot ^ ((id as u64) << 36), target, 300.0, 21.0, enabled)
    }

    /// Subtle breathing Ken Burns zoom & pan for active hero photograph (`zoom: 1.0..1.055`, `px/py`).
    pub fn ken_burns(&mut self, cfg: &AuroraConfig, id: u16) -> (f32, f32, f32) {
        if !self.is_active(cfg, id) {
            return (1.0, 0.5, 0.5);
        }
        self.dirty = true;
        let t = (self.now / 9.0) * std::f64::consts::TAU;
        let ms = self.intensity.motion_scale().min(1.4);
        let zoom = 1.0 + (0.5 + 0.5 * t.sin() as f32) * 0.048 * ms;
        let px = 0.5 + (t * 0.7).cos() as f32 * 0.025 * ms;
        let py = 0.5 + (t * 0.5).sin() as f32 * 0.022 * ms;
        (zoom, px, py)
    }
}
