use crate::{
    SharedState, State, autostart,
    i18n::{Lang, Texts},
    settings::{ALERT_DELAYS, LIMIT_RANGE, Settings},
    sound,
    tray::Tray,
    update::{self, Update},
};
use eframe::egui::{
    self, Align, Align2, Button, CentralPanel, Color32, ColorImage, ComboBox, Context,
    CornerRadius, FontId, Frame, IconData, Image, Layout, Panel, Rect, Response, RichText, Role,
    Sense, Slider, StrokeKind, TextureFilter, TextureHandle, TextureOptions, Theme, Ui, Vec2,
    ViewportCommand, WidgetInfo, vec2,
};
use egui_system_font_provider::SystemFontProvider;
use std::{
    path::Path,
    process::Command,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const GREEN: Color32 = Color32::from_rgb(46, 160, 96);
const RED: Color32 = Color32::from_rgb(214, 84, 72);
const TITLE_BAR_HEIGHT: f32 = 42.0;
const METER_RADIUS: f32 = 104.0;
const CONTROL_WIDTH: f32 = 212.0;
const REFRESH_DEVICES: Duration = Duration::from_secs(3);
const HOLD_PEAK: Duration = Duration::from_secs(5);
/// A quiet room is never at exactly zero for this long: the microphone is muted or off.
const MUTED_AFTER: Duration = Duration::from_secs(3);

pub struct App {
    state: SharedState,
    saved_settings: Settings,
    save_error: Option<String>,
    fonts_language: Option<Lang>,
    settings_open: bool,
    devices_refreshed: Instant,
    peak: f32,
    peak_at: Instant,
    last_sound_at: Instant,
    icon: TextureHandle,
    tray: &'static Tray,
}

impl App {
    pub fn new(ctx: &Context, state: SharedState, tray: &'static Tray, icon: &IconData) -> Self {
        let saved_settings = {
            let mut state = state.lock().unwrap();
            state.window = Some(ctx.clone());
            state.list_devices = true;
            state.settings.clone()
        };
        set_style(ctx);
        let icon_size = [icon.width as usize, icon.height as usize];
        Self {
            icon: ctx.load_texture(
                "icon",
                ColorImage::from_rgba_unmultiplied(icon_size, &icon.rgba),
                TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..Default::default() },
            ),
            saved_settings,
            save_error: None,
            fonts_language: None,
            settings_open: false,
            devices_refreshed: Instant::now(),
            peak: 0.0,
            peak_at: Instant::now(),
            last_sound_at: Instant::now(),
            tray,
            state,
        }
    }

    fn save_settings(&mut self) {
        let settings = &self.state.lock().unwrap().settings;
        if *settings != self.saved_settings {
            self.saved_settings = settings.clone();
            self.save_error = settings.save().err().map(|e| e.to_string());
        }
    }

    fn show_title_bar(&self, ui: &mut Ui, texts: &Texts) {
        let drag = ui.interact(ui.max_rect(), ui.scope_id().with("drag"), Sense::drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.horizontal_centered(|ui| {
            ui.add_space(14.0);
            ui.add(Image::new((self.icon.id(), vec2(22.0, 22.0))));
            ui.label(RichText::new("Lodab").size(15.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                // Also takes drags, so that pressing a button does not start to move the window.
                let sense = Sense::click_and_drag();
                let size = vec2(32.0, 28.0);

                let (area, close) = ui.allocate_exact_size(size, sense);
                let mut color = ui.visuals().text_color();
                if close.hovered() {
                    ui.painter().rect_filled(area, 6.0, RED);
                    color = Color32::WHITE;
                }
                let cross = Rect::from_center_size(area.center(), vec2(9.0, 9.0));
                ui.painter().line_segment([cross.left_top(), cross.right_bottom()], (1.3, color));
                ui.painter().line_segment([cross.right_top(), cross.left_bottom()], (1.3, color));
                if close.on_hover_text(texts.close_hint).clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }

                let (area, minimize) = ui.allocate_exact_size(size, sense);
                let mut color = ui.visuals().text_color();
                if minimize.hovered() {
                    ui.painter().rect_filled(area, 6.0, ui.visuals().widgets.hovered.bg_fill);
                    color = ui.visuals().strong_text_color();
                }
                let x = area.center().x - 5.0..=area.center().x + 5.0;
                ui.painter().hline(x, area.center().y, (1.3, color));
                if minimize.clicked() {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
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

        let size = vec2(ui.available_width(), METER_RADIUS * 1.75 + 10.0);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let center = area.center_top() + vec2(0.0, METER_RADIUS + 6.0);
        // The meter is an arc open at the bottom, from 30 on the left to 100 on the right.
        let angle = |level: f32| egui::remap_clamp(level, LIMIT_RANGE, 150.0..=390.0);
        let point = |angle: f32, radius: f32| center + radius * Vec2::angled(angle.to_radians());
        let (painter, visuals) = (ui.painter(), ui.visuals());
        let arc = |to: f32, color: Color32| {
            let steps = ((to - 150.0) / 3.0).ceil().max(1.0) as usize;
            let step = (to - 150.0) / steps as f32;
            let points = (0..=steps).map(|i| point(150.0 + i as f32 * step, METER_RADIUS));
            painter.line(points.collect(), (14.0, color));
            painter.circle_filled(point(150.0, METER_RADIUS), 7.0, color);
            painter.circle_filled(point(to, METER_RADIUS), 7.0, color);
        };
        let mark = |level: f32, stroke: (f32, Color32)| {
            let angle = angle(level);
            painter.line_segment(
                [point(angle, METER_RADIUS - 10.0), point(angle, METER_RADIUS + 10.0)],
                stroke,
            );
        };
        let color = if loud { RED } else { GREEN };
        arc(390.0, visuals.extreme_bg_color);
        if level > *LIMIT_RANGE.start() {
            arc(angle(level), color);
        }
        mark(self.peak, (2.0, visuals.weak_text_color()));
        mark(limit, (3.0, visuals.strong_text_color()));

        let number = state.level.map_or("--".into(), |level| format!("{level:.0}"));
        let number_color = if loud { RED } else { visuals.strong_text_color() };
        for (position, text, size, color) in [
            (center, number.as_str(), 60.0, number_color),
            (center + vec2(0.0, 42.0), "dB", 16.0, visuals.weak_text_color()),
            (point(150.0, METER_RADIUS) + vec2(0.0, 20.0), "30", 11.0, visuals.weak_text_color()),
            (point(390.0, METER_RADIUS) + vec2(0.0, 20.0), "100", 11.0, visuals.weak_text_color()),
        ] {
            painter.text(position, Align2::CENTER_CENTER, text, FontId::proportional(size), color);
        }

        let status = if state.paused {
            texts.paused
        } else if state.level.is_none() {
            texts.no_microphone
        } else if self.last_sound_at.elapsed() > MUTED_AFTER {
            texts.silent_microphone
        } else if loud {
            texts.loud
        } else {
            texts.calm
        };
        ui.vertical_centered(|ui| ui.label(RichText::new(status).size(15.0)));
    }

    fn show_main(&mut self, ui: &mut Ui, state: &mut State) {
        self.show_level(ui, state);
        ui.add_space(4.0);

        let texts = state.settings.lang().texts();
        card(ui, |ui| {
            ui.strong(texts.limit);
            ui.spacing_mut().slider_width = ui.available_width() - 74.0;
            ui.add(Slider::new(&mut state.settings.limit, LIMIT_RANGE).integer().suffix(" dB"));
            ui.weak(texts.limit_hint);
        });

        ui.horizontal(|ui| {
            let size = vec2((ui.available_width() - ui.spacing().item_spacing.x) / 2.0, 36.0);
            let pause = if state.paused { texts.resume } else { texts.pause };
            if ui.add(Button::new(pause).min_size(size)).clicked() {
                state.paused = !state.paused;
                self.tray.show_paused(state.paused);
            }
            let settings = format!("⚙ {}", texts.settings);
            if ui.add(Button::new(settings).min_size(size)).clicked() {
                self.settings_open = true;
            }
        });
    }

    fn show_settings(&mut self, ui: &mut Ui, frame: &eframe::Frame, state: &mut State) {
        let settings = &mut state.settings;
        let texts = settings.lang().texts();
        ui.spacing_mut().combo_height = 300.0;
        let list = |id, selected: String| {
            ComboBox::from_id_salt(id).selected_text(selected).width(CONTROL_WIDTH).truncate()
        };

        ui.horizontal(|ui| {
            if ui.button(format!("← {}", texts.back)).clicked() {
                self.settings_open = false;
            }
            ui.label(RichText::new(texts.settings).size(17.0).strong());
        });

        card(ui, |ui| {
            for (label, choice, devices) in [
                (texts.microphone, &mut settings.microphone, &state.microphones),
                (texts.output, &mut settings.output, &state.outputs),
            ] {
                let selected =
                    choice.as_ref().map_or(texts.windows_default.into(), |d| d.name.clone());
                row(ui, label, |ui| {
                    let opened = list(label, selected).show_ui(ui, |ui| {
                        ui.selectable_value(choice, None, texts.windows_default);
                        for device in devices {
                            ui.selectable_value(choice, Some(device.clone()), &device.name);
                        }
                    });
                    if opened.inner.is_some() && self.devices_refreshed.elapsed() > REFRESH_DEVICES
                    {
                        self.devices_refreshed = Instant::now();
                        state.list_devices = true;
                    }
                });
            }
        });

        card(ui, |ui| {
            row(ui, texts.alert_delay, |ui| {
                let delay = &mut settings.alert_delay;
                list("alert_delay", texts.delay(*delay)).show_ui(ui, |ui| {
                    for option in ALERT_DELAYS {
                        ui.selectable_value(delay, option, texts.delay(option));
                    }
                });
            })
            .on_hover_text(texts.alert_delay_hint);

            row(ui, texts.sound, |ui| {
                let file_name = settings.sound.as_deref().and_then(Path::file_name);
                let selected =
                    file_name.map_or(texts.default_sound.into(), |n| n.to_string_lossy());
                list("sound", selected.into_owned()).show_ui(ui, |ui| {
                    ui.selectable_value(&mut settings.sound, None, texts.default_sound);
                    if ui.selectable_label(settings.sound.is_some(), texts.choose_sound).clicked() {
                        ui.close();
                        self.choose_sound(ui.ctx(), frame, texts);
                    }
                });
            });

            row(ui, texts.volume, |ui| {
                ui.spacing_mut().slider_width = CONTROL_WIDTH - 62.0;
                let mut percent = settings.volume * 100.0;
                if ui.add(Slider::new(&mut percent, 0.0..=100.0).integer().suffix("%")).changed() {
                    settings.volume = percent / 100.0;
                }
            });
            row(ui, "", |ui| {
                let button = Button::new(texts.test).min_size(vec2(CONTROL_WIDTH, 0.0));
                state.play_test |= ui.add(button).clicked();
            });
        });

        card(ui, |ui| {
            row(ui, texts.start_with_windows, |ui| {
                if toggle(ui, &mut state.start_with_windows).clicked() {
                    state.start_with_windows = autostart::set(state.start_with_windows);
                }
            });
            // The globe helps whoever ended up in a language they cannot read.
            row(ui, &format!("🌐 {}", texts.language), |ui| {
                let selected = settings.language.map_or(texts.same_as_windows, Lang::name);
                list("language", selected.into()).show_ui(ui, |ui| {
                    ui.selectable_value(&mut settings.language, None, texts.same_as_windows);
                    for lang in Lang::ALL {
                        ui.selectable_value(&mut settings.language, Some(lang), lang.name());
                    }
                });
            });
        });

        card(ui, |ui| {
            row(ui, &format!("{} {}", texts.version, env!("CARGO_PKG_VERSION")), |ui| {
                use Update::*;
                let text = match &state.update {
                    NotChecked => texts.check_updates.into(),
                    Checking => texts.checking.into(),
                    Latest => texts.latest_version.into(),
                    Available(version) => texts.update_to.replace("{}", version),
                    Downloading => texts.downloading.into(),
                    Installed(version) => texts.restart.replace("{}", version),
                    NotInstalled(version) => texts.download.replace("{}", version),
                    Failed => texts.check_failed.into(),
                };
                let mut button = Button::new(text).min_size(vec2(CONTROL_WIDTH, 0.0));
                if matches!(state.update, Available(_) | Installed(_) | NotInstalled(_)) {
                    button = button.fill(GREEN);
                }
                let busy = matches!(state.update, Checking | Downloading);
                if !ui.add_enabled(!busy, button).clicked() {
                    return;
                }
                match state.update {
                    Installed(_) => {
                        state.reopen_window = true;
                        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                    }
                    NotInstalled(_) => {
                        let _ = Command::new("explorer").arg(update::DOWNLOAD_PAGE).spawn();
                    }
                    _ => {
                        let install = settings.auto_update || matches!(state.update, Available(_));
                        let state = self.state.clone();
                        thread::spawn(move || update::update(&state, install));
                    }
                }
            });
            row(ui, texts.auto_update, |ui| toggle(ui, &mut settings.auto_update))
                .on_hover_text(texts.auto_update_hint);
        });
    }

    fn choose_sound(&self, ctx: &Context, frame: &eframe::Frame, texts: &Texts) {
        let dialog = rfd::FileDialog::new()
            .set_parent(frame)
            .add_filter(texts.audio_files, &sound::EXTENSIONS);
        let (state, ctx) = (self.state.clone(), ctx.clone());
        // In a thread, because it only returns once the user closes it.
        thread::spawn(move || {
            if let Some(path) = dialog.pick_file() {
                state.lock().unwrap().settings.sound = Some(path);
                ctx.request_repaint();
            }
        });
    }

    fn show_errors(&self, ui: &mut Ui, state: &State) {
        let texts = state.settings.lang().texts();
        let save_error = self.save_error.as_ref().map(|e| texts.save_error.replace("{}", e));
        let errors =
            [&state.microphone_error, &state.output_error, &state.sound_error, &save_error];
        for error in errors.into_iter().flatten() {
            ui.colored_label(RED, error);
        }
    }
}

fn set_style(ctx: &Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(10.0, 5.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.tooltip_width = 300.0;
        style.visuals.slider_trailing_fill = true;
        style.visuals.selection.bg_fill = GREEN;
        style.visuals.selection.stroke.color = Color32::WHITE;
        let widgets = &mut style.visuals.widgets;
        for widget in
            [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.open]
        {
            widget.corner_radius = CornerRadius::same(6);
        }
    });
    for (theme, background, card) in [(Theme::Dark, 22, 32), (Theme::Light, 240, 255)] {
        ctx.style_mut_of(theme, |style| {
            style.visuals.panel_fill = Color32::from_gray(background);
            style.visuals.faint_bg_color = Color32::from_gray(card);
        });
    }
}

fn card(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(10).inner_margin(12).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        },
    );
}

fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (area, response) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, ""));
    let widget = ui.visuals().widgets.style(&response);
    let fill = if *on { GREEN } else { widget.bg_fill };
    let x = if *on { area.right() - 11.0 } else { area.left() + 11.0 };
    ui.painter().rect_filled(area, 11.0, fill);
    ui.painter().circle_filled(egui::pos2(x, area.center().y), 7.0, Color32::WHITE);
    response
}

