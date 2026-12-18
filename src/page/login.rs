use gpui_kit::component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    label::Label,
};
use gpui_kit::*;

use crate::utils::navigate;
use crate::{App, Route};

pub(crate) struct LoginPage {
    input: Entity<InputState>,
    app: Option<WeakEntity<App>>,
}

impl LoginPage {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(|cx| InputState::new(window, cx)),
            app: None,
        }
    }

    pub(crate) fn set_router(&mut self, app: WeakEntity<App>) {
        self.app = Some(app);
    }
}

impl Render for LoginPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .child(Label::new("Login"))
            .child(Input::new(&self.input))
            .child(
                Button::new("login")
                    .primary()
                    .label("Login")
                    .on_click(cx.listener(|this: &mut LoginPage, _, _, cx| {
                        let username = this.input.read(cx).value().to_string();
                        if let Some(app) = this.app.clone() {
                            navigate(&app, Route::Home, Some(username), cx);
                        }
                    })),
            )
    }
}
