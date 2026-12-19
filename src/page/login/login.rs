use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    input::{Input, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{App, Route};
use crate::services::credentials::{self, Credentials};
use crate::services::http;
use crate::state::{Admin, AuthState, SystemInfoState};
use crate::utils::navigate;

#[derive(serde::Serialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(serde::Deserialize)]
struct LoginResponse {
    code: i32,
    data: Option<LoginData>,
    message: Option<String>,
    msg: Option<String>,
    success: Option<bool>,
}

#[derive(serde::Deserialize)]
struct LoginData {
    token: String,
    admin: Admin,
}

fn parse_login_response(text: &str) -> Result<(String, Admin), String> {
    let response: LoginResponse =
        serde_json::from_str(text).map_err(|err| format!("解析登录返回失败: {err}"))?;

    let ok = response.code == 0 && response.success.unwrap_or(true);
    if !ok {
        return Err(response
            .message
            .or(response.msg)
            .unwrap_or_else(|| "登录失败".to_string()));
    }

    let data = response
        .data
        .ok_or_else(|| "登录返回缺少 data".to_string())?;
    Ok((data.token, data.admin))
}

pub(crate) struct LoginPage {
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    loading: bool,
    error: Option<String>,
    remember: bool,
    app: Option<WeakEntity<App>>,
    system_info: Option<Entity<SystemInfoState>>,
    auth_state: Option<Entity<AuthState>>,
    _system_info_subscription: Option<Subscription>,
}

impl LoginPage {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let saved = credentials::load();
        let remember = saved.is_some();
        let saved_username = saved.as_ref().map(|c| c.username.clone()).unwrap_or_default();
        let saved_password = saved.as_ref().map(|c| c.password.clone()).unwrap_or_default();

        Self {
            username_input: cx.new(|cx| {
                let mut state = InputState::new(window, cx).placeholder("请输入用户名");
                state.set_value(saved_username, window, cx);
                state
            }),
            password_input: cx.new(|cx| {
                let mut state = InputState::new(window, cx)
                    .placeholder("请输入密码")
                    .masked(true);
                state.set_value(saved_password, window, cx);
                state
            }),
            loading: false,
            error: None,
            remember,
            app: None,
            system_info: None,
            auth_state: None,
            _system_info_subscription: None,
        }
    }

    pub(crate) fn set_router(
        &mut self,
        app: WeakEntity<App>,
        system_info: Entity<SystemInfoState>,
        auth_state: Entity<AuthState>,
        cx: &mut Context<Self>,
    ) {
        self.app = Some(app);
        self.system_info = Some(system_info.clone());
        self.auth_state = Some(auth_state);
        self._system_info_subscription = Some(cx.observe(&system_info, |_, _, cx| cx.notify()));
    }
}

impl Render for LoginPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let loading = self.loading;
        let error = self.error.clone();
        let remember = self.remember;
        let password_masked = self.password_input.read(cx).presentation().is_masked();
        let primary: Hsla = rgb(0x1890FF).into();
        let primary_hover: Hsla = rgb(0x40A9FF).into();
        let primary_active: Hsla = rgb(0x096DD9).into();
        let computer_name = self
            .system_info
            .as_ref()
            .and_then(|entity| {
                let state = entity.read(cx);
                state
                    .info
                    .as_ref()
                    .map(|info| info.host_name.clone())
                    .filter(|name| !name.is_empty())
            })
            .unwrap_or_else(|| "读取中...".to_string());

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
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(format!("电脑名称：{computer_name}")),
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
                            )
                            .child(
                                div()
                                    .id("remember-credentials")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this: &mut LoginPage, _, _, cx| {
                                        this.remember = !this.remember;
                                        if !this.remember {
                                            credentials::clear();
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .size_4()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(4.))
                                            .border_1()
                                            .border_color(if remember {
                                                primary
                                            } else {
                                                theme.muted_foreground
                                            })
                                            .bg(if remember {
                                                primary
                                            } else {
                                                theme.background
                                            })
                                            .when(remember, |this| {
                                                this.child(
                                                    Icon::new(IconName::Check)
                                                        .with_size(px(12.))
                                                        .text_color(white()),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(theme.foreground)
                                            .child("记住账号密码"),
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
                            .custom(
                                ButtonCustomVariant::new(cx)
                                    .color(primary)
                                    .foreground(white())
                                    .hover(primary_hover)
                                    .active(primary_active),
                            )
                            .bg(primary)
                            .text_color(white())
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
                                let remember = this.remember;
                                let auth_state = this.auth_state.clone();
                                cx.spawn(async move |this, cx| {
                                    let body = LoginRequest {
                                        username: username.clone(),
                                        password: password.clone(),
                                    };

                                    match http::post_json("/auth/login", &body).await {
                                        Ok(text) => {
                                            println!("登录接口返回: {text}");
                                            match parse_login_response(&text) {
                                                Ok((token, admin)) => {
                                                    if let Some(auth_state) = auth_state {
                                                        auth_state.update(cx, |state, cx| {
                                                            state.set_login(token, admin, cx)
                                                        });
                                                    }
                                                    if remember {
                                                        let credentials = Credentials {
                                                            username: username.clone(),
                                                            password: password.clone(),
                                                        };
                                                        if let Err(err) =
                                                            credentials::save(&credentials)
                                                        {
                                                            eprintln!("保存登录信息失败: {err}");
                                                        }
                                                    } else {
                                                        credentials::clear();
                                                    }
                                                    let _ = this.update(cx, |this, cx| {
                                                        this.loading = false;
                                                        this.error = None;
                                                        cx.notify();
                                                    });
                                                    if let Some(app) = app {
                                                        navigate(
                                                            &app,
                                                            Route::Home,
                                                            Some(username),
                                                            cx,
                                                        );
                                                    }
                                                }
                                                Err(err) => {
                                                    eprintln!("登录失败: {err}");
                                                    let _ = this.update(cx, |this, cx| {
                                                        this.loading = false;
                                                        this.error = Some(err);
                                                        cx.notify();
                                                    });
                                                }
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
                            .w_full()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child("© 洛禾产测工具"),
                            ),
                    ),
            )
    }
}