/// A label on the left and what it is about on the right.
fn row<R>(ui: &mut Ui, label: &str, control: impl FnOnce(&mut Ui) -> R) -> Response {
    ui.horizontal(|ui| {
        let color = ui.visuals().widgets.inactive.text_color();
        let label = ui.label(RichText::new(label).color(color));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let size = vec2(CONTROL_WIDTH, ui.available_height());
            ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(CONTROL_WIDTH);
                control(ui)
            });
        });
        label
    })
    .inner
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        // While a slider is being dragged, saving waits.
        if !ctx.input(|i| i.pointer.any_down()) {
            self.save_settings();
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save_settings();
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let state = self.state.clone();
        let mut state = state.lock().unwrap();

        let lang = state.settings.lang();
        if self.fonts_language != Some(lang) {
            self.fonts_language = Some(lang);
            let fonts = SystemFontProvider::new().with_locale(Some(lang.font_locale()));
            ui.ctx().set_font_providers(vec![Arc::new(fonts)]);
        }

        let title_bar = Frame::new().fill(ui.visuals().panel_fill);
        Panel::top("title_bar")
            .exact_size(TITLE_BAR_HEIGHT)
            .frame(title_bar)
            .show_separator_line(false)
            .show(ui, |ui| self.show_title_bar(ui, lang.texts()));

        let height = CentralPanel::default()
            .frame(Frame::central_panel(ui.style()).inner_margin(12))
            .show(ui, |ui| {
                let margin = ui.min_rect().top() - TITLE_BAR_HEIGHT;
                if self.settings_open {
                    self.show_settings(ui, frame, &mut state);
                } else {
                    self.show_main(ui, &mut state);
                }
                self.show_errors(ui, &state);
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
        // The audio thread asks for a repaint when the level changes. This one is for the rest.
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }
}
