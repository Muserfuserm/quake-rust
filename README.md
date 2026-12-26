# Quake (Pure Rust Edition)

A clean, zero-bloat **pure Rust** (`eframe`/`egui 0.38` + `glow`) rewrite of **Quake & Qwik Coin** targeting both **Android (`NativeActivity`)** and **Linux desktop**.

> Installs side-by-side with the original Expo/JS app (`com.quake.app`) under package ID `com.quake.rust`.

## JS / Expo vs Pure Rust Comparison

| Metric | Original O1 Gist | Expo / JS App (`quake-app`) | Pure Rust (`quake-rust`) |
| --- | ---: | ---: | ---: |
| Source lines | 15,037 | 11,868 (`src/`) | **7,978 (`src/`)** |
| Workspace size | single file | 1.8 GB | **2.0 MB assets** (incl. 5 Noto fonts) |
| Release APK size | crashes on export | 40,088,071 B (38.2 MB) | **13,795,911 B (13.2 MB)** |
| APK entries | — | RN + Hermes + Expo + JS bundle | **8 files total** (`libquake_rust.so` × 2) |
| Runtime deps | React / Expo / WebView | Hermes + React Native + AndroidX | **Stock Android (`libc`, `libm`, `libdl`, `liblog`, `libandroid`)** |
| Android 15 16 KB align | — | — | **Verified (`zipalign -P 16`)** |
| Signature | — | v2 | **v2 + v3 verified** |

## Bloat & Bugs Fixed in the Rewrite

1. **Deduplicated product catalog**: Removed 2 accidental exact duplicates (`59n` White Asparagus, `48n` Purple Kohlrabi) → **211 unique products** stored as static `&'static [Product]` with zero runtime JSON parse cost. (Distinct size/UMF variants `56n`/`24d` and `36p`/`48p` are preserved.)
2. **Consistent discount pricing**: Unified `Product::discounted_price()` across cards, details, cart, and checkout (fixes the JS bug where `ProductDetailsScreen` charged full price on `Casual` 15% and `Daily` 8% items).
3. **Cart badge accuracy**: Header badge counts total item quantity (`cart_total_qty()`) instead of unique line count.
4. **Reconciled Qwik Coin stats**: Fixed contradictory node/supply figures across Wallet & Analytics (`1,245` Active Nodes, `125M QC` Circulating Supply, `₹125M` Market Cap, `₹1.2M` 24h Volume, Protocol `v2.1.4`).
5. **Deduplicated Trade & Card forms**: Merged duplicated `BuyQwik` + `SellQwik` into `TradeMode`, shared `render_card_form` across Checkout and Buy Qwik, and added real local validation (`validate_card`).
6. **Deterministic analytics curve**: Replaced flickering `Math.random()` inside `useMemo` with deterministic `graph_series()`.
7. **Locked security alerts**: `NotificationSettings.security_alerts` is enforced `true` on load, in UI, and on save.
8. **Real 7-language localization**: Replaced single-word JS stub with real translations across English, Hindi, Tamil, Bangla, French, German, and Russian (bundled Noto Sans + Devanagari + Tamil + Bengali fonts).
9. **Wired UI & Animation styles**: Persisted and visually wired `Clean`/`Pro` (`card_frame` borders) and `Default`/`Aurora` (Quake+ hero pulse).
10. **Catalog-grounded visual search**: Matches keywords across all 211 items instead of always falling back to `"French Lemons"`.
11. **Working auth flows**: Implemented functional Guest Sign-In and local 6-digit Email OTP flow (replaced `"Coming Soon"` stubs).
12. **Theme-aware gradients & glyph polish**: Replaced hardcoded orange gradients under Space theme and replaced unsupported Unicode glyphs with Noto-safe symbols (`~`, `+`, `-`).
13. **Zero unused overlays / icon font bloat**: Pure immediate-mode `egui` mounts only the active overlay; 60+ crisp pure-Rust vector icons replace icon fonts.

## Blazingly Fast Image Pipeline (`src/image_loader.rs`)

- **L1 GPU texture cache**: Bounded LRU (160 textures) for 0ms repeat frames.
- **L2 persistent disk cache**: Stores compressed `<hash>.img` + pre-decoded `<hash>_<dim>.rgba` raw RGBA frames for zero-decode repeat/offline loads.
- **Canonical prefetch alignment**: Prefetch sizes match exact display resolutions (`480px` product cards, `420px` theme gallery) for 100% L1 hits after prefetch and ~50% smaller disk cache (37 MB → 19 MB in QA).
- **8-thread keep-alive HTTP pool**: Pure-Rust `ureq 3.6` + `rustls` (`ring` + `webpki-roots`), request deduplication, LIFO priority queue (visible images preempt prefetches), worker-side downsampling (`FilterType::Triangle`), retry with backoff, 12 uploads/frame drain cap, cover-crop UVs, and 120ms fade-in.
- **Live diagnostics**: Profile → Account shows real-time L1 textures, L2 disk files/size, hit rate, active workers, **Retry Failed**, and **Clear Cache**.

## Building

### Desktop (Linux)

```bash
cargo test
cargo run --bin quake-desktop
```

Headless screenshot flags (desktop only):

```bash
xvfb-run -a ./target/debug/quake-desktop --tab home --design farm --light --wait-ms 2500 --screenshot home.png
```

### Android Release APK (`arm64-v8a` + `armeabi-v7a`)

Requires Rust targets `aarch64-linux-android` & `armv7-linux-androideabi`, Android NDK `27.1.12297006`, and SDK build-tools `35.0.0` (configured in `.cargo/config.toml` and `build_apk.sh`):

```bash
./build_apk.sh /path/to/Quake-Rust-v3.2.7.apk
```
