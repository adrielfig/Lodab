use std::{error::Error, fs::File, io::Cursor, path::Path};
use symphonia::core::{
    errors::Error as DecodeError,
    formats::{TrackType, probe::Hint},
    io::{MediaSource, MediaSourceStream},
};

pub const EXTENSIONS: [&str; 6] = ["mp3", "wav", "flac", "ogg", "m4a", "aac"];

/// Longer files are cut here: this is an alert, not a song.
const MAX_SECONDS: f32 = 10.0;

pub struct Sound {
    rate: u32,
    samples: Vec<f32>,
}

pub fn chime() -> Sound {
    decode(Box::new(Cursor::new(include_bytes!("../assets/chime.wav"))), "wav").unwrap()
}

/// Reads a file and makes it as loud as the chime, so that no sound startles.
pub fn load(path: &Path) -> Result<Sound, Box<dyn Error>> {
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    let mut sound = decode(Box::new(File::open(path)?), &extension)?;

    let loudness = sound.loudness();
    if loudness < 1e-4 {
        return Err("silent file".into());
    }
    let peak = sound.samples.iter().fold(0f32, |peak, s| peak.max(s.abs()));
    let gain = (chime().loudness() / loudness).min(1.0 / peak);

    // Fading in and out avoids clicks at the edges.
    let (count, rate) = (sound.samples.len(), sound.rate as f32);
    for (i, sample) in sound.samples.iter_mut().enumerate() {
        let fade_in = i as f32 / rate / 0.03;
        let fade_out = (count - 1 - i) as f32 / rate / 0.3;
        *sample *= gain * fade_in.min(fade_out).min(1.0);
    }
    Ok(sound)
}

impl Sound {
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / self.rate as f32
    }

    /// The sample at a moment in seconds, or silence after the end.
    pub fn at(&self, seconds: f64) -> f32 {
        let position = seconds * self.rate as f64;
        let index = position as usize;
        let current = self.samples.get(index).copied().unwrap_or(0.0);
        let next = self.samples.get(index + 1).copied().unwrap_or(0.0);
        current + (next - current) * position.fract() as f32
    }

    /// RMS of the loudest tenth of a second.
    fn loudness(&self) -> f32 {
        self.samples
            .chunks(self.rate as usize / 10)
            .map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt())
            .fold(0.0, f32::max)
    }
}

fn decode(source: Box<dyn MediaSource>, extension: &str) -> Result<Sound, Box<dyn Error>> {
    let mut hint = Hint::new();
    hint.with_extension(extension);
    let stream = MediaSourceStream::new(source, Default::default());
    let mut format = symphonia::default::get_probe().probe(
        &hint,
        stream,
        Default::default(),
        Default::default(),
    )?;
    let track = format.default_track(TrackType::Audio).ok_or("no audio")?;
    let track_id = track.id;
    let codec = track.codec_params.as_ref().and_then(|p| p.audio()).ok_or("no audio")?;
    let mut decoder =
        symphonia::default::get_codecs().make_audio_decoder(codec, &Default::default())?;

    let mut sound = Sound { rate: 0, samples: Vec::new() };
    let mut interleaved: Vec<f32> = Vec::new();
    while sound.rate == 0 || sound.seconds() < MAX_SECONDS {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) | Err(DecodeError::IoError(_)) => break,
            Err(e) => return Err(e.into()),
        };
        if packet.track_id != track_id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(audio) => audio,
            Err(DecodeError::DecodeError(_)) => continue, // damaged piece: skip it
            Err(e) => return Err(e.into()),
        };
        sound.rate = audio.spec().rate();
        let channels = audio.spec().channels().count();
        interleaved.resize(audio.samples_interleaved(), 0.0);
        audio.copy_to_slice_interleaved(&mut interleaved);
        let mono = interleaved.chunks(channels).map(|f| f.iter().sum::<f32>() / channels as f32);
        sound.samples.extend(mono);
    }
    if sound.samples.is_empty() {
        return Err("no audio".into());
    }
    sound.samples.truncate((sound.rate as f32 * MAX_SECONDS) as usize);
    Ok(sound)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Loads a WAV file made of the given samples.
    fn load_wav(
        name: &str,
        rate: u32,
        samples: impl Iterator<Item = f32>,
    ) -> Result<Sound, String> {
        let data: Vec<u8> = samples.flat_map(|s| ((s * 32767.0) as i16).to_le_bytes()).collect();
        let mut wav = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        wav[4..8].copy_from_slice(&(36 + data.len() as u32).to_le_bytes());
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes());
        wav.extend(b"\x02\0\x10\0data");
        wav.extend((data.len() as u32).to_le_bytes());
        wav.extend(data);

        let path = std::env::temp_dir().join(format!("lodab-test-{name}.wav"));
        std::fs::write(&path, wav).unwrap();
        let sound = load(&path).map_err(|e| e.to_string());
        std::fs::remove_file(path).unwrap();
        sound
    }

    fn tone(rate: u32, seconds: u32, amplitude: f32) -> impl Iterator<Item = f32> {
        (0..rate * seconds).map(move |i| amplitude * (i as f32 * 2764.6 / rate as f32).sin())
    }

    #[test]
    fn files_become_as_loud_as_the_chime() {
        for (name, rate, amplitude) in [("loud", 44_100, 1.0), ("quiet", 8_000, 0.05)] {
            let sound = load_wav(name, rate, tone(rate, 1, amplitude)).unwrap();
            let ratio = sound.loudness() / chime().loudness();
            assert!((ratio - 1.0).abs() < 0.1, "{name}: {ratio}");
            assert!((sound.seconds() - 1.0).abs() < 0.01);
        }
    }

    #[test]
    fn long_files_are_cut_and_fade_out() {
        let sound = load_wav("long", 8_000, tone(8_000, 15, 0.5)).unwrap();
        assert_eq!(sound.seconds(), MAX_SECONDS);
        assert_eq!(*sound.samples.last().unwrap(), 0.0);
    }

    #[test]
    fn files_without_sound_are_refused() {
        assert!(load_wav("silent", 8_000, tone(8_000, 1, 0.0)).is_err());
        assert!(load(Path::new("Cargo.toml")).is_err());
        assert!(load(Path::new("missing.mp3")).is_err());
    }

    #[test]
    fn plays_at_the_right_speed() {
        let sound = Sound { rate: 100, samples: vec![0.0, 1.0, 2.0] };
        assert_eq!([0.01, 0.015, 0.02, 5.0].map(|t| sound.at(t)), [1.0, 1.5, 2.0, 0.0]);
    }
}
