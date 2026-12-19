use gpui_kit::*;

use crate::page::{HomePage, LoginPage};
use crate::state::{AuthState, SystemInfoState};

pub(crate) const APP_NAME: &str = "洛禾产测工具";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    Login,
    Home,
}

pub(crate) struct App {
    route: Route,
    username: String,
    login: Entity<LoginPage>,
    home: Entity<HomePage>,
}

impl App {
    pub(crate) fn navigate(
        &mut self,
        route: Route,
        username: Option<String>,
        cx: &mut Context<Self>,
    ) {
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

/// 创建主窗口并组装路由、页面与全局状态。
pub(crate) fn open_main_window(cx: &mut gpui_kit::App) {
    let window_size = size(px(1600.), px(960.));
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
            crate::utils::apply_window_icon(window);

            let system_info = cx.new(|_| SystemInfoState::default());
            let auth_state = cx.new(|_| AuthState::default());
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

            // 启动时采集一次，之后任意页面都可以读取或刷新同一份数据
            system_info.update(cx, |state, cx| state.refresh(cx));

            let weak = app.downgrade();
            app.update(cx, |app, cx| {
                app.login.update(cx, |login, cx| {
                    login.set_router(weak.clone(), system_info.clone(), auth_state.clone(), cx)
                });
                app.home.update(cx, |home, _| {
                    home.set_router(weak.clone(), auth_state.clone())
                });
            });

            app
        },
    )
    .detach_and_log_err(cx);
}
