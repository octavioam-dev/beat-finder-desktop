use std::time::Duration;
use crate::config::global_configs::{AppTheme, WindowSize};
use gpui::{Pixels, Size};

pub(crate) const THEME:AppTheme = AppTheme::EverforestDark;
pub const SCREEN_SIZE:Size<Pixels> = WindowSize::Small_161;

pub(crate) const SEARCH_DEBOUNCE: Duration = Duration::from_millis(300);