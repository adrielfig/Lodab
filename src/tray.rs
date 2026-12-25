use crate::{SharedState, autostart, settings::ALERT_DELAYS};
use eframe::egui::{ViewportCommand, ViewportId};
use tray_icon::{
    BadIcon, Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, SetWindowSubclass},
        WindowsAndMessaging::{WM_LBUTTONUP, WM_RBUTTONUP},
    },
};

/// How tray-icon receives clicks. This number is internal to it, so Cargo.toml pins its version.
pub const TRAY_MESSAGE: u32 = 6002;

pub struct Tray {
    icon: TrayIcon,
    state: SharedState,
}

impl Tray {
    /// Lives as long as the program, because Windows keeps a pointer to it.
    pub fn new(state: SharedState) -> Result<&'static Tray, Box<dyn std::error::Error>> {
        let paused = state.lock().unwrap().paused;
        let icon = TrayIconBuilder::new().with_icon(icon(paused)?).with_tooltip("Lodab").build()?;
        let tray: &'static Tray = Box::leak(Box::new(Tray { icon, state }));
        unsafe { SetWindowSubclass(tray.window(), Some(on_message), 1, tray as *const _ as usize) };
        Ok(tray)
    }

    pub fn window(&self) -> HWND {
        self.icon.window_handle()
    }

    pub fn show_paused(&self, paused: bool) {
        let _ = self.icon.set_icon(icon(paused).ok());
    }

    pub fn remove(&self) {
        let _ = self.icon.set_visible(false);
    }

    fn open_window(&self) {
        let mut state = self.state.lock().unwrap();
        state.open_window = true;
        if let Some(ctx) = &state.window {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
        }
    }

    fn show_menu(&self) {
        let (texts, paused, start_with_windows, alert_delay) = {
            let s = self.state.lock().unwrap();
            (s.settings.lang().texts(), s.paused, s.start_with_windows, s.settings.alert_delay)
        };
        let delays = Submenu::new(texts.alert_delay, true);
        for delay in ALERT_DELAYS {
            let (id, checked) = (delay.to_string(), delay == alert_delay);
            let _ =
                delays.append(&CheckMenuItem::with_id(id, texts.delay(delay), true, checked, None));
        }
        let menu = Menu::with_items(&[
            &MenuItem::with_id("open", texts.open, true, None),
            &CheckMenuItem::with_id("pause", texts.pause, true, paused, None),
            &PredefinedMenuItem::separator(),
            &delays,
            &CheckMenuItem::with_id(
                "autostart",
                texts.start_with_windows,
                true,
                start_with_windows,
                None,
            ),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id("exit", texts.exit, true, None),
        ]);
        if let Ok(menu) = menu {
            unsafe { menu.show_context_menu_for_hwnd(self.window() as isize, None) };
        }
        let Ok(choice) = MenuEvent::receiver().try_recv() else { return };
        match choice.id.0.as_str() {
            "open" => self.open_window(),
            "pause" => {
                let mut state = self.state.lock().unwrap();
                state.paused = !state.paused;
                self.show_paused(state.paused);
            }
            "exit" => {
                let mut state = self.state.lock().unwrap();
                state.quitting = true;
                if let Some(ctx) = &state.window {
                    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
                }
            }
            "autostart" => {
                self.state.lock().unwrap().start_with_windows = autostart::set(!start_with_windows);
            }
            delay => {
                let mut state = self.state.lock().unwrap();
                state.settings.alert_delay = delay.parse().unwrap_or(alert_delay);
                let _ = state.settings.save(); // the window may not be open to do it
            }
        }
        if let Some(window) = &self.state.lock().unwrap().window {
            window.request_repaint();
        }
    }
}

/// The icons are put into the program by build.rs.
fn icon(paused: bool) -> Result<Icon, BadIcon> {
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
    let tray = data as *const Tray;
    match (message, lparam as u32) {
        (TRAY_MESSAGE, WM_LBUTTONUP) => unsafe { &*tray }.open_window(),
        (TRAY_MESSAGE, WM_RBUTTONUP) => unsafe { &*tray }.show_menu(),
        _ => return unsafe { DefSubclassProc(window, message, wparam, lparam) },
    }
    0
}
