use crate::{
    SharedState, State,
    i18n::Lang,
    settings::{LIMIT_RANGE, Settings},
    sound, tray,
};
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, ColorImage, ComboBox, Context, FontId, Frame,
    IconData, Image, Layout, Panel, RichText, Sense, Slider, StrokeKind, TextureFilter,
    TextureHandle, TextureOptions, Ui, ViewportCommand, ViewportId, vec2,
};
use egui_system_font_provider::SystemFontProvider;
use std::{
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tray_icon::TrayIcon;

const GREEN: Color32 = Color32::from_rgb(46, 160, 96);
const RED: Color32 = Color32::from_rgb(214, 84, 72);
const TITLE_BAR_HEIGHT: f32 = 34.0;
const REFRESH_DEVICES: Duration = Duration::from_secs(3);
const HOLD_PEAK: Duration = Duration::from_secs(5);
/// A quiet room is never at exactly zero for this long: the microphone is muted or off.
const MUTED_AFTER: Duration = Duration::from_secs(3);

pub struct App {
    state: SharedState,
    saved_settings: Settings,
    save_error: Option<String>,
    fonts_language: Option<Lang>,
    devices_refreshed: Option<Instant>,
    peak: f32,
    peak_at: Instant,
    last_sound_at: Instant,
    icon: TextureHandle,
    tray: TrayIcon,
    tray_paused: bool,
}

pub fn show_window(ctx: &Context, state: &SharedState) {
    state.lock().unwrap().window_open = true;
    use ViewportCommand::*;
    for command in [Visible(true), Minimized(false), Focus] {
        ctx.send_viewport_cmd_to(ViewportId::ROOT, command);
    }
}

impl App {
    pub fn new(
        ctx: &Context,
        state: SharedState,
        icon: &IconData,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let saved_settings = state.lock().unwrap().settings.clone();
        let icon_size = [icon.width as usize, icon.height as usize];
        Ok(Self {
            icon: ctx.load_texture(
                "icon",
                ColorImage::from_rgba_unmultiplied(icon_size, &icon.rgba),
                TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..Default::default() },
            ),
            saved_settings,
            save_error: None,
            fonts_language: None,
            devices_refreshed: None,
            peak: 0.0,
            peak_at: Instant::now(),
            last_sound_at: Instant::now(),
            tray: tray::create(ctx, state.clone())?,
            tray_paused: false,
            state,
        })
    }

    fn show_title_bar(&self, ui: &mut Ui) {
        let drag = ui.interact(ui.max_rect(), ui.scope_id().with("drag"), Sense::drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            ui.add(Image::new((self.icon.id(), vec2(18.0, 18.0))));
            ui.strong("Lydab");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (symbol, hover_color, command) in [
                    ("✕", RED, ViewportCommand::Close),
                    ("—", ui.visuals().widgets.hovered.bg_fill, ViewportCommand::Minimized(true)),
                ] {
                    let size = vec2(44.0, TITLE_BAR_HEIGHT);
                    let (button, response) = ui.allocate_exact_size(size, Sense::click());
                    let mut color = ui.visuals().text_color();
                    if response.hovered() {
                        ui.painter().rect_filled(button, 0.0, hover_color);
                        color = ui.visuals().strong_text_color();
                    }
                    let (center, font) = (button.center(), FontId::proportional(13.0));
                    ui.painter().text(center, Align2::CENTER_CENTER, symbol, font, color);
                    if response.clicked() {
                        ui.ctx().send_viewport_cmd(command);
                    }
                }
            });
        });
    }

    fn show_level(&mut self, ui: &mut Ui, state: &State) {
        let texts = state.settings.lang().texts();
        let limit = state.settings.limit;
        let level = state.level.unwrap_or(0.0);
        let loud = level >= limit;

        if level >= self.peak || self.peak_at.elapsed() > HOLD_PEAK {
            self.peak = level;
            self.peak_at = Instant::now();
        }
        if state.level != Some(0.0) {
            self.last_sound_at = Instant::now();
        }

        ui.vertical_centered(|ui| {
            let number = state.level.map_or("--".into(), |level| format!("{level:.0}"));
            let number = RichText::new(format!("{number} dB")).size(52.0).strong();
            ui.label(if loud { number.color(RED) } else { number });
            ui.label(if state.paused {
                texts.paused
            } else if state.level.is_none() {
                texts.no_microphone
            } else if self.last_sound_at.elapsed() > MUTED_AFTER {
                texts.silent_microphone
            } else if loud {
                texts.loud
            } else {
                texts.calm
            });
        });
        ui.add_space(8.0);

        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        let x = |level: f32| egui::remap_clamp(level, LIMIT_RANGE, bar.x_range());
        let (painter, visuals) = (ui.painter(), ui.visuals());
        painter.rect_filled(bar, 4.0, visuals.extreme_bg_color);
        painter.rect_filled(bar.with_max_x(x(level)), 4.0, if loud { RED } else { GREEN });
        painter.vline(x(self.peak), bar.y_range(), (2.0, visuals.weak_text_color()));
        painter.vline(x(limit), bar.y_range(), (3.0, visuals.strong_text_color()));

        let (scale, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
        for (level, align) in
            [(30.0, Align2::LEFT_TOP), (65.0, Align2::CENTER_TOP), (100.0, Align2::RIGHT_TOP)]
        {
            let position = egui::pos2(x(level), scale.top());
            let color = ui.visuals().weak_text_color();
            ui.painter().text(position, align, level, FontId::proportional(11.0), color);
        }
    }

    fn show_settings(&mut self, ui: &mut Ui, frame: &eframe::Frame, state: &mut State) {
        let settings = &mut state.settings;
        let texts = settings.lang().texts();
        ui.spacing_mut().slider_width = ui.available_width() - 70.0;
        ui.spacing_mut().combo_width = ui.available_width();
        ui.spacing_mut().combo_height = 300.0;
        let list =
            |id, selected: String| ComboBox::from_id_salt(id).selected_text(selected).truncate();

        ui.strong(texts.limit);
        ui.add(Slider::new(&mut settings.limit, LIMIT_RANGE).integer().suffix(" dB"));
        ui.weak(texts.limit_hint);
        ui.add_space(8.0);

        for (label, choice, devices) in [
            (texts.microphone, &mut settings.microphone, &state.microphones),
            (texts.output, &mut settings.output, &state.outputs),
        ] {
            ui.strong(label);
            let selected = choice.as_ref().map_or(texts.windows_default.into(), |d| d.name.clone());
            list(label, selected).show_ui(ui, |ui| {
                ui.selectable_value(choice, None, texts.windows_default);
                for device in devices {
                    ui.selectable_value(choice, Some(device.clone()), &device.name);
                }
            });
            ui.add_space(8.0);
        }

        ui.strong(texts.sound);
        let file_name = settings.sound.as_deref().and_then(Path::file_name);
        let selected = file_name.map_or(texts.default_sound.into(), |n| n.to_string_lossy());
        list("sound", selected.into_owned()).show_ui(ui, |ui| {
            ui.selectable_value(&mut settings.sound, None, texts.default_sound);
            if ui.selectable_label(settings.sound.is_some(), texts.choose_sound).clicked() {
                ui.close();
                let dialog = rfd::FileDialog::new()
                    .set_parent(frame)
                    .add_filter(texts.audio_files, &sound::EXTENSIONS);
                let (state, ctx) = (self.state.clone(), ui.ctx().clone());
                // In a thread, because it only returns once the user closes it.
                thread::spawn(move || {
                    if let Some(path) = dialog.pick_file() {
                        state.lock().unwrap().settings.sound = Some(path);
                        ctx.request_repaint();
                    }
                });
            }
        });
        ui.add_space(8.0);

        ui.strong(texts.volume);
        let mut percent = settings.volume * 100.0;
        if ui.add(Slider::new(&mut percent, 0.0..=100.0).integer().suffix("%")).changed() {
            settings.volume = percent / 100.0;
        }
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            state.play_test |= ui.button(texts.test).clicked();
            if ui.button(if state.paused { texts.resume } else { texts.pause }).clicked() {
                state.paused = !state.paused;
            }
        });
        ui.add_space(8.0);

        // The globe helps whoever ended up in a language they cannot read.
        ui.strong(format!("🌐 {}", texts.language));
        let selected = settings.language.map_or(texts.same_as_windows, Lang::name);
        list("language", selected.into()).show_ui(ui, |ui| {
            ui.selectable_value(&mut settings.language, None, texts.same_as_windows);
            for lang in Lang::ALL {
                ui.selectable_value(&mut settings.language, Some(lang), lang.name());
            }
        });
        ui.add_space(4.0);

        let save_error = self.save_error.as_ref().map(|e| texts.save_error.replace("{}", e));
        let errors =
            [&state.microphone_error, &state.output_error, &state.sound_error, &save_error];
        for error in errors.into_iter().flatten() {
            ui.colored_label(RED, error);
        }
        ui.weak(texts.close_hint);
    }
}

