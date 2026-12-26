use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use flate2::read::GzDecoder;

use crate::data::Language;

const BONJIO_GZ: &[u8] = include_bytes!("../assets/lang/bonjio.tsv.gz");
const VANGLA_GZ: &[u8] = include_bytes!("../assets/lang/vangla.tsv.gz");

#[derive(Debug, Clone)]
pub struct ProductText {
    pub name: String,
    pub volume: String,
    pub origin: String,
    pub storage: String,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct LanguagePack {
    ui: HashMap<String, String>,
    anims: Vec<(String, String)>,
    products: HashMap<String, ProductText>,
}

static BONJIO_PACK: OnceLock<LanguagePack> = OnceLock::new();
static VANGLA_PACK: OnceLock<LanguagePack> = OnceLock::new();

fn unescape(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn decode_pack(gz: &[u8]) -> LanguagePack {
    let mut raw = String::new();
    let mut dec = GzDecoder::new(gz);
    if dec.read_to_string(&mut raw).is_err() {
        return LanguagePack::default();
    }
    let mut ui = HashMap::with_capacity(1100);
    let mut anims = vec![(String::new(), String::new()); crate::animations::AURORA_ANIMATIONS.len()];
    let mut products = HashMap::with_capacity(3000);

    for line in raw.lines() {
        let mut parts = line.split('\t');
        match parts.next() {
            Some("U") => {
                if let (Some(en), Some(loc)) = (parts.next(), parts.next()) {
                    let loc_s = unescape(loc);
                    if !loc_s.is_empty() {
                        ui.insert(unescape(en), loc_s);
                    }
                }
            }
            Some("A") => {
                if let (Some(id_s), Some(name), Some(desc)) = (parts.next(), parts.next(), parts.next()) {
                    if let Ok(id) = id_s.parse::<usize>() {
                        if let Some(slot) = anims.get_mut(id) {
                            *slot = (unescape(name), unescape(desc));
                        }
                    }
                }
            }
            Some("P") => {
                if let (Some(id), Some(name), Some(vol), Some(orig), Some(stor), Some(desc)) = (
                    parts.next(),
                    parts.next(),
                    parts.next(),
                    parts.next(),
                    parts.next(),
                    parts.next(),
                ) {
                    products.insert(
                        id.to_owned(),
                        ProductText {
                            name: unescape(name),
                            volume: unescape(vol),
                            origin: unescape(orig),
                            storage: unescape(stor),
                            description: unescape(desc),
                        },
                    );
                }
            }
            _ => {}
        }
    }
    LanguagePack { ui, anims, products }
}

pub fn pack_for(lang: Language) -> Option<&'static LanguagePack> {
    match lang {
        Language::Bonjio => Some(BONJIO_PACK.get_or_init(|| decode_pack(BONJIO_GZ))),
        Language::Vangla => Some(VANGLA_PACK.get_or_init(|| decode_pack(VANGLA_GZ))),
        _ => None,
    }
}

/// Returns the full-system localized string for `Bonjio` or `Vangla`, falling back to `en`.
/// Zero heap allocation after the pack is lazily loaded once!
pub fn tx<'a>(lang: Language, en: &'a str) -> &'a str {
    if let Some(p) = pack_for(lang) {
        if let Some(val) = p.ui.get(en) {
            return val.as_str();
        }
    }
    en
}

/// Returns a `'static` localized string slice when `en` is a `'static` literal (used inside `tr(lang)`).
pub fn tx_static(lang: Language, en: &'static str) -> &'static str {
    if let Some(p) = pack_for(lang) {
        if let Some(val) = p.ui.get(en) {
            return val.as_str();
        }
    }
    en
}

/// Returns localized Aurora animation name & description for `Bonjio` or `Vangla`.
pub fn anim_name<'a>(lang: Language, id: u16, en: &'a str) -> &'a str {
    if let Some(p) = pack_for(lang) {
        if let Some((name, _)) = p.anims.get(id as usize) {
            if !name.is_empty() {
                return name.as_str();
            }
        }
    }
    en
}

pub fn anim_desc<'a>(lang: Language, id: u16, en: &'a str) -> &'a str {
    if let Some(p) = pack_for(lang) {
        if let Some((_, desc)) = p.anims.get(id as usize) {
            if !desc.is_empty() {
                return desc.as_str();
            }
        }
    }
    en
}

/// Returns localized product metadata (`name`, `volume`, `origin`, `storage`, `description`) for `Bonjio`/`Vangla`.
pub fn product_text(lang: Language, id: &str) -> Option<&'static ProductText> {
    pack_for(lang).and_then(|p| p.products.get(id))
}

pub fn prod_name<'a>(lang: Language, p: &'a crate::data::Product) -> &'a str {
    product_text(lang, p.id).map(|t| t.name.as_str()).unwrap_or(p.name)
}

pub fn prod_name_by_id<'a>(lang: Language, id: &str, fallback: &'a str) -> &'a str {
    product_text(lang, id).map(|t| t.name.as_str()).unwrap_or(fallback)
}

pub fn prod_volume<'a>(lang: Language, p: &'a crate::data::Product) -> &'a str {
    product_text(lang, p.id).map(|t| t.volume.as_str()).unwrap_or(p.volume)
}

pub fn prod_origin<'a>(lang: Language, p: &'a crate::data::Product) -> &'a str {
    product_text(lang, p.id).map(|t| t.origin.as_str()).unwrap_or(p.origin)
}

pub fn prod_origin_by_id<'a>(lang: Language, id: &str, fallback: &'a str) -> &'a str {
    product_text(lang, id).map(|t| t.origin.as_str()).unwrap_or(fallback)
}

pub fn prod_storage<'a>(lang: Language, p: &'a crate::data::Product) -> &'a str {
    product_text(lang, p.id).map(|t| t.storage.as_str()).unwrap_or(p.storage)
}

pub fn prod_desc<'a>(lang: Language, p: &'a crate::data::Product) -> &'a str {
    product_text(lang, p.id).map(|t| t.description.as_str()).unwrap_or(p.description)
}

/// Pack entry counts (useful for unit tests and diagnostics).
pub fn pack_counts(lang: Language) -> (usize, usize, usize) {
    pack_for(lang)
        .map(|p| (p.ui.len(), p.anims.iter().filter(|(n, _)| !n.is_empty()).count(), p.products.len()))
        .unwrap_or((0, 0, 0))
}
