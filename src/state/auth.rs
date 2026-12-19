use gpui_kit::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Admin {
    pub(crate) username: String,
    pub(crate) display_name: String,
    pub(crate) is_super: bool,
    pub(crate) roles: Vec<String>,
    pub(crate) login_at: String,
}

/// 登录态全局状态：只保存 token 和 admin 信息。
#[derive(Default)]
pub(crate) struct AuthState {
    pub(crate) token: String,
    pub(crate) admin: Option<Admin>,
}

impl AuthState {
    pub(crate) fn set_login(&mut self, token: String, admin: Admin, cx: &mut Context<Self>) {
        self.token = token;
        self.admin = Some(admin);
        cx.notify();
    }

    pub(crate) fn clear(&mut self, cx: &mut Context<Self>) {
        self.token.clear();
        self.admin = None;
        cx.notify();
    }
}
