use gpui::component::button::{Button, ButtonVariants};
use gpui::component::spinner::Spinner;
use gpui::component::tag::Tag;
use gpui::component::{Disableable, Icon, Sizable, Size};
use gpui::{
    AnyElement, Div, ElementId, FontWeight, IntoElement, Rgba, SharedString, Styled, div,
    prelude::*, px, rgb, svg,
};

use crate::theme;

/// Shared row height for the left-hand tool lists (Tools + Discover) so both
/// pages scan with the same rhythm instead of drifting a few pixels apart.
pub const LIST_ROW_HEIGHT: f32 = 64.0;
pub const LIST_ROW_GAP: f32 = 6.0;

// ---------------------------------------------------------------------------
// Icons
// ---------------------------------------------------------------------------

/// Raw SVG icon for custom surfaces (cards, empty states, badges…).
pub fn icon(name: &str, size: f32, color: Rgba) -> gpui::Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_none()
        .text_color(color)
}

/// GPUI Kit `Icon` for component APIs (`Button::icon`, `SidebarMenuItem::icon`…).
pub fn component_icon(
    name: impl Into<SharedString>,
    size: f32,
    color: impl Into<gpui::Hsla>,
) -> Icon {
    Icon::default()
        .path(name)
        .with_size(px(size))
        .text_color(color)
}

/// Component icon that inherits the surrounding text color when painted.
pub fn ink_icon(name: &str, size: f32) -> Icon {
    Icon::default()
        .path(format!("icons/{name}.svg"))
        .with_size(px(size))
}

/// GPUI Kit `Spinner` painted with our own Solar refresh glyph.
pub fn spinner(size: f32, color: Rgba) -> Spinner {
    Spinner::new()
        .icon(component_icon("icons/loader-circle.svg", size, color))
        .with_size(px(size))
        .color(color.into())
}

// ---------------------------------------------------------------------------
// Surfaces & typography
// ---------------------------------------------------------------------------

pub fn card() -> Div {
    div()
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .rounded(px(18.))
}

pub fn eyebrow(text: impl Into<SharedString>, color: Rgba) -> Div {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(text.into())
}

pub fn hairline() -> Div {
    div().h(px(1.)).w_full().bg(theme::hairline())
}

// ---------------------------------------------------------------------------
// Buttons — thin wrappers around `gpui_component::button::Button`
// ---------------------------------------------------------------------------

/// Dark ink primary button.
pub fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    enabled: bool,
) -> Button {
    let fg = if enabled {
        rgb(0xFAFAF7)
    } else {
        rgb(0x9AA29D)
    };
    let button = Button::new(id)
        .primary()
        .label(label)
        .disabled(!enabled)
        .h(px(38.))
        .px(px(15.))
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .when(enabled, |button| button.cursor_pointer());
    match icon_name {
        Some(name) => button.icon(component_icon(format!("icons/{name}.svg"), 15., fg)),
        None => button,
    }
}

/// Lime accent button, designed for the dark hero surface.
pub fn accent_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    enabled: bool,
) -> Button {
    let fg = if enabled {
        rgb(0x142018)
    } else {
        rgb(0x7E8F86)
    };
    let button = Button::new(id)
        .warning()
        .label(label)
        .disabled(!enabled)
        .h(px(38.))
        .px(px(15.))
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .when(enabled, |button| button.cursor_pointer());
    match icon_name {
        Some(name) => button.icon(component_icon(format!("icons/{name}.svg"), 15., fg)),
        None => button,
    }
}

/// Neutral outlined surface button.
pub fn soft_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    enabled: bool,
) -> Button {
    soft_button_sized(id, label, icon_name, enabled, 36., 12.)
}

pub fn soft_button_sized(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    enabled: bool,
    height: f32,
    padding_x: f32,
) -> Button {
    let fg = if enabled {
        theme::text()
    } else {
        rgb(0xA8AEA9)
    };
    let button = Button::new(id)
        .outline()
        .label(label)
        .disabled(!enabled)
        .h(px(height))
        .px(px(padding_x))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .when(enabled, |button| button.cursor_pointer());
    match icon_name {
        Some(name) => button.icon(component_icon(format!("icons/{name}.svg"), 14., fg)),
        None => button,
    }
}

/// Soft green action button (used for "设为全局" / "升级").
pub fn mint_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    enabled: bool,
    height: f32,
    padding_x: f32,
) -> Button {
    let fg = if enabled {
        theme::mint_deep()
    } else {
        rgb(0x9DB5A8)
    };
    let button = Button::new(id)
        .success()
        .outline()
        .label(label)
        .disabled(!enabled)
        .h(px(height))
        .px(px(padding_x))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .when(enabled, |button| button.cursor_pointer());
    match icon_name {
        Some(name) => button.icon(component_icon(format!("icons/{name}.svg"), 14., fg)),
        None => button,
    }
}

