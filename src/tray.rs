use crate::{SharedState, app::show_window};
use eframe::egui::{Context, ViewportCommand, ViewportId};
use std::sync::Arc;
use tray_icon::{
    BadIcon, Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, SetWindowSubclass},
        WindowsAndMessaging::{WM_LBUTTONUP, WM_RBUTTONUP},
    },
};

/// How tray-icon receives clicks. This number is internal to it, so Cargo.toml pins its version.
const TRAY_MESSAGE: u32 = 6002;

pub fn create(
    ctx: &Context,
    state: SharedState,
) -> Result<TrayIcon, Box<dyn std::error::Error + Send + Sync>> {
    let tray = TrayIconBuilder::new().with_icon(icon(false)?).with_tooltip("Lydab").build()?;

    let menu_data = (ctx.clone(), state.clone());
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let (ctx, state) = &menu_data;
        match event.id.0.as_str() {
            "open" => show_window(ctx, state),
            "pause" => {
                let mut state = state.lock().unwrap();
                state.paused = !state.paused;
                ctx.request_repaint();
            }
            "exit" => {
                state.lock().unwrap().quitting = true;
                ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
            }
            _ => {}
        }
    })));

    // Lives as long as the program, like the window it is attached to.
    let click_data: &'static (Context, SharedState) = Box::leak(Box::new((ctx.clone(), state)));
    unsafe {
        SetWindowSubclass(
            tray.window_handle(),
            Some(on_message),
            1,
            click_data as *const _ as usize,
        )
    };
    Ok(tray)
}

/// The icons are put into the program by build.rs.
pub fn icon(paused: bool) -> Result<Icon, BadIcon> {
    Icon::from_resource(if paused { 2 } else { 1 }, None)
}

/// tray-icon ignores clicks when Windows does not know where the icon is, which happens when
/// the taskbar is hidden or replaced by another program. So they are handled here instead.
unsafe extern "system" fn on_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    let (ctx, state) = unsafe { &*(data as *const (Context, SharedState)) };
    match (message, lparam as u32) {
        (TRAY_MESSAGE, WM_LBUTTONUP) => show_window(ctx, state),
        (TRAY_MESSAGE, WM_RBUTTONUP) => {
            let (texts, paused) = {
                let state = state.lock().unwrap();
                (state.settings.lang().texts(), state.paused)
            };
            let menu = Menu::with_items(&[
                &MenuItem::with_id("open", texts.open, true, None),
                &CheckMenuItem::with_id("pause", texts.pause, true, paused, None),
                &PredefinedMenuItem::separator(),
                &MenuItem::with_id("exit", texts.exit, true, None),
            ]);
            if let Ok(menu) = menu {
                unsafe { menu.show_context_menu_for_hwnd(window as isize, None) };
            }
        }
        _ => return unsafe { DefSubclassProc(window, message, wparam, lparam) },
    }
    0
}
