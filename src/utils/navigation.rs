use gpui_kit::*;

/// 页面切换的统一入口：通过弱引用找到路由实体，可选地带用户名跳转。
pub(crate) fn navigate<C: AppContext>(
    router: &WeakEntity<crate::App>,
    route: crate::Route,
    username: Option<String>,
    cx: &mut C,
) {
    let _ = router.update(cx, |app, cx| app.navigate(route, username, cx));
}