/// Quiet danger button (red text, outlined).
pub fn danger_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    enabled: bool,
    height: f32,
    padding_x: f32,
) -> Button {
    let fg = if enabled {
        theme::danger()
    } else {
        rgb(0xC5B6B4)
    };
    let button = Button::new(id)
        .danger()
        .outline()
        .label(label)
        .disabled(!enabled)
        .h(px(height))
        .px(px(padding_x))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .when(enabled, |button| button.cursor_pointer());
    match icon_name {
        Some(name) => button.icon(component_icon(format!("icons/{name}.svg"), 14., fg)),
        None => button,
    }
}

/// Square icon-only button with a subtle outline.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon_name: &'static str,
    color: Rgba,
    enabled: bool,
    size: f32,
) -> Button {
    let fg = if enabled { color } else { theme::text_muted() };
    Button::new(id)
        .outline()
        .disabled(!enabled)
        .icon(component_icon(
            format!("icons/{icon_name}.svg"),
            size * 0.44,
            fg,
        ))
        .with_size(px(size))
        .when(enabled, |button| button.cursor_pointer())
}

/// Header refresh control: a normal outlined icon button that turns into the
/// same-sized tile with an animated spinner while `spinning`.
pub fn refresh_button(
    id: impl Into<ElementId>,
    spinning: bool,
    enabled: bool,
    size: f32,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    if spinning {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size))
            .rounded(px(10.))
            .border_1()
            .border_color(theme::border())
            .bg(theme::surface())
            .child(spinner(size * 0.42, theme::mint_deep()))
            .into_any_element()
    } else {
        icon_button(id, "refresh-cw", theme::text_secondary(), enabled, size)
            .on_click(on_click)
            .into_any_element()
    }
}

/// Quiet ghost action with optional leading icon.
pub fn text_action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    color: Rgba,
) -> Button {
    let button = Button::new(id)
        .ghost()
        .label(label)
        .with_size(Size::Small)
        .h(px(28.))
        .px(px(8.))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .cursor_pointer();
    match icon_name {
        Some(name) => button.icon(component_icon(format!("icons/{name}.svg"), 13., color)),
        None => button,
    }
}

// ---------------------------------------------------------------------------
// Badges — built on `gpui_component::tag::Tag`
// ---------------------------------------------------------------------------

/// Status / meta pill with a deterministic 22px height so rows that do and
/// do not carry one still line up.
pub fn badge(text: impl Into<SharedString>, fg: Rgba, bg: Rgba, dot: bool) -> Tag {
    Tag::custom(bg.into(), fg.into(), bg.into())
        .with_size(Size::Medium)
        .rounded(px(6.))
        .h(px(22.))
        .px(px(8.))
        .py(px(0.))
        .gap(px(5.))
        .line_height(px(13.))
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .when(dot, |el| el.child(div().size(px(5.)).rounded_full().bg(fg)))
        .child(text.into())
}

/// Compact number pill for sidebar menus (fixed 20px height).
pub fn count_pill(text: impl Into<SharedString>, fg: Rgba, bg: Rgba) -> Tag {
    Tag::custom(bg.into(), fg.into(), bg.into())
        .with_size(Size::Small)
        .rounded_full()
        .h(px(20.))
        .min_w(px(22.))
        .px(px(7.))
        .py(px(0.))
        .justify_center()
        .line_height(px(12.))
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub fn active_badge() -> Tag {
    badge("当前启用", theme::mint_deep(), theme::mint_soft(), true)
}

pub fn installed_badge() -> Tag {
    badge("已安装", rgb(0x5F6B65), rgb(0xEFEEE9), false)
}

pub fn update_badge() -> Tag {
    badge("可更新", theme::warn(), theme::warn_soft(), true)
}

pub fn dot_label(text: impl Into<SharedString>, color: Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(11.5))
        .text_color(color)
        .child(div().size(px(6.)).rounded_full().bg(color))
        .child(text.into())
}

// ---------------------------------------------------------------------------
// Tool identity badges
// ---------------------------------------------------------------------------

pub struct ToolVisual {
    pub brand: Option<&'static str>,
    pub glyph: String,
    pub fg: Rgba,
    pub bg: Rgba,
}

