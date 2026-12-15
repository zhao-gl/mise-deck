pub use gpui::rgb;
use gpui::{Rgba, px, rgba};
use std::sync::atomic::{AtomicBool, Ordering};

/// 深色主题开关；所有 theme::* 调色板函数据此选择亮/暗取值。
static DARK_MODE: AtomicBool = AtomicBool::new(false);

// ----- Core palette: warm paper + deep forest + fresh mint -----
pub const CANVAS: u32 = 0xF3F0E8;
pub const SURFACE: u32 = 0xFCFBF7;
pub const SURFACE_ALT: u32 = 0xF7F4EE;
pub const SURFACE_SUNK: u32 = 0xEEEAE0;
pub const BORDER: u32 = 0xE5E0D5;
pub const BORDER_STRONG: u32 = 0xD5CFC1;
pub const INK: u32 = 0x131C18;
pub const TEXT: u32 = 0x1A2420;
pub const TEXT_SECONDARY: u32 = 0x5F6B65;
pub const TEXT_MUTED: u32 = 0x8C948F;

pub const SIDEBAR: u32 = 0x0B1311;
pub const SIDEBAR_ELEVATED: u32 = 0x121C19;
pub const SIDEBAR_ACTIVE: u32 = 0x1C2D26;
pub const SIDEBAR_BORDER: u32 = 0x1B2722;
pub const SIDEBAR_TEXT: u32 = 0xA9B7B1;
pub const SIDEBAR_MUTED: u32 = 0x6E8079;

pub const LIME: u32 = 0xC2F56D;
pub const MINT: u32 = 0x1FA56C;
pub const MINT_DEEP: u32 = 0x11734B;
pub const MINT_SOFT: u32 = 0xE2F3EA;

pub const DANGER: u32 = 0xD14B45;
pub const DANGER_SOFT: u32 = 0xFBE9E7;
pub const WARN: u32 = 0xC67A22;
pub const WARN_SOFT: u32 = 0xFBEFD9;
pub const INFO: u32 = 0x3F72C9;

pub const TERMINAL_BG: u32 = 0x0E1513;
pub const TERMINAL_BORDER: u32 = 0x22302B;
pub const TERMINAL_TEXT: u32 = 0xD6E2DC;
pub const TERMINAL_MUTED: u32 = 0x63766E;
pub const TERMINAL_GREEN: u32 = 0x9BE27A;
pub const TERMINAL_AMBER: u32 = 0xF0BE72;

#[cfg(target_os = "windows")]
pub const FONT_UI: &str = "Microsoft YaHei UI";
#[cfg(target_os = "macos")]
pub const FONT_UI: &str = "PingFang SC";
#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub const FONT_UI: &str = "Noto Sans CJK SC";

#[cfg(target_os = "windows")]
pub const FONT_MONO: &str = "Cascadia Mono";
#[cfg(target_os = "macos")]
pub const FONT_MONO: &str = "SF Mono";
#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub const FONT_MONO: &str = "JetBrains Mono";

#[cfg(target_os = "windows")]
pub const FONT_DISPLAY: &str = "Segoe UI";
#[cfg(target_os = "macos")]
pub const FONT_DISPLAY: &str = "SF Pro Display";
#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub const FONT_DISPLAY: &str = "Inter";

pub fn canvas() -> Rgba {
    rgb(pick(CANVAS, 0x0F1513))
}
pub fn surface() -> Rgba {
    rgb(pick(SURFACE, 0x151D1A))
}
pub fn surface_alt() -> Rgba {
    rgb(pick(SURFACE_ALT, 0x1A2420))
}
pub fn surface_sunk() -> Rgba {
    rgb(pick(SURFACE_SUNK, 0x0C1210))
}

/// 小图标按钮等控件的 hover 底色：暗色下要比 surface 稍亮，避免 hover 变黑。
pub fn hover_surface() -> Rgba {
    if is_dark() {
        rgb(0x263B32)
    } else {
        rgb(SURFACE_SUNK)
    }
}
pub fn border() -> Rgba {
    rgb(pick(BORDER, 0x2A3631))
}
pub fn border_strong() -> Rgba {
    rgb(pick(BORDER_STRONG, 0x394740))
}

