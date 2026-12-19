use gpui_kit::*;

use crate::services::system_info::{self, SystemInfo};

/// 全局唯一的系统信息状态：所有页面读同一份数据，刷新一次全部同步。
#[derive(Default)]
pub(crate) struct SystemInfoState {
    pub(crate) info: Option<SystemInfo>,
    pub(crate) error: Option<String>,
    pub(crate) loading: bool,
}

impl SystemInfoState {
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = system_info::collect();
            let _ = this.update(cx, |state, cx| {
                state.loading = false;
                match result {
                    Ok(info) => state.info = Some(info),
                    Err(err) => state.error = Some(err),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