/// Brand table: aliases (mise registry names) -> Simple Icons slug + tint.
/// Every glyph is monochrome white-on-transparent, so GPUI's SVG alpha mask
/// can tint it with the brand's foreground colour on a soft tile.
const BRANDS: &[(&[&str], &str, u32, u32)] = &[
    (
        &["node", "nodejs", "nodedotjs"],
        "nodedotjs",
        0x3F8B34,
        0xE5F3E0,
    ),
    (&["bun"], "bun", 0x8A5A2B, 0xF8EDDB),
    (&["deno"], "deno", 0x1F2937, 0xE8EBEF),
    (&["rust", "rustup"], "rust", 0xBF5C2B, 0xFBEBE1),
    (&["python", "python3", "pypy"], "python", 0x2F6FA6, 0xE5F0F9),
    (&["go", "golang"], "go", 0x0A8FAF, 0xE1F5FA),
    (
        &["java", "openjdk", "temurin", "zulu"],
        "openjdk",
        0xC65325,
        0xFCE9DF,
    ),
    (
        &["maven", "apachemaven", "mvn"],
        "apachemaven",
        0xB71C36,
        0xFBE5EA,
    ),
    (&["zig"], "zig", 0xB8780A, 0xFDF1D8),
    (&["ruby"], "ruby", 0xC0322C, 0xFBE8E6),
    (&["php"], "php", 0x5A5FA5, 0xECECF8),
    (&["dotnet"], "dotnet", 0x5631B8, 0xEDE8FB),
    (&["uv"], "uv", 0x6A4BC0, 0xEEE9FB),
    (&["pnpm"], "pnpm", 0xC2780C, 0xFBF0D9),
    (&["yarn"], "yarn", 0x2B7BB9, 0xE3F0F9),
    (&["npm"], "npm", 0xC12127, 0xFBE6E6),
    (&["typescript", "tsc"], "typescript", 0x2F74C0, 0xE5EFFA),
    (&["vite"], "vite", 0x7C5CDB, 0xF0EBFC),
    (&["next", "nextjs"], "nextdotjs", 0x111111, 0xECECEC),
    (&["astro"], "astro", 0xB84E1A, 0xFCECE3),
    (&["hugo", "hugo-extended"], "hugo", 0xC2497C, 0xFBE8F1),
    (&["biome"], "biome", 0x2F6FD1, 0xE5F0FB),
    (&["eslint"], "eslint", 0x4B32C3, 0xECE8FB),
    (&["prettier"], "prettier", 0x9A5B2A, 0xF8EEE3),
    (&["turbo", "turborepo"], "turbo", 0xB8326B, 0xFBE8F0),
    (&["webpack"], "webpack", 0x1B5E8C, 0xE4EFF7),
    (&["esbuild"], "esbuild", 0xA85A16, 0xFAEEE1),
    (&["swc"], "swc", 0xC2780C, 0xFBF0D9),
    (&["rolldown"], "rolldown", 0xC2461E, 0xFBE9E3),
    (&["kotlin"], "kotlin", 0x6F45D8, 0xEEE9FB),
    (&["swift"], "swift", 0xD2521E, 0xFBEAE2),
    (&["dart"], "dart", 0x0E7FA8, 0xE2F3F9),
    (&["flutter"], "flutter", 0x1E7FB5, 0xE4F2FA),
    (&["scala", "scala-cli"], "scala", 0xA8232D, 0xFBE5E7),
    (&["elixir"], "elixir", 0x5B3A8C, 0xEEE8F6),
    (&["erlang"], "erlang", 0xA3262F, 0xFBE5E7),
    (&["haskell"], "haskell", 0x4A3F8C, 0xECEAF8),
    (&["julia"], "julia", 0x1F5E8C, 0xE3F0F8),
    (&["lua"], "lua", 0x2C4F8C, 0xE5EDF8),
    (&["perl"], "perl", 0x2D5F8A, 0xE4F0F8),
    (&["r", "rlang"], "r", 0x2B5FAD, 0xE5EEFA),
    (&["ocaml"], "ocaml", 0xB85E1A, 0xFBEDE1),
    (&["nim"], "nim", 0xA8901C, 0xFAF5D9),
    (&["crystal"], "crystal", 0x1F1F1F, 0xECECEC),
    (&["gradle"], "gradle", 0x0B8A78, 0xE0F5F2),
    (&["terraform"], "terraform", 0x6B46C1, 0xEEE9FB),
    (&["opentofu"], "opentofu", 0xB58A16, 0xFAF3DA),
    (&["kubernetes", "kubectl"], "kubernetes", 0x2965CC, 0xE5EEFB),
    (&["helm"], "helm", 0x2456A6, 0xE4ECF9),
    (&["podman"], "podman", 0x6B4C9A, 0xEFEAF7),
    (&["docker"], "docker", 0x1D6FB8, 0xE4F0FA),
    (&["ansible"], "ansible", 0xB3262E, 0xFBE5E6),
    (&["vagrant"], "vagrant", 0x1F6FA8, 0xE4F1F9),
    (&["packer"], "packer", 0x1F9CA8, 0xE2F5F7),
    (
        &["gcloud", "google-cloud-sdk", "googlecloud"],
        "googlecloud",
        0x2B6FC4,
        0xE5EFFA,
    ),
    (&["fly", "flyctl"], "flydotio", 0x6B4FBB, 0xEEEAFB),
    (&["git"], "git", 0xC93A1F, 0xFBE9E4),
    (&["neovim", "nvim"], "neovim", 0x2E8B57, 0xE5F4EB),
    (&["vim"], "vim", 0x2E7D32, 0xE6F4E7),
    (&["helix", "hx"], "helix", 0x6B4FBB, 0xEEEAFB),
    (&["bash", "gnubash"], "gnubash", 0x3A4A42, 0xE9EEEC),
    (&["zsh"], "zsh", 0x2B6B8A, 0xE4F1F7),
    (&["cmake"], "cmake", 0x2B5E8C, 0xE4EFF8),
    (&["llvm"], "llvm", 0x4A4F8C, 0xEBECF7),
    (&["gnu", "coreutils"], "gnu", 0xB3402E, 0xFBE8E3),
    (&["nix", "nixos"], "nixos", 0x4E7FC4, 0xE8F0FA),
    (&["sqlite"], "sqlite", 0x2B6E9A, 0xE4F0F8),
    (
        &["postgres", "postgresql"],
        "postgresql",
        0x336791,
        0xE4EEF5,
    ),
    (&["mysql"], "mysql", 0x2B6E8C, 0xE4F0F7),
    (&["redis"], "redis", 0xC0392B, 0xFBE8E5),
    (&["mongodb", "mongosh"], "mongodb", 0x2E8B3E, 0xE5F4E8),
    (&["nginx"], "nginx", 0x2E8B3E, 0xE5F4E8),
    (&["caddy"], "caddy", 0x2E8B8B, 0xE3F4F4),
    (&["openssl"], "openssl", 0xB3402E, 0xFBE8E3),
    (&["starship"], "starship", 0x6B4FBB, 0xEEEAFB),
    (&["just"], "just", 0x8A5A2B, 0xF8EDDB),
    (&["make"], "make", 0x3A4A42, 0xE9EEEC),
    (&["task"], "task", 0x2E8B57, 0xE5F4EB),
    (&["bat", "bat-extras"], "bat", 0x2B6E8C, 0xE4F0F7),
    (&["poetry"], "poetry", 0x2F6FA6, 0xE5F0F9),
];

