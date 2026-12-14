use gpui::{px, size, Pixels, Size, App};
use gpui_kit::component::{Theme, ThemeRegistry};
// =============================== WINDOW SIZE ===============================

pub enum WindowSize {}
#[allow(non_upper_case_globals)]
impl WindowSize {
    // ============ RATIO 1.6:1 ============
    // 1024x640
    pub const Small_161: Size<Pixels> = size(px(1024.0), px(640.0));
    // 1120x700
    pub const Big_161: Size<Pixels> = size(px(1120.0), px(700.0));
}


// =============================== THEMING ===============================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum AppTheme {
    TokyoNight,
    TokyoMoon,
    TokyoStorm,
    EverforestDark,
    EverforestLight,
    Alduin
}

impl AppTheme {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EverforestDark => "Everforest Dark",
            Self::EverforestLight => "Everforest Light",
            Self::Alduin => "Alduin",
            Self::TokyoMoon => "Tokyo Moon",
            Self::TokyoStorm => "Tokyo Storm",
            Self::TokyoNight => "Tokyo Night",
        }
    }
}

impl AsRef<str> for AppTheme {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl AppTheme {
    pub fn apply(self, cx: &mut App) {
        if let Some(config) = ThemeRegistry::global(cx)
            .themes()
            .get(self.as_str())
            .cloned()
        {
            Theme::update(cx, |theme| theme.apply_config(&config));
        }
    }
}