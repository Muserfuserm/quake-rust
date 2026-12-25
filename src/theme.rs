use egui::Color32;

use crate::data::{AiThemeConfig, DesignId};

#[derive(Debug, Clone, Copy)]
pub struct ThemeDef {
    pub id: DesignId,
    pub name: &'static str,
    pub description: &'static str,
    pub image_query: &'static str,
    pub banner_queries: &'static [&'static str],
    pub accent: Color32,
    pub soft_bg: Color32,
    pub requires_dark: bool,
    pub banner_alpha: u8,
}

pub const THEMES: &[ThemeDef] = &[
    ThemeDef {
        id: DesignId::Ai,
        name: "AI Theme",
        description: "Create custom themes using AI",
        image_query: "https://images.pexels.com/photos/41513518/pexels-photo-41513518.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/41513518/pexels-photo-41513518.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/41803981/pexels-photo-41803981.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/14042937/pexels-photo-14042937.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/8339244/pexels-photo-8339244.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(139, 92, 246),
        soft_bg: Color32::from_rgb(229, 223, 248),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Farm,
        name: "Farm",
        description: "Natural & organic design with earthy tones",
        image_query: "https://images.pexels.com/photos/6135325/pexels-photo-6135325.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/6135325/pexels-photo-6135325.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/26835759/pexels-photo-26835759.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/7457035/pexels-photo-7457035.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/33557002/pexels-photo-33557002.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(255, 69, 0),
        soft_bg: Color32::from_rgb(255, 243, 224),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Space,
        name: "Space",
        description: "Futuristic design with cosmic elements",
        image_query: "https://images.pexels.com/photos/20647886/pexels-photo-20647886.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/20647886/pexels-photo-20647886.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/12521190/pexels-photo-12521190.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/9497788/pexels-photo-9497788.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(139, 92, 246),
        soft_bg: Color32::from_rgb(229, 223, 248),
        requires_dark: true,
        banner_alpha: 128,
    },
    ThemeDef {
        id: DesignId::Cyberpunk,
        name: "Cyberpunk",
        description: "Neon-lit futuristic urban aesthetic",
        image_query: "https://images.pexels.com/photos/18867525/pexels-photo-18867525.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/18867525/pexels-photo-18867525.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/38942567/pexels-photo-38942567.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/12284665/pexels-photo-12284665.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/28122495/pexels-photo-28122495.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(33, 150, 243),
        soft_bg: Color32::from_rgb(227, 242, 253),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Forest,
        name: "Forest",
        description: "Lush woodland inspired design",
        image_query: "https://images.pexels.com/photos/35218571/pexels-photo-35218571.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/35218571/pexels-photo-35218571.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/34541950/pexels-photo-34541950.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/12630287/pexels-photo-12630287.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/38055007/pexels-photo-38055007.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(76, 175, 80),
        soft_bg: Color32::from_rgb(232, 245, 233),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Painting,
        name: "Painting",
        description: "Artistic watercolor inspired theme",
        image_query: "https://images.pexels.com/photos/3625632/pexels-photo-3625632.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/3625632/pexels-photo-3625632.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/39348022/pexels-photo-39348022.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/23947907/pexels-photo-23947907.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/30644920/pexels-photo-30644920.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(255, 105, 180),
        soft_bg: Color32::from_rgb(252, 228, 236),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Premium,
        name: "Premium",
        description: "Luxury focused elegant design",
        image_query: "https://images.pexels.com/photos/8068653/pexels-photo-8068653.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/8068653/pexels-photo-8068653.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/4880794/pexels-photo-4880794.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/15470414/pexels-photo-15470414.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(184, 134, 11),
        soft_bg: Color32::from_rgb(255, 248, 225),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Ocean,
        name: "Ocean",
        description: "Calming underwater inspired theme",
        image_query: "https://images.pexels.com/photos/17022298/pexels-photo-17022298.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/17022298/pexels-photo-17022298.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/36295207/pexels-photo-36295207.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/28408414/pexels-photo-28408414.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/3154149/pexels-photo-3154149.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(0, 188, 212),
        soft_bg: Color32::from_rgb(224, 247, 250),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Desert,
        name: "Desert",
        description: "Warm desert sunset aesthetics",
        image_query: "https://images.pexels.com/photos/35970236/pexels-photo-35970236.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/35970236/pexels-photo-35970236.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/19316865/pexels-photo-19316865.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/35962891/pexels-photo-35962891.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/28638840/pexels-photo-28638840.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(222, 184, 135),
        soft_bg: Color32::from_rgb(251, 233, 231),
        requires_dark: false,
        banner_alpha: 178,
    },
    ThemeDef {
        id: DesignId::Mountain,
        name: "Mountain",
        description: "Majestic mountain landscapes",
        image_query: "https://images.pexels.com/photos/41389578/pexels-photo-41389578.jpeg?auto=compress&cs=tinysrgb&w=600",
        banner_queries: &[
            "https://images.pexels.com/photos/41389578/pexels-photo-41389578.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/35746272/pexels-photo-35746272.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/12214780/pexels-photo-12214780.jpeg?auto=compress&cs=tinysrgb&w=960",
            "https://images.pexels.com/photos/29435884/pexels-photo-29435884.jpeg?auto=compress&cs=tinysrgb&w=960",
        ],
        accent: Color32::from_rgb(176, 190, 197),
        soft_bg: Color32::from_rgb(236, 239, 241),
        requires_dark: false,
        banner_alpha: 178,
    },
];

pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_elevated: Color32,
    pub surface_subtle: Color32,
    pub text: Color32,
    pub text_strong: Color32,
    pub text_muted: Color32,
    pub text_subtle: Color32,
    pub placeholder: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub accent: Color32,
    pub accent_tint10: Color32,
    pub accent_tint15: Color32,
    pub accent_tint20: Color32,
    pub soft_bg: Color32,
    pub icon_color: Color32,
    pub icon_muted: Color32,
    pub banner_alpha: u8,
    pub is_dark: bool,
    pub def: &'static ThemeDef,
}

impl Palette {
    pub fn build(design: DesignId, is_dark: bool, ai_theme: Option<&AiThemeConfig>) -> Self {
        let def = THEMES.iter().find(|t| t.id == design).unwrap_or(&THEMES[1]);
        let accent = if design == DesignId::Ai {
            ai_theme
                .and_then(|cfg| parse_hex_color(&cfg.color_hex))
                .unwrap_or(def.accent)
        } else {
            def.accent
        };

        let with_alpha = |c: Color32, a: u8| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a);

        Self {
            bg: if is_dark { Color32::from_rgb(18, 18, 18) } else { Color32::from_rgb(248, 248, 248) },
            surface: if is_dark { Color32::from_rgb(26, 26, 26) } else { Color32::WHITE },
            surface_elevated: if is_dark { Color32::from_rgb(42, 42, 42) } else { Color32::from_rgb(248, 248, 248) },
            surface_subtle: if is_dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 13)
            } else {
                Color32::from_rgb(248, 248, 248)
            },
            text: if is_dark { Color32::WHITE } else { Color32::from_rgb(51, 51, 51) },
            text_strong: if is_dark { Color32::WHITE } else { Color32::from_rgb(26, 26, 26) },
            text_muted: if is_dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 153)
            } else {
                Color32::from_rgb(102, 102, 102)
            },
            text_subtle: if is_dark { Color32::from_rgb(153, 153, 153) } else { Color32::from_rgb(102, 102, 102) },
            placeholder: if is_dark { Color32::from_rgb(102, 102, 102) } else { Color32::from_rgb(153, 153, 153) },
            border: if is_dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 26)
            } else {
                Color32::from_rgb(238, 238, 238)
            },
            border_strong: if is_dark { Color32::from_rgb(51, 51, 51) } else { Color32::from_rgb(238, 238, 238) },
            accent,
            accent_tint10: with_alpha(accent, 26),
            accent_tint15: with_alpha(accent, 38),
            accent_tint20: with_alpha(accent, 51),
            soft_bg: if is_dark { with_alpha(accent, 26) } else { def.soft_bg },
            icon_color: if is_dark { Color32::WHITE } else { Color32::from_rgb(74, 74, 74) },
            icon_muted: if is_dark { Color32::from_rgb(153, 153, 153) } else { Color32::from_rgb(102, 102, 102) },
            banner_alpha: def.banner_alpha,
            is_dark,
            def,
        }
    }
}

pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let s = hex.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            Some(Color32::from_rgb(r, g, b))
        }
        3 => {
            let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
            Some(Color32::from_rgb(r, g, b))
        }
        _ => None,
    }
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}