impl eframe::App for App {
    /// Also runs while the window is hidden.
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let mut state = self.state.lock().unwrap();
        if state.paused != self.tray_paused {
            self.tray_paused = state.paused;
            let _ = self.tray.set_icon(tray::icon(state.paused).ok());
        }
        // While a slider is being dragged, saving waits.
        if state.settings != self.saved_settings && !ctx.input(|i| i.pointer.any_down()) {
            self.saved_settings = state.settings.clone();
            self.save_error = state.settings.save().err().map(|e| e.to_string());
        }
        if ctx.input(|i| i.viewport().close_requested()) && !state.quitting {
            state.window_open = false;
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let state = self.state.clone();
        let mut state = state.lock().unwrap();

        if self.devices_refreshed.is_none_or(|at| at.elapsed() > REFRESH_DEVICES) {
            self.devices_refreshed = Some(Instant::now());
            state.list_devices = true;
        }
        let lang = state.settings.lang();
        if self.fonts_language != Some(lang) {
            self.fonts_language = Some(lang);
            let fonts = SystemFontProvider::new().with_locale(Some(lang.font_locale()));
            ui.ctx().set_font_providers(vec![Arc::new(fonts)]);
        }

        let title_bar = Frame::new().fill(ui.visuals().extreme_bg_color);
        Panel::top("title_bar")
            .exact_size(TITLE_BAR_HEIGHT)
            .frame(title_bar)
            .show_separator_line(false)
            .show(ui, |ui| self.show_title_bar(ui));

        let height = CentralPanel::default()
            .show(ui, |ui| {
                let margin = ui.min_rect().top() - TITLE_BAR_HEIGHT;
                self.show_level(ui, &state);
                ui.add_space(8.0);
                self.show_settings(ui, frame, &mut state);
                (ui.cursor().top() - ui.spacing().item_spacing.y + margin).ceil()
            })
            .inner;
        let border = ui.visuals().window_stroke;
        ui.painter().rect_stroke(ui.ctx().content_rect(), 0.0, border, StrokeKind::Inside);

        // The window fits its content, whose height depends on the language and on errors.
        let size = ui.ctx().content_rect().size();
        if (size.y - height).abs() > 1.0 {
            ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(vec2(size.x, height)));
        }
        // eframe goes on calling this while the window is in the tray, where it would waste power.
        if state.window_open {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
    }
}
