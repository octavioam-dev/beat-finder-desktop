pub mod components;
pub mod windows;
pub mod config;
pub mod backend;
pub mod layouts;
pub mod styling;
pub mod utils;
pub mod state;

use crate::windows::beatfinder::BeatFinder;
use config::defaults::{SCREEN_SIZE, THEME};
use gpui_kit::component::{Root, ThemeRegistry};
use gpui_kit::*;
use std::path::PathBuf;

// Starter code I did, for if I need to remember something
/*use components::counter::CountDisplay;
struct HelloWorld {
    count: u8,
}

enum Dir {
    Up,
    Down
}

fn count(num: &mut u8, direction: Dir) {
    match (direction, *num) {
        (Dir::Up, u8::MAX) | (Dir::Down, u8::MIN) => {}
        (Dir::Up, _) => *num += 1,
        (Dir::Down, _) => *num -= 1,
    }
}

impl Render for HelloWorld {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x91908d))
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(CountDisplay { count: self.count })
            .child(div()
                .flex()
                .flex_row()
                .gap_2()
                .child(
                    Button::new("less")
                        .secondary()
                        .label("-1")
                        .on_click(cx.listener(|this, _event, _window, cx| {
                            count(&mut this.count, Dir::Down);
                            cx.notify()
                        })),
                )
                .child(
                    Button::new("more")
                        .primary()
                        .label("+1")
                        .on_click(cx.listener(|this, _event, _window, cx| {
                            count(&mut this.count, Dir::Up);
                            cx.notify()
                        })),
                ))

    }
}*/

/// Functions to run
/// rm -rf target/aarch64-apple-darwin/desktop-dev/.fingerprint/beat-finder-new-*
/// dx serve --hot-patch
fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);

            let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/themes");

            ThemeRegistry::watch_dir(themes_dir, cx, |cx| {
                THEME.apply(cx);
            }).expect("Failed to watch theme directory");

            //Theme::change(ThemeMode::Dark, None, cx);
            /*{
                let theme = Theme::global_mut(cx);
                theme.background = rgb(0x1e1e2e).into();
                theme.foreground = rgb(0xcdd6f4).into();
                theme.border = rgb(0x313244).into();
                theme.secondary = rgb(0x262637).into();
            }*/

            let bounds = Bounds::centered(None, SCREEN_SIZE, cx);

            open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(SCREEN_SIZE),
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    let view = cx.new(|cx| BeatFinder::new(window, cx));
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
                .detach_and_log_err(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
                .detach();
            cx.activate(true);
        });
}
