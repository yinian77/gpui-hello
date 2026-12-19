use gpui_kit::component::{
    Sizable,
    button::{Button, ButtonCustomVariant, ButtonVariants},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{App, Route};
use crate::state::AuthState;
use crate::utils::navigate;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchTab {
    Production,
    Packaging,
}

impl BatchTab {
    const ALL: [BatchTab; 2] = [BatchTab::Production, BatchTab::Packaging];

    fn label(self) -> &'static str {
        match self {
            BatchTab::Production => "生产批次",
            BatchTab::Packaging => "包装批次",
        }
    }
}

/// 列表区域占位表头：(列名, 列宽)
const TABLE_COLUMNS: [(&str, f32); 9] = [
    ("批次编号", 120.),
    ("批次名称", 230.),
    ("渠道商", 209.),
    ("TP值", 68.),
    ("型号", 86.),
    ("数量", 101.),
    ("状态", 77.),
    ("创建时间", 193.),
    ("操作", 108.),
];

pub(crate) struct HomePage {
    username: String,
    active_tab: BatchTab,
    app: Option<WeakEntity<App>>,
    auth_state: Option<Entity<AuthState>>,
}

impl HomePage {
    pub(crate) fn new() -> Self {
        Self {
            username: String::new(),
            active_tab: BatchTab::Production,
            app: None,
            auth_state: None,
        }
    }

    pub(crate) fn set_router(&mut self, app: WeakEntity<App>, auth_state: Entity<AuthState>) {
        self.app = Some(app);
        self.auth_state = Some(auth_state);
    }

    pub(crate) fn set_username(&mut self, username: String) {
        self.username = username;
    }
}

fn top_bar_button(id: &'static str, label: &'static str, cx: &gpui_kit::App) -> Button {
    Button::new(id).label(label).custom(
        ButtonCustomVariant::new(cx)
            .color(hsla(0., 0., 1., 0.75))
            .foreground(white())
            .hover(hsla(0., 0., 1., 0.24))
            .active(hsla(0., 0., 1., 0.32)),
    )
}

impl Render for HomePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let primary: Hsla = rgb(0x1890FF).into();
        let page_bg: Hsla = rgb(0xF0F2F5).into();
        let border: Hsla = rgb(0xE4E7ED).into();
        let table_border: Hsla = rgb(0xEBEEF5).into();
        let table_header_bg: Hsla = rgb(0xFAFAFA).into();
        let title_text: Hsla = rgb(0x303133).into();
        let regular_text: Hsla = rgb(0x606266).into();
        let muted_text: Hsla = rgb(0x909399).into();
        let active_tab = self.active_tab;

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(page_bg)
            .child(
                // 顶部蓝色导航栏
                div()
                    .w_full()
                    .h(px(56.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .bg(primary)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(white())
                                    .child("洛禾产测工具"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(hsla(0., 0., 1., 0.85))
                                    .child(format!("操作员: {}", self.username)),
                            )
                            .child(top_bar_button("guide", "使用说明", cx)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(top_bar_button("device-aging", "设备老化", cx))
                            .child(top_bar_button("product-config", "产品配置", cx))
                            .child(top_bar_button("burn-tool", "烧录工具", cx))
                            .child(top_bar_button("test-history", "产测历史记录", cx))
                            .child(top_bar_button("logout", "退出登录", cx).on_click({
                                let app = self.app.clone().expect("router handle not set");
                                let auth_state = self.auth_state.clone().expect("auth state not set");
                                move |_, _, cx| {
                                    auth_state.update(cx, |state, cx| state.clear(cx));
                                    navigate(&app, Route::Login, None, cx);
                                }
                            })),
                    ),
            )
            .child(
                // 主体内容区
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px(px(24.))
                    .py(px(20.))
                    .child(
                        // 白色卡片
                        div()
                            .w_full()
                            .max_w(px(1240.))
                            .flex_1()
                            .min_h(px(0.))
                            .flex()
                            .flex_col()
                            .p_5()
                            .bg(white())
                            .rounded(px(8.))
                            .border_1()
                            .border_color(border)
                            .shadow_sm()
                            .child(
                                // 卡片标题 + 刷新按钮
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(title_text)
                                            .child("选择批次"),
                                    )
                                    .child(
                                        Button::new("refresh")
                                            .label("刷新")
                                            .small()
                                            .border_1()
                                            .custom(
                                                ButtonCustomVariant::new(cx)
                                                    .color(rgb(0xDCDFE6).into())
                                                    .foreground(regular_text)
                                                    .hover_foreground(rgb(0x409EFF).into())
                                                    .hover(rgb(0xECF5FF).into())
                                                    .active(rgb(0xD9ECFF).into()),
                                            ),
                                    ),
                            )
                            .child(
                                // 页签
                                div()
                                    .w_full()
                                    .mt(px(12.))
                                    .flex()
                                    .items_end()
                                    .gap(px(24.))
                                    .border_b_1()
                                    .border_color(border)
                                    .children(BatchTab::ALL.into_iter().enumerate().map(
                                        |(index, tab)| {
                                            let active = tab == active_tab;
                                            div()
                                                .relative()
                                                .h(px(36.))
                                                .px(px(4.))
                                                .flex()
                                                .items_center()
                                                .cursor_pointer()
                                                .text_sm()
                                                .font_weight(if active {
                                                    FontWeight::MEDIUM
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(if active {
                                                    primary
                                                } else {
                                                    regular_text
                                                })
                                                .child(tab.label())
                                                .when(active, |this| {
                                                    this.child(
                                                        div()
                                                            .absolute()
                                                            .left(px(0.))
                                                            .right(px(0.))
                                                            .bottom(px(-1.))
                                                            .h(px(2.))
                                                            .rounded(px(1.))
                                                            .bg(primary),
                                                    )
                                                })
                                                .id(("batch-tab", index))
                                                .hover(|style| style.text_color(primary))
                                                .on_click(cx.listener(
                                                    move |this: &mut HomePage, _, _, cx| {
                                                        if this.active_tab != tab {
                                                            this.active_tab = tab;
                                                            cx.notify();
                                                        }
                                                    },
                                                ))
                                        },
                                    )),
                            )
                            .child(
                                // 列表区域：表头 + 占位内容
                                div()
                                    .w_full()
                                    .flex_1()
                                    .min_h(px(0.))
                                    .mt(px(16.))
                                    .flex()
                                    .flex_col()
                                    .border_1()
                                    .border_color(table_border)
                                    .rounded(px(4.))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .w_full()
                                            .h(px(38.))
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .bg(table_header_bg)
                                            .border_b_1()
                                            .border_color(table_border)
                                            .children(TABLE_COLUMNS.into_iter().map(
                                                |(name, width)| {
                                                    div()
                                                        .w(px(width))
                                                        .flex_shrink_0()
                                                        .px(px(12.))
                                                        .text_xs()
                                                        .text_color(muted_text)
                                                        .child(name)
                                                },
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(6.))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(muted_text)
                                                    .child("列表占位"),
                                            )
                                            .child(
                                                div().text_xs().text_color(rgb(0xC0C4CC)).child(
                                                    format!(
                                                        "当前页签：{}，批次列表待接入",
                                                        active_tab.label()
                                                    ),
                                                ),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
