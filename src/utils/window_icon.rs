use gpui_kit::Window;

#[cfg(target_os = "windows")]
pub(crate) fn apply_window_icon(window: &mut Window) {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        HICON, ICON_BIG, ICON_SMALL, IMAGE_FLAGS, IMAGE_ICON, LR_DEFAULTSIZE, LR_LOADFROMFILE,
        LR_SHARED, LoadImageW, SendMessageW, WM_SETICON,
    };
    use windows::core::PCWSTR;

    let handle = match window.window_handle() {
        Ok(handle) => handle,
        Err(_) => return,
    };
    let hwnd = match handle.as_raw() {
        RawWindowHandle::Win32(handle) => HWND(handle.hwnd.get() as *mut std::ffi::c_void),
        _ => return,
    };

    let path = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("favicon.ico")))
        .filter(|path| path.exists())
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("favicon.ico"));
    let wide_path: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let flags = IMAGE_FLAGS(LR_LOADFROMFILE.0 | LR_DEFAULTSIZE.0 | LR_SHARED.0);
        let image = match LoadImageW(None, PCWSTR(wide_path.as_ptr()), IMAGE_ICON, 0, 0, flags) {
            Ok(image) => image,
            Err(_) => return,
        };
        let icon = HICON(image.0);

        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as usize)),
            Some(LPARAM(icon.0 as isize)),
        );
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_BIG as usize)),
            Some(LPARAM(icon.0 as isize)),
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn apply_window_icon(_: &mut Window) {}
