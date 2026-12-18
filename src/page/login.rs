use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::utils::http;
use crate::utils::navigate;
use crate::{App, Route};

#[derive(serde::Serialize)]
struct LoginRequest {
    username: String,
    password: String,
}

pub(crate) struct LoginPage {
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    loading: bool,
    error: Option<String>,
    app: Option<WeakEntity<App>>,
}

impl LoginPage {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            username_input: cx.new(|cx| InputState::new(window, cx).placeholder("请输入用户名")),
            password_input: cx
                .new(|cx| InputState::new(window, cx).placeholder("请输入密码").masked(true)),
            loading: false,
            error: None,
            app: None,
        }
    }

    pub(crate) fn set_router(&mut self, app: WeakEntity<App>) {
        self.app = Some(app);
    }
}

impl Render for LoginPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let loading = self.loading;
        let error = self.error.clone();
        let password_masked = self.password_input.read(cx).presentation().is_masked();

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.muted)
            .child(
                div()
                    .w(px(420.))
                    .p_8()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .bg(theme.background)
                    .border_1()
                    .border_color(theme.border)
                    .rounded(theme.radius_lg)
                    .shadow_lg()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.foreground)
                                    .child("欢迎登录"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.muted_foreground)
                                    .child("洛禾产测工具"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.foreground)
                                            .child("用户名"),
                                    )
                                    .child(
                                        Input::new(&self.username_input)
                                            .w_full()
                                            .prefix(
                                                Icon::new(IconName::User)
                                                    .text_color(theme.muted_foreground),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.foreground)
                                            .child("密码"),
                                    )
                                    .child(
                                        Input::new(&self.password_input)
                                            .w_full()
                                            .suffix(
                                                Button::new("toggle-password")
                                                    .icon(if password_masked {
                                                        IconName::EyeOff
                                                    } else {
                                                        IconName::Eye
                                                    })
                                                    .accessibility_label(if password_masked {
                                                        "显示密码"
                                                    } else {
                                                        "隐藏密码"
                                                    })
                                                    .xsmall()
                                                    .text()
                                                    .tab_stop(false)
                                                    .on_click(cx.listener(
                                                        |this: &mut LoginPage, _, window, cx| {
                                                            this.password_input.update(
                                                                cx,
                                                                |state, cx| {
                                                                    state.toggle_masked(window, cx)
                                                                },
                                                            );
                                                            cx.notify();
                                                        },
                                                    )),
                                            ),
                                    ),
                            ),
                    )
                    .when_some(error, |this, error| {
                        this.child(
                            div()
                                .w_full()
                                .p_3()
                                .rounded(theme.radius)
                                .bg(theme.danger.opacity(0.12))
                                .text_color(theme.danger)
                                .text_sm()
                                .child(error),
                        )
                    })
                    .child(
                        Button::new("login")
                            .primary()
                            .w_full()
                            .label(if loading { "登录中..." } else { "登录" })
                            .loading(loading)
                            .disabled(loading)
                            .on_click(cx.listener(|this: &mut LoginPage, _, _, cx| {
                                if this.loading {
                                    return;
                                }

                                let username = this.username_input.read(cx).value().to_string();
                                let password = this.password_input.read(cx).value().to_string();

                                if username.trim().is_empty() || password.is_empty() {
                                    this.error = Some("请输入用户名和密码".into());
                                    cx.notify();
                                    return;
                                }

                                this.loading = true;
                                this.error = None;
                                cx.notify();

                                let app = this.app.clone();
                                cx.spawn(async move |this, cx| {
                                    let body = LoginRequest {
                                        username: username.clone(),
                                        password,
                                    };

                                    match http::post_json("/auth/login", &body).await {
                                        Ok(text) => {
                                            println!("登录接口返回: {text}");
                                            let _ = this.update(cx, |this, cx| {
                                                this.loading = false;
                                                this.error = None;
                                                cx.notify();
                                            });
                                            if let Some(app) = app {
                                                navigate(&app, Route::Home, Some(username), cx);
                                            }
                                        }
                                        Err(err) => {
                                            eprintln!("登录请求失败: {err}");
                                            let _ = this.update(cx, |this, cx| {
                                                this.loading = false;
                                                this.error = Some(
                                                    "登录失败，请检查用户名、密码或网络连接".into(),
                                                );
                                                cx.notify();
                                            });
                                        }
                                    }
                                })
                                .detach();
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("© 洛禾产测工具"),
                    ),
            )
    }
}
