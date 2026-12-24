use quake_rust::data::{AppTab, DesignId};
use quake_rust::init_tls;
use quake_rust::state::{AppState, Overlay, ProfileTab, TradeMode};
use quake_rust::ui::QuakeApp;

fn main() -> eframe::Result<()> {
    init_tls();

    let args: Vec<String> = std::env::args().collect();
    let mut state = AppState::load();

    let mut screenshot_path: Option<String> = None;
    let mut wait_ms: u64 = 2500;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                screenshot_path = Some(args[i + 1].clone());
                i += 1;
            }
            "--wait-ms" if i + 1 < args.len() => {
                if let Ok(ms) = args[i + 1].parse() {
                    wait_ms = ms;
                }
                i += 1;
            }
            "--tab" if i + 1 < args.len() => {
                state.active_tab = match args[i + 1].as_str() {
                    "plus" | "quakeplus" => AppTab::QuakePlus,
                    "qwik" | "wallet" => AppTab::Qwik,
                    _ => AppTab::Home,
                };
                i += 1;
            }
            "--dark" => {
                state.data.is_dark_theme = true;
            }
            "--light" => {
                state.data.is_dark_theme = false;
            }
            "--design" if i + 1 < args.len() => {
                state.data.selected_design = match args[i + 1].as_str() {
                    "space" => DesignId::Space,
                    "cyberpunk" => DesignId::Cyberpunk,
                    "forest" => DesignId::Forest,
                    "painting" => DesignId::Painting,
                    "premium" => DesignId::Premium,
                    "ocean" => DesignId::Ocean,
                    "desert" => DesignId::Desert,
                    "mountain" => DesignId::Mountain,
                    "ai" => DesignId::Ai,
                    _ => DesignId::Farm,
                };
                i += 1;
            }
            "--overlay" if i + 1 < args.len() => {
                state.overlay = match args[i + 1].as_str() {
                    "cart" => Overlay::Cart,
                    "checkout" => Overlay::Checkout,
                    "themes" => Overlay::ThemeOptions,
                    "gallery" => Overlay::ThemeGallery,
                    "graph" => Overlay::QwikGraph,
                    "verify" => Overlay::VerificationTest,
                    "network" => Overlay::NetworkTest,
                    "buy" => Overlay::TradeQwik(TradeMode::Buy),
                    "sell" => Overlay::TradeQwik(TradeMode::Sell),
                    "send" => Overlay::SendQwik,
                    "history" => Overlay::TransactionHistory,
                    "profile" => Overlay::Profile(ProfileTab::Orders),
                    "account" => Overlay::Profile(ProfileTab::Account),
                    "language" => Overlay::Language,
                    "notifications" => Overlay::Notifications,
                    "signup" => Overlay::Signup,
                    "product" => Overlay::ProductDetails("1p"),
                    _ => Overlay::None,
                };
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 900.0])
            .with_min_inner_size([360.0, 640.0])
            .with_title("Quake (Pure Rust)"),
        ..Default::default()
    };

    eframe::run_native(
        "Quake",
        options,
        Box::new(move |cc| {
            let mut app = QuakeApp::with_state(cc, state);
            if let Some(path) = screenshot_path {
                app = app.with_screenshot(path, wait_ms);
            }
            Ok(Box::new(app))
        }),
    )
}
