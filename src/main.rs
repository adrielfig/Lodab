#![windows_subsystem = "windows"]

mod app;
mod audio;
mod autostart;
mod i18n;
mod meter;
mod settings;
mod sound;
mod tray;
mod update;

use eframe::egui::{Context, ViewportBuilder};
use std::{
    env,
    process::Command,
    sync::{Arc, Mutex},
    thread,
};
use tray::Tray;
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
        System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
        UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, PostMessageW, WM_LBUTTONUP},
    },
    core::w,
};

/// Everything the window, the tray and the audio thread share.
#[derive(Default)]
pub struct State {
    pub settings: settings::Settings,
    pub start_with_windows: bool,
    pub paused: bool,
    pub quitting: bool,
    pub open_window: bool,
    /// Closing the window starts Lodab again with the window open, and not in the tray.
    pub reopen_window: bool,
    /// Once the window is open.
    pub window: Option<Context>,
    /// From 0 to 100, or `None` while no microphone is being heard.
    pub level: Option<f32>,
    pub microphones: Vec<settings::Device>,
    pub outputs: Vec<settings::Device>,
    pub microphone_error: Option<String>,
    pub output_error: Option<String>,
    pub sound_error: Option<String>,
    pub update: update::Update,
    // Requests from the window to the audio thread.
    pub play_test: bool,
    pub list_devices: bool,
}

pub type SharedState = Arc<Mutex<State>>;

fn main() {
    let start_in_tray = env::args().any(|a| a == "--tray");
    let reopened = env::args().any(|a| a == "--reopened");
    let paused = env::args().any(|a| a == "--paused");

    // Only one copy runs: a second one asks the first to show its window, and leaves.
    let show_event = unsafe { CreateEventW(std::ptr::null(), 0, 0, w!("Local\\lodab-show")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS && !start_in_tray && !reopened {
        unsafe { SetEvent(show_event) };
        return;
    }

    let settings = settings::Settings::load();
    let texts = settings.lang().texts();
    let state = State {
        settings,
        start_with_windows: autostart::is_on(),
        paused,
        open_window: !start_in_tray,
        ..Default::default()
    };
    if let Err(e) = run(Arc::new(Mutex::new(state)), show_event as usize) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Lodab")
            .set_description(texts.start_error.replace("{}", &e.to_string()))
            .show();
    }
}

fn run(state: SharedState, show_event: usize) -> Result<(), Box<dyn std::error::Error>> {
    let tray = Tray::new(state.clone())?;
    let tray_window = tray.window() as usize;
    thread::spawn(move || {
        while unsafe { WaitForSingleObject(show_event as _, INFINITE) } == 0 {
            // The same as clicking the icon.
            let click = WM_LBUTTONUP as isize;
            unsafe { PostMessageW(tray_window as _, tray::TRAY_MESSAGE, 0, click) };
        }
    });
    let for_audio = state.clone();
    thread::spawn(move || audio::run(for_audio));
    let for_update = state.clone();
    thread::spawn(move || update::run_daily(for_update, tray_window));

    let mut message = MSG::default();
    let stays_in_tray = |s: &State| {
        !s.open_window && !s.quitting && !matches!(s.update, update::Update::Installed(_))
    };
    while stays_in_tray(&state.lock().unwrap()) {
        unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
        unsafe { DispatchMessageW(&message) };
    }
    let open_window = state.lock().unwrap().open_window;
    let result = if open_window { show_window(&state, tray) } else { Ok(()) };
    tray.remove();
    result?;

    // Once a window was open, the graphics driver keeps tens of megabytes until the program ends.
    // So closing the window starts the program again, only in the tray. An update does the same.
    let state = state.lock().unwrap();
    if !state.quitting {
        let paused = state.paused.then_some("--paused");
        let window = if state.reopen_window { "--reopened" } else { "--tray" };
        Command::new(env::current_exe()?).arg(window).args(paused).spawn()?;
    }
    Ok(())
}

/// Returns when the window is closed.
fn show_window(state: &SharedState, tray: &'static Tray) -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/lodab.png")).unwrap();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([420.0, 450.0])
            .with_decorations(false) // app.rs draws its own title bar
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon.clone()),
        centered: true,
        system_font_fallback: false, // app.rs sets one that follows the chosen language
        ..Default::default()
    };
    let state = state.clone();
    eframe::run_native(
        "Lodab",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(&cc.egui_ctx, state, tray, &icon)))),
    )
}