/// 卡片内部分割线的柔和颜色（比普通边框更接近底色）。
pub fn hairline() -> Rgba {
    alpha(0x8C8375, if is_dark() { 0.10 } else { 0.08 })
}
pub fn ink() -> Rgba {
    // busy pill 等深色提示块在亮暗主题下都保持深墨底，避免暗色下变太亮。
    rgb(INK)
}
pub fn text() -> Rgba {
    rgb(pick(TEXT, 0xE5ECE7))
}
pub fn text_secondary() -> Rgba {
    rgb(pick(TEXT_SECONDARY, 0xA9B7B0))
}
pub fn text_muted() -> Rgba {
    rgb(pick(TEXT_MUTED, 0x7F9088))
}
pub fn danger() -> Rgba {
    rgb(pick(DANGER, 0xE36D64))
}
pub fn danger_soft() -> Rgba {
    rgb(pick(DANGER_SOFT, 0x3A211F))
}
pub fn warn() -> Rgba {
    rgb(pick(WARN, 0xE0A24E))
}
pub fn warn_soft() -> Rgba {
    rgb(pick(WARN_SOFT, 0x352B18))
}
pub fn mint() -> Rgba {
    rgb(pick(MINT, 0x3BD09A))
}
pub fn mint_deep() -> Rgba {
    rgb(pick(MINT_DEEP, 0x6FDFAB))
}
pub fn mint_soft() -> Rgba {
    rgb(pick(MINT_SOFT, 0x17332A))
}
pub fn lime() -> Rgba {
    rgb(LIME)
}
pub fn sidebar() -> Rgba {
    rgb(SIDEBAR)
}
pub fn sidebar_elevated() -> Rgba {
    rgb(SIDEBAR_ELEVATED)
}
pub fn sidebar_border() -> Rgba {
    rgb(SIDEBAR_BORDER)
}
pub fn sidebar_muted() -> Rgba {
    rgb(SIDEBAR_MUTED)
}
pub fn terminal_bg() -> Rgba {
    rgb(TERMINAL_BG)
}
pub fn terminal_border() -> Rgba {
    rgb(TERMINAL_BORDER)
}
pub fn terminal_text() -> Rgba {
    rgb(TERMINAL_TEXT)
}
pub fn terminal_muted() -> Rgba {
    rgb(TERMINAL_MUTED)
}
pub fn terminal_green() -> Rgba {
    rgb(TERMINAL_GREEN)
}
pub fn terminal_amber() -> Rgba {
    rgb(TERMINAL_AMBER)
}

/// 当前是否启用深色主题。
pub fn is_dark() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}

/// 设置深色主题开关（只更新调色板；GPUI Kit 主题需重新投影）。
pub fn set_dark(enabled: bool) {
    DARK_MODE.store(enabled, Ordering::Relaxed);
}

/// 主题偏好的本地文件路径（%LOCALAPPDATA%/mise-deck/theme.txt）。
fn theme_pref_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| {
        std::path::PathBuf::from(dir)
            .join("mise-deck")
            .join("theme.txt")
    })
}

/// 启动时读取上次保存的主题偏好（dark=深色，其余=亮色）。
pub fn load_theme_preference() {
    if let Some(path) = theme_pref_path() {
        if let Ok(text) = std::fs::read_to_string(path) {
            set_dark(text.trim() == "dark");
        }
    }
}

/// 保存当前主题偏好，供下次启动恢复。
pub fn save_theme_preference() {
    if let Some(path) = theme_pref_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, if is_dark() { "dark" } else { "light" });
    }
}

/// 在亮色/暗色两个取值间按当前主题选择。
fn pick(light: u32, dark: u32) -> u32 {
    if is_dark() { dark } else { light }
}

/// Pack an `0xRRGGBB` color with an alpha channel in `0.0..=1.0`.
pub fn alpha(hex: u32, a: f32) -> Rgba {
    let a = (a.clamp(0.0, 1.0) * 255.0).round() as u32;
    rgba((hex << 8) | a)
}

// ---------------------------------------------------------------------------
// GPUI Kit theme projection
// ---------------------------------------------------------------------------

