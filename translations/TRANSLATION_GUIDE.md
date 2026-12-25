# Quake Rust v3.2.7 — Complete Translation Guide (`বঞ্জিও` & `Vangla`)

Welcome, translator! This folder contains **every single visible word, sentence, heading, button, tab, modal, toast, error message, setting, Aurora animation, and catalog product** inside **Quake (Pure Rust) v3.2.7** — with **zero omissions**.

---

## 1. About the App & Tone
**Quake** is a premium fresh-produce & artisan grocery shopping app for Android with an integrated digital coin wallet (**Qwik / QC**), AI product helper, customizable themes (Farm, Space, Cyberpunk, Forest, Painting, Premium, Ocean, Desert, Mountain, AI Theme), haptic controls, and **540** calm quality-of-life micro-animations (**Aurora**).

- **Tone:** Warm, clean, modern, premium yet concise.
- **UI Space:** Keep **buttons**, **bottom navigation tabs**, **badges**, and **section headers** short so they fit cleanly on 360–430dp phone screens without wrapping or truncating.

---

## 2. Two Language Tiers Inside Quake
Inside **Settings → Language**, the app splits languages into two distinct boxes:

1. **System Languages (`Full System` intensity — Top Box):**
   - **English** (`en`) — built-in source language
   - **বঞ্জিও** (`bonjio` / `bnj`) — **Bengali script** — full-system translation (replaces *every* heading, button, tab, modal, setting, Aurora label, and product!)
   - **Vangla** (`vangla` / `vng`) — **Latin script** — full-system translation (replaces *every* heading, button, tab, modal, setting, Aurora label, and product!)
2. **Other Languages (`Standard` intensity — Bottom Box):**
   - Hindi (`hi`), Tamil (`ta`), Bangla (`bn`), French (`fr`), German (`de`), Russian (`ru`)
   - Translates core content and shopping copy while keeping system headings and brand terms in English.

Because **বঞ্জিও** and **Vangla** are **Full System** languages, please translate **all** files in this folder for both languages.

---

## 3. Rules to Follow (Important!)
1. **Do NOT translate or alter format placeholders:**
   - Keep `{}`, `{0}`, `{name}`, `{id}`, `\n`, `**bold**`, `*italic*` intact.
   - Example: `"Quantity: {}"` → keep `{}` where the number belongs.
   - Example: `"**PRICE:** ₹{}"` → keep `**...**`, `₹`, and `{}`.
2. **Keep brand & technical tokens consistent (unless you intentionally localize them):**
   - `Quake`, `Quake+`, `Qwik`, `QC` (Qwik Coin), `₹` (Indian Rupee), `UPI`, `USDC`, `USDT`, `BTC`, `ETH`, `ERupee`, `IFSC`, `CVV`, `OTP`, `MM/YY`, `PoS`, `HACCP`, `MSC`, `ISO 22000`, `PDO`, `JAS`, `UMF`.
3. **Keep measurement units recognizable:**
   - `g`, `Kg`, `ml`, `L`, `pcs`, `kcal`, `mg/100g`, `mcg/100g`, `mg/kg`, `°C`, `ms`, `s`, `TH/s`, `24h`, `7D`, `30D`, `1Y`.
4. **Do NOT translate keys or IDs:**
   - Only fill in the empty `"bonjio"` and `"vangla"` values inside each JSON file (leave `"id"`, `"key"`, `"tier"`, `"locations"`, `"en"` untouched!).
5. **Consistency:**
   - Use **`03_catalog_unique_phrases.json`** first so words like `Organic`, `Reserve`, `Premium`, `Keep refrigerated`, and origin names stay 100% consistent across all 3,000 products!

---

## 4. Complete File Inventory (Zero Exceptions)

| File | Contents | Count |
|---|---|---:|
| [`01_ui_and_system_strings.md`](./01_ui_and_system_strings.md) | Human-readable Markdown table of **every UI, system, modal, toast, error, validation, theme, wallet, Quake+, nutrition, compound, certification, AI chat template, and date/time string** | **1,021** unique strings |
| [`01_ui_and_system_strings.json`](./01_ui_and_system_strings.json) | Same complete list in machine-importable JSON (`en`, `bonjio`, `vangla`) | **1,021** unique strings |
| [`02_aurora_540_animations.json`](./02_aurora_540_animations.json) | All 12 Aurora group labels/subtitles, 4 presets, 3 intensity levels, and **every single one of the 540 Aurora animations** (names + descriptions) | **31** controls + **540** animations |
| [`03_catalog_unique_phrases.json`](./03_catalog_unique_phrases.json) | Deduplicated glossary of every category, volume, origin, storage guide, and product-name word across the 3,000-item catalog | **258** origins, **65** storage guides, **832** name words |
| [`04_catalog_3000_products.json`](./04_catalog_3000_products.json) | **All 3,000 products verbatim** (`name`, `volume`, `origin`, `storage`, `description`) | **3,000** products |
| [`05_unfiltered_source_strings_audit.json`](./05_unfiltered_source_strings_audit.json) | Unfiltered raw audit dump of string literals across every `.rs` source file (excluding `catalog.rs` and `animations_catalog.rs`, which are exported in full above) for 100% verification | **25** source files |

---

## 5. Recommended Translation Order
1. **`01_ui_and_system_strings.json`** (core screens, buttons, headings, toasts, errors — highest immediate impact!)
2. **`02_aurora_540_animations.json`** (Aurora animation manager labels & 540 descriptions)
3. **`03_catalog_unique_phrases.json`** (glossary so catalog names/origins/storage stay uniform)
4. **`04_catalog_3000_products.json`** (complete 3,000-item catalog)

## 6. How to Return Translations
Simply fill in the `"bonjio"` and `"vangla"` fields in the `.json` files (or reply with the completed `.json` / `.md` tables) and keep the UTF-8 encoding intact. Once returned, they plug straight into the Quake Rust app's **Full System** language packs and immediately flip **বঞ্জিও** and **Vangla** from *Pending* to live!
