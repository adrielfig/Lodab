use crate::{
    SharedState,
    meter::Meter,
    settings::Device,
    sound::{self, Sound},
};
use cpal::{
    ErrorKind, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    mem::take,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    thread,
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_millis(50);
const RETRY_MICROPHONE: Duration = Duration::from_secs(2);
const MIN_TIME_BETWEEN_ALERTS: Duration = Duration::from_secs(3);
/// Pauses between words are shorter than this.
const SPEECH_GAP: Duration = Duration::from_millis(400);

/// Measures for how long the voice stays above the limit.
#[derive(Default)]
struct LoudTime {
    since: Option<Instant>,
    last: Option<Instant>,
}

impl LoudTime {
    fn update(&mut self, too_loud: bool, now: Instant) -> Duration {
        if too_loud {
            self.last = Some(now);
            return now - *self.since.get_or_insert(now);
        }
        if self.last.is_none_or(|last| now - last > SPEECH_GAP) {
            self.since = None;
        }
        Duration::ZERO
    }
}

/// Listens to the microphone and plays the alerts, for as long as the program runs.
pub fn run(state: SharedState) {
    let mut microphone: Option<Microphone> = None;
    let mut next_try = Instant::now();
    let mut sound = Arc::new(sound::chime());
    let mut sound_path = None;
    let mut _playing: Option<Stream> = None; // dropping it stops the sound
    let mut quiet_until = Instant::now();
    let mut loud_time = LoudTime::default();

    loop {
        thread::sleep(TICK);
        let (settings, paused, testing, listing) = {
            let mut s = state.lock().unwrap();
            (s.settings.clone(), s.paused, take(&mut s.play_test), take(&mut s.list_devices))
        };
        let texts = settings.lang().texts();

        if listing {
            let (microphones, outputs) = list_devices();
            let mut s = state.lock().unwrap();
            s.microphones = microphones;
            s.outputs = outputs;
        }

        if let Some(m) = &microphone
            && (paused || m.device != settings.microphone || m.failed.load(Relaxed))
        {
            microphone = None;
            next_try = Instant::now();
        }
        if paused {
            state.lock().unwrap().microphone_error = None;
        } else if microphone.is_none() && Instant::now() >= next_try {
            next_try = Instant::now() + RETRY_MICROPHONE;
            let result = open_microphone(&settings.microphone);
            state.lock().unwrap().microphone_error =
                result.as_ref().err().map(|e| texts.microphone_error.replace("{}", &e.to_string()));
            microphone = result.ok();
        }

        // Testing also gives another chance to a file that could not be used.
        let sound_failed = state.lock().unwrap().sound_error.is_some();
        if settings.sound != sound_path || (testing && sound_failed) {
            let result = settings.sound.as_deref().map_or_else(|| Ok(sound::chime()), sound::load);
            state.lock().unwrap().sound_error =
                result.as_ref().err().map(|e| texts.sound_error.replace("{}", &e.to_string()));
            sound = Arc::new(result.unwrap_or_else(|_| sound::chime()));
            sound_path = settings.sound.clone();
        }

        // In half decibels, because smaller changes are not worth painting the window again.
        let level = microphone
            .as_ref()
            .map(|m| (f32::from_bits(m.level.load(Relaxed)) * 2.0).round() / 2.0);
        let window = {
            let mut s = state.lock().unwrap();
            let changed = s.level != level;
            s.level = level;
            s.window.clone().filter(|_| changed)
        };
        if let Some(window) = window {
            // Without a delay, egui paints twice.
            window.request_repaint_after(Duration::from_millis(1));
        }

        let now = Instant::now();
        let quiet = now < quiet_until;
        if !quiet {
            _playing = None;
        }
        let too_loud = !quiet && level.is_some_and(|l| l >= settings.limit);
        let long_enough =
            loud_time.update(too_loud, now) >= Duration::from_secs_f32(settings.alert_delay);
        if testing || (too_loud && long_enough) {
            let mut error = None;
            let mut result = play(&settings.output, &sound, settings.volume);
            if result.is_err()
                && let Some(output) = &settings.output
            {
                error = Some(texts.output_fallback.replace("{}", &output.name));
                result = play(&None, &sound, settings.volume);
            }
            match result {
                Ok(stream) => _playing = Some(stream),
                Err(e) => error = Some(texts.output_error.replace("{}", &e.to_string())),
            }
            state.lock().unwrap().output_error = error;
            // The extra second keeps the microphone from hearing one alert and causing another.
            let length = Duration::from_secs_f32(sound.seconds() + 1.0);
            loud_time = LoudTime::default();
            quiet_until = now + length.max(MIN_TIME_BETWEEN_ALERTS);
        }
    }
}

struct Microphone {
    device: Option<Device>,
    /// The bits of an `f32`.
    level: Arc<AtomicU32>,
    failed: Arc<AtomicBool>,
    _stream: Stream,
}

// Windows shares every device as `f32`, so no other sample format is needed below.

fn open_microphone(choice: &Option<Device>) -> Result<Microphone, cpal::Error> {
    let host = cpal::default_host();
    let device = match choice {
        Some(d) => host.device_by_id(&d.id.parse()?),
        None => host.default_input_device(),
    }
    .ok_or(ErrorKind::DeviceNotAvailable)?;
    let config = device.default_input_config()?.config();

    let level = Arc::new(AtomicU32::new(0f32.to_bits()));
    let failed = Arc::new(AtomicBool::new(false));
    let (level_writer, failed_writer) = (level.clone(), failed.clone());
    let mut meter = Meter::new(config.channels as usize, config.sample_rate as f32);
    let stream = device.build_input_stream(
        config,
        move |samples: &[f32], _| level_writer.store(meter.process(samples).to_bits(), Relaxed),
        move |error| {
            use ErrorKind::*;
            if !matches!(error.kind(), DeviceChanged | Xrun | RealtimeDenied) {
                failed_writer.store(true, Relaxed);
            }
        },
        None,
    )?;
    stream.play()?;
    Ok(Microphone { device: choice.clone(), level, failed, _stream: stream })
}

fn play(choice: &Option<Device>, sound: &Arc<Sound>, volume: f32) -> Result<Stream, cpal::Error> {
    let host = cpal::default_host();
    let device = match choice {
        Some(d) => host.device_by_id(&d.id.parse()?),
        None => host.default_output_device(),
    }
    .ok_or(ErrorKind::DeviceNotAvailable)?;
    let config = device.default_output_config()?.config();

    let (channels, rate) = (config.channels as usize, config.sample_rate as f64);
    let sound = sound.clone();
    let mut frame_index = 0u64;
    let stream = device.build_output_stream(
        config,
        move |samples: &mut [f32], _| {
            for frame in samples.chunks_mut(channels) {
                frame.fill(sound.at(frame_index as f64 / rate) * volume);
                frame_index += 1;
            }
        },
        |_| {},
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn list_devices() -> (Vec<Device>, Vec<Device>) {
    let host = cpal::default_host();
    let describe = |d: cpal::Device| {
        Some(Device { id: d.id().ok()?.to_string(), name: d.description().ok()?.name().to_owned() })
    };
    (
        host.input_devices().map(|d| d.filter_map(describe).collect()).unwrap_or_default(),
        host.output_devices().map(|d| d.filter_map(describe).collect()).unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{State, settings::Settings};

    #[test]
    fn loud_time_ignores_pauses_between_words() {
        let start = Instant::now();
        let mut time = LoudTime::default();
        let mut update =
            |ms, loud| time.update(loud, start + Duration::from_millis(ms)).as_millis();
        assert_eq!([update(0, true), update(300, true), update(500, false)], [0, 300, 0]);
        assert_eq!(update(600, true), 600);
        assert_eq!([update(1100, false), update(1200, true)], [0, 0]);
    }

    /// Needs a microphone and an output: `cargo test -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn works_with_real_devices() {
        let start = Instant::now();
        let (microphones, outputs) = list_devices();
        println!("{microphones:#?}\n{outputs:#?}\nlisted in {:?}", start.elapsed());
        for m in microphones {
            let microphone = open_microphone(&Some(m.clone())).unwrap();
            thread::sleep(Duration::from_secs(3));
            println!("{}: {}", m.name, f32::from_bits(microphone.level.load(Relaxed)));
        }

        let gone = Some(Device { id: "wasapi:gone".into(), name: "Gone".into() });
        let settings = Settings {
            microphone: gone.clone(),
            output: gone,
            sound: Some("gone.mp3".into()),
            volume: 0.0,
            ..Default::default()
        };
        let state = SharedState::default();
        *state.lock().unwrap() = State { settings, play_test: true, ..Default::default() };
        let for_thread = state.clone();
        thread::spawn(move || run(for_thread));

        thread::sleep(Duration::from_secs(1));
        {
            let mut s = state.lock().unwrap();
            println!("{:?}\n{:?}\n{:?}", s.microphone_error, s.output_error, s.sound_error);
            assert!(
                s.microphone_error.is_some() && s.output_error.is_some() && s.sound_error.is_some()
            );
            assert_eq!(s.level, None);
            s.settings = Settings { volume: 0.0, ..Default::default() };
            s.play_test = true;
        }
        thread::sleep(Duration::from_secs(3));
        {
            let mut s = state.lock().unwrap();
            assert_eq!(
                (&s.microphone_error, &s.output_error, &s.sound_error),
                (&None, &None, &None)
            );
            assert!(s.level.is_some());
            s.paused = true;
        }
        thread::sleep(Duration::from_millis(500));
        assert_eq!(state.lock().unwrap().level, None);
    }
}
