use gpui_kit::component::{button::Button, label::Label};
use gpui_kit::*;

use crate::app::{App, Route};
use crate::utils::navigate;

pub(crate) struct HomePage {
    username: String,
    count: usize,
    app: Option<WeakEntity<App>>,
}

impl HomePage {
    pub(crate) fn new() -> Self {
        Self {
            username: String::new(),
            count: 0,
            app: None,
        }
    }

    pub(crate) fn set_router(&mut self, app: WeakEntity<App>) {
        self.app = Some(app);
    }

    pub(crate) fn set_username(&mut self, username: String) {
        self.username = username;
    }
}

impl Render for HomePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.clone().expect("router handle not set");

        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .child(Label::new(format!("Welcome, {}", self.username)))
            .child(Label::new(format!("Count: {}", self.count)))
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