/// Project the warm-paper / forest palette onto GPUI Kit's global theme so every
/// component (Button, Input, Tag, Dialog, Notification, TitleBar, Sidebar…)
/// speaks the same visual language as our custom surfaces.
pub fn init_kit_theme(cx: &mut gpui::App) {
    use gpui::component::{Theme, ThemeMode};

    Theme::change(ThemeMode::Light, None, cx);
    Theme::update(cx, |theme| {
        theme.font_family = FONT_UI.into();
        theme.mono_font_family = FONT_MONO.into();
        // Kit components size themselves in rem (h_7 = 1.75rem, p_2 = 0.5rem).
        // 16px is their intended base: sidebar rows become 28px tall with 8px
        // gaps instead of the cramped 24.5px they collapse to at 14px.
        theme.font_size = px(16.);
        theme.mono_font_size = px(12.);
        theme.radius = px(10.);
        theme.radius_lg = px(16.);
        theme.shadow = false;
        // 代码块（配置页 / 诊断页）的滚动条要一直可见，方便发现可滚动。
        theme.scrollbar_mode = gpui::component::scroll::ScrollbarMode::Always;
        // A focused input already gets a 1px mint border from its focused
        // style; the kit's 3px outer focus band reads far too heavy on our
        // compact warm-paper form fields, so keep just the thin tinted edge.
        theme.focus_ring = false;

        theme.background = h(pick(CANVAS, 0x0F1513));
        theme.foreground = h(pick(TEXT, 0xE5ECE7));
        theme.popover = h(pick(SURFACE, 0x151D1A));
        theme.popover_foreground = h(pick(TEXT, 0xE5ECE7));
        theme.border = h(pick(BORDER, 0x2A3631));
        theme.input = h(pick(0xDCD7CB, 0x33443D));
        theme.ring = h(pick(MINT, 0x3BD09A));
        theme.caret = h(pick(MINT_DEEP, 0x6FDFAB));
        theme.selection = alpha(0x8FD9B8, 0.42).into();
        theme.overlay = alpha(0x07110D, 0.56).into();

        // Primary actions: deep ink buttons on warm paper, lime on dark.
        // 暗色下主按钮用低亮度墨绿，避免右上角按钮在暗底上太亮。
        theme.primary = if is_dark() { h(0x264438) } else { h(INK) };
        theme.primary_hover = if is_dark() { h(0x305849) } else { h(0x273B32) };
        theme.primary_active = if is_dark() { h(0x1E382E) } else { h(0x1B2B24) };
        theme.primary_foreground = if is_dark() { h(0xF2FAF6) } else { h(0xFAFAF7) };
        theme.button_primary = theme.primary;
        theme.button_primary_hover = theme.primary_hover;
        theme.button_primary_active = theme.primary_active;
        theme.button_primary_foreground = theme.primary_foreground;

        // Neutral surfaces & secondary buttons.
        theme.secondary = h(pick(SURFACE_ALT, 0x1A2420));
        theme.secondary_hover = h(pick(0xEFEBE1, 0x24302B));
        theme.secondary_active = h(pick(0xE7E2D6, 0x2B3933));
        theme.secondary_foreground = h(pick(TEXT, 0xE5ECE7));
        theme.button = h(pick(SURFACE, 0x151D1A));
        theme.button_hover = h(pick(SURFACE_ALT, 0x263B32));
        theme.button_active = h(pick(SURFACE_SUNK, 0x0C1210));
        theme.button_foreground = h(pick(TEXT, 0xE5ECE7));
        theme.button_secondary = h(pick(SURFACE_ALT, 0x1A2420));
        theme.button_secondary_hover = h(pick(0xEFEBE1, 0x24302B));
        theme.button_secondary_active = h(pick(0xE7E2D6, 0x2B3933));
        theme.button_secondary_foreground = h(pick(TEXT, 0xE5ECE7));

        theme.muted = h(pick(SURFACE_SUNK, 0x0C1210));
        theme.muted_foreground = h(pick(TEXT_MUTED, 0x7F9088));
        theme.accent = h(pick(MINT_SOFT, 0x1E3D32));
        theme.accent_foreground = h(pick(MINT_DEEP, 0x6FDFAB));

        // Status colors. `warning` doubles as the lime hero CTA.
        theme.danger = h(pick(DANGER, 0xE36D64));
        theme.danger_hover = h(0xB93E39);
        theme.danger_active = h(0xA83631);
        theme.danger_foreground = h(0xFFFFFF);
        theme.button_danger = h(pick(DANGER, 0xE36D64));
        theme.button_danger_hover = h(0xB93E39);
        theme.button_danger_active = h(0xA83631);
        theme.button_danger_foreground = h(0xFFFFFF);

        theme.success = h(pick(MINT, 0x3BD09A));
        theme.success_hover = h(0x178A59);
        theme.success_active = h(0x11734B);
        theme.success_foreground = h(0xFFFFFF);
        theme.button_success = h(pick(MINT, 0x3BD09A));
        theme.button_success_hover = h(0x178A59);
        theme.button_success_active = h(0x11734B);
        theme.button_success_foreground = h(0xFFFFFF);

        theme.info = h(pick(INFO, 0x6E9FEF));
        theme.info_hover = h(0x3565B5);
        theme.info_active = h(0x2D58A0);
        theme.info_foreground = h(0xFFFFFF);
        theme.button_info = h(pick(INFO, 0x6E9FEF));
        theme.button_info_hover = h(0x3565B5);
        theme.button_info_active = h(0x2D58A0);
        theme.button_info_foreground = h(0xFFFFFF);

        theme.warning = h(LIME);
        theme.warning_hover = h(0xD3FF85);
        theme.warning_active = h(0xAEE85C);
        theme.warning_foreground = h(0x142018);
        theme.button_warning = h(LIME);
        theme.button_warning_hover = h(0xD3FF85);
        theme.button_warning_active = h(0xAEE85C);
        theme.button_warning_foreground = h(0x142018);

        // Sidebar.
        theme.sidebar = h(SIDEBAR);
        theme.sidebar_foreground = h(SIDEBAR_TEXT);
        theme.sidebar_accent = h(SIDEBAR_ACTIVE);
        theme.sidebar_accent_foreground = h(0xF4F8F5);
        theme.sidebar_border = h(SIDEBAR_BORDER);
        theme.sidebar_primary = h(pick(MINT, 0x3BD09A));
        theme.sidebar_primary_foreground = h(0xFFFFFF);

        // Title bar & scrollbars.
        theme.title_bar = h(pick(CANVAS, 0x0F1513));
        // 标题栏外框的底边统一设为透明：左侧深色品牌块在 app.rs 里单独画
        // 暗柔色的 border_b（0x121A17），画布一侧保持干净。
        theme.title_bar_border = alpha(0x0B1311, 0.0).into();
        // 滚动条轨道透明：代码块是深色底，亮色主题下白色轨道会成一条亮带。
        theme.scrollbar = alpha(0x000000, 0.0).into();
        theme.scrollbar_thumb = h(pick(0xD2CBBD, 0x3A4A43));
        theme.scrollbar_thumb_hover = h(pick(0xB5AD9D, 0x51635A));

        // Lists & tables (ListItem rows, dialogs, menus, tooltips).
        theme.colors.list = h(pick(SURFACE, 0x151D1A));
        theme.colors.list_hover = h(pick(SURFACE_ALT, 0x263B32));
        theme.colors.list_active = h(pick(0xEAF5EF, 0x1D332B));
        theme.colors.list_active_border = h(pick(0xC7E3D4, 0x31594A));
        theme.colors.list_even = h(pick(SURFACE_ALT, 0x1A2420));
        theme.colors.list_head = h(pick(SURFACE_ALT, 0x1A2420));
        theme.colors.list_highlight_foreground = h(pick(MINT_DEEP, 0x6FDFAB));
        theme.table = h(pick(SURFACE, 0x151D1A));
        theme.table_hover = h(pick(SURFACE_ALT, 0x263B32));
        theme.table_active = h(pick(MINT_SOFT, 0x17332A));
        theme.table_active_border = h(pick(0xC7E3D4, 0x31594A));
        theme.table_even = h(pick(SURFACE_ALT, 0x1A2420));
        theme.table_head = h(pick(SURFACE_ALT, 0x1A2420));
        theme.table_head_foreground = h(pick(TEXT_SECONDARY, 0xA9B7B0));
    });
}

fn h(hex: u32) -> gpui::Hsla {
    rgb(hex).into()
}