pub fn tool_visual(tool: &str) -> ToolVisual {
    let base = tool
        .rsplit(':')
        .next()
        .unwrap_or(tool)
        .trim()
        .to_lowercase();

    if let Some((_, slug, fg, bg)) = BRANDS
        .iter()
        .find(|(aliases, _, _, _)| aliases.contains(&base.as_str()))
    {
        return ToolVisual {
            brand: Some(slug),
            glyph: fallback_glyph(&base),
            fg: rgb(*fg),
            bg: rgb(*bg),
        };
    }

    const FALLBACKS: [(u32, u32); 8] = [
        (0x2C6E8F, 0xE3F1F7),
        (0x8A5A2B, 0xF8ECD9),
        (0x6A4BC0, 0xEEE9FB),
        (0xB54A3E, 0xFAE8E4),
        (0x2F7A57, 0xE3F3EA),
        (0x916312, 0xFAF0DA),
        (0x3E5F9E, 0xE7EEF9),
        (0x7B4B8C, 0xF1E8F5),
    ];
    let hash = base.bytes().fold(2166136261u32, |acc, b| {
        (acc ^ b as u32).wrapping_mul(16777619)
    });
    let (fg, bg) = FALLBACKS[(hash as usize) % FALLBACKS.len()];
    ToolVisual {
        brand: None,
        glyph: fallback_glyph(&base),
        fg: rgb(fg),
        bg: rgb(bg),
    }
}

fn fallback_glyph(name: &str) -> String {
    let glyph: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if glyph.is_empty() {
        "•".to_string()
    } else {
        glyph
    }
}

pub fn tool_badge(tool: &str, size: f32) -> Div {
    let visual = tool_visual(tool);
    let inner = if let Some(brand) = visual.brand {
        div()
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path(SharedString::from(format!("brands/{brand}.svg")))
                    .size(px(size * 0.56))
                    .text_color(visual.fg),
            )
            .into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .justify_center()
            .font_family(theme::FONT_DISPLAY)
            .font_weight(FontWeight::BOLD)
            .text_size(px(size * 0.34))
            .text_color(visual.fg)
            .child(visual.glyph)
            .into_any_element()
    };

    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.30))
        .bg(visual.bg)
        .child(inner)
}

pub fn dot_separator() -> Div {
    div()
        .size(px(3.))
        .rounded_full()
        .bg(theme::border_strong())
        .flex_none()
}
