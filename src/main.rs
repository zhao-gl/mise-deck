#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

extern crate gpui_kit as gpui;

mod app;
mod assets;
mod mise;
mod pages;
mod theme;
mod tray;
mod widgets;

use std::sync::Mutex;

use gpui::component::TitleBar;
use gpui::prelude::*;
use gpui::{App, Bounds, WindowBackgroundAppearance, WindowBounds, px, size};

use app::AppView;
use assets::AppAssets;

/// Owned by the main thread; installed inside `run` and shut down once the
/// GPUI event loop returns (removes the tray icon and joins the tray thread).
static TRAY: Mutex<Option<tray::Tray>> = Mutex::new(None);

fn main() {
    // 单实例保护：已有 Mise Deck 在运行时不创建新窗口，改为恢复并前置旧窗口。
    if !tray::acquire_single_instance() {
        return;
    }
    // Stable taskbar identity: groups this process under its own button and
    // lets Explorer keep the icon when the window is pinned.
    tray::init_process_identity();

    // `gpui-kit` is the single entry point: it supplies GPUI, the platform layer,
    // the Base root (opened by `gpui::open_window`), and GPUI Component.
    gpui::application()
        .with_assets(AppAssets)
        .run(|cx: &mut App| {
            gpui::init(cx);
            // Loading spinners are functional progress feedback, not decoration:
            // keep them rotating even when Windows "Animation effects" is off.
            // GPUI Kit otherwise mirrors the OS reduce-motion flag and freezes
            // every animation (Spinner included) into a static glyph.
            gpui::base::set_reduce_motion_preference(gpui::base::ReduceMotionPreference::Allow, cx);
            theme::load_theme_preference();
            theme::init_kit_theme(cx);

            // A desktop app should exit once its last window is gone.
            cx.on_window_closed(|cx, _window_id| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let mut options = TitleBar::window_options();
            options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1380.0), px(880.0)),
                cx,
            )));
            if let Some(titlebar) = options.titlebar.as_mut() {
                titlebar.title = Some("Mise Deck".into());
            }
            options.window_min_size = Some(size(px(1200.0), px(720.0)));
            options.window_background = WindowBackgroundAppearance::Opaque;

            gpui::open_window(options, cx, |window, cx| {
                cx.new(|cx| AppView::new(window, cx))
            })
            .detach_and_log_err(cx);
            // The embedded `app-icon.ico` (resource ID 1) is picked up as the
            // window-class icon; also push crisp large/small icons onto the
            // HWND so the taskbar and Alt+Tab use high-resolution artwork.
            tray::apply_window_icons();
            // Tray lives on its own Win32 message-loop thread; the handle is
            // stored so it can be shut down cleanly after GPUI returns.
            *TRAY.lock().unwrap() = tray::install();
            cx.activate(true);
        });
    if let Some(tray) = TRAY.lock().unwrap().take() {
        tray.shutdown();
    }
}
