mod page;
mod utils;

use gpui_kit::*;
use page::{HomePage, LoginPage};

const APP_NAME: &str = "洛禾产测工具";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Login,
    Home,
}

struct App {
    route: Route,
    username: String,
    login: Entity<LoginPage>,
    home: Entity<HomePage>,
}

impl App {
    fn navigate(&mut self, route: Route, username: Option<String>, cx: &mut Context<Self>) {
        if route == Route::Home {
            let username = username.unwrap_or_else(|| self.username.clone());
            self.username = username.clone();
            self.home.update(cx, |home, cx| {
                home.set_username(username);
                cx.notify();
            });
        }
        self.route = route;
        cx.notify();
    }
}

impl Render for App {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let content = match self.route {
            Route::Login => self.login.clone().into_any_element(),
            Route::Home => self.home.clone().into_any_element(),
        };

        div().size_full().child(content)
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);

            let window_size = size(px(1280.), px(720.));
            open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some(format!("{} {}", APP_NAME, env!("CARGO_PKG_VERSION")).into()),
                        ..Default::default()
                    }),
                    window_bounds: Some(WindowBounds::Windowed(bounds(
                        point(px(100.), px(100.)),
                        window_size,
                    ))),
                    window_min_size: Some(window_size),
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    utils::apply_window_icon(window);

                    let app = cx.new(|cx| {
                        let login = cx.new(|cx| LoginPage::new(window, cx));
                        let home = cx.new(|_| HomePage::new());
                        App {
                            route: Route::Login,
                            username: String::new(),
                            login,
                            home,
                        }
                    });

                    let weak = app.downgrade();
                    app.update(cx, |app, cx| {
                        app.login.update(cx, |login, _| login.set_router(weak.clone()));
                        app.home.update(cx, |home, _| home.set_router(weak.clone()));
                    });

                    app
                },
            )
            .detach_and_log_err(cx);
        });
}
