use gpui_kit::component::{button::Button, label::Label};
use gpui_kit::*;

use crate::utils::navigate;
use crate::{App, Route, SystemInfoState};

pub(crate) struct HomePage {
    username: String,
    count: usize,
    app: Option<WeakEntity<App>>,
    system_info: Option<Entity<SystemInfoState>>,
    _system_info_subscription: Option<Subscription>,
}

impl HomePage {
    pub(crate) fn new() -> Self {
        Self {
            username: String::new(),
            count: 0,
            app: None,
            system_info: None,
            _system_info_subscription: None,
        }
    }

    pub(crate) fn set_router(
        &mut self,
        app: WeakEntity<App>,
        system_info: Entity<SystemInfoState>,
        cx: &mut Context<Self>,
    ) {
        self.app = Some(app);
        self.system_info = Some(system_info.clone());
        // 共享状态刷新后自动重绘本页，不需要每个页面自己轮询
        self._system_info_subscription = Some(cx.observe(&system_info, |_, _, cx| cx.notify()));
    }

    pub(crate) fn set_username(&mut self, username: String) {
        self.username = username;
    }
}

impl Render for HomePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.clone().expect("router handle not set");
        let system_info = self.system_info.clone().expect("system info not set");

        let info_view = {
            let state = system_info.read(cx);
            if let Some(error) = &state.error {
                div().child(Label::new(format!("系统信息读取失败：{error}")))
            } else if let Some(info) = &state.info {
                let cores = info
                    .physical_cores
                    .map(|count| count.to_string())
                    .unwrap_or_else(|| "未知".to_string());
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(Label::new(format!("系统：{}", info.os)))
                    .child(Label::new(format!("内核：{}", info.kernel)))
                    .child(Label::new(format!("主机名：{}", info.host_name)))
                    .child(Label::new(format!("CPU：{}", info.cpu)))
                    .child(Label::new(format!(
                        "核心：{cores} 物理 / {} 逻辑",
                        info.logical_cpus
                    )))
                    .child(Label::new(format!(
                        "内存：{} / {} MB",
                        info.used_memory_mb, info.total_memory_mb
                    )))
                    .child(Label::new(format!(
                        "运行时间：{} 分钟",
                        info.uptime_secs / 60
                    )))
            } else {
                div().child(Label::new(if state.loading {
                    "正在读取系统信息..."
                } else {
                    "暂无系统信息"
                }))
            }
        };

        let refresh_button = {
            let entity = system_info.clone();
            Button::new("refresh-system-info")
                .label("刷新系统信息")
                .on_click(move |_, _, cx| {
                    entity.update(cx, |state, cx| state.refresh(cx));
                })
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .child(Label::new(format!("Welcome, {}", self.username)))
            .child(Label::new(format!("Count: {}", self.count)))
            .child(info_view)
            .child(refresh_button)
            .child(
                Button::new("increment")
                    .label("Increment")
                    .on_click(cx.listener(|this: &mut HomePage, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("logout")
                    .label("Back to Login")
                    .on_click(move |_, _, cx| {
                        navigate(&app, Route::Login, None, cx);
                    }),
            )
    }
}
