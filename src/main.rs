#![windows_subsystem = "windows"]

mod app;
mod audio;
mod i18n;
mod meter;
mod settings;
mod sound;
mod tray;

use eframe::egui::ViewportBuilder;
use std::{
    sync::{Arc, Mutex},
    thread,
};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
        System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
    },
    core::w,
};

/// Everything the window, the tray and the audio thread share.
#[derive(Default)]
pub struct State {
    pub settings: settings::Settings,
    pub paused: bool,
    pub window_open: bool,
    pub quitting: bool,
    /// From 0 to 100, or `None` while no microphone is being heard.
    pub level: Option<f32>,
    pub microphones: Vec<settings::Device>,
    pub outputs: Vec<settings::Device>,
    pub microphone_error: Option<String>,
    pub output_error: Option<String>,
    pub sound_error: Option<String>,
    // Requests from the window to the audio thread.
    pub play_test: bool,
    pub list_devices: bool,
}

pub type SharedState = Arc<Mutex<State>>;

fn main() {
    // Only one copy runs: a second one asks the first to show its window, and leaves.
    let show_event = unsafe { CreateEventW(std::ptr::null(), 0, 0, w!("Local\\lydab-show")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe { SetEvent(show_event) };
        return;
    }
    let show_event = show_event as usize;

    let settings = settings::Settings::load();
    let texts = settings.lang().texts();
    let state = Arc::new(Mutex::new(State { settings, window_open: true, ..Default::default() }));

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/lydab.png")).unwrap();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([400.0, 640.0])
            .with_decorations(false) // app.rs draws its own title bar
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon.clone()),
        centered: true,
        system_font_fallback: false, // app.rs sets one that follows the chosen language
        ..Default::default()
    };
    let result = eframe::run_native(
        "Lydab",
        options,
        Box::new(move |cc| {
            let app = app::App::new(&cc.egui_ctx, state.clone(), &icon)?;
            let (ctx, for_audio) = (cc.egui_ctx.clone(), state.clone());
            thread::spawn(move || {
                while unsafe { WaitForSingleObject(show_event as _, INFINITE) } == 0 {
                    app::show_window(&ctx, &state);
                }
            });
            thread::spawn(move || audio::run(for_audio));
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = result {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Lydab")
            .set_description(texts.start_error.replace("{}", &e.to_string()))
            .show();
    }
}
