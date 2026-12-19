mod app;
mod components;
mod page;
mod services;
mod state;
mod utils;

use gpui_kit::*;

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            app::open_main_window(cx);
        });
}
