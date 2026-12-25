use std::path::Path;
use windows::{
    Win32::{
        Media::MediaFoundation::*,
        System::Com::{COINIT_MULTITHREADED, CoInitializeEx},
    },
    core::{Error, HSTRING, Result},
};

pub const EXTENSIONS: [&str; 6] = ["mp3", "m4a", "aac", "flac", "wav", "wma"];

/// Longer files are cut here: this is an alert, not a song.
const MAX_SECONDS: f32 = 10.0;

pub struct Sound {
    rate: u32,
    samples: Vec<f32>,
}

pub fn chime() -> Sound {
    // After a header of 44 bytes come samples of 16 bits, in mono.
    let samples = include_bytes!("../assets/chime.wav")[44..]
        .chunks(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0)
        .collect();
    Sound { rate: 48_000, samples }
}

/// Reads a file and makes it as loud as the chime, so that no sound startles.
pub fn load(path: &Path) -> Result<Sound> {
    // Media Foundation is only kept while it is needed, because it uses some memory.
    let mut sound = unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
        let sound = decode(path);
        MFShutdown()?;
        sound?
    };

    let loudness = sound.loudness();
    if loudness < 1e-4 {
        return Err(Error::new(MF_E_INVALID_STREAM_DATA, "silent file"));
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

unsafe fn decode(path: &Path) -> Result<Sound> {
    let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
    let mut samples = Vec::new();
    unsafe {
        // Opened as a stream, because names with "#" or "%" are misread as addresses.
        let file = MFCreateFile(
            MF_ACCESSMODE_READ,
            MF_OPENMODE_FAIL_IF_NOT_EXIST,
            MF_FILEFLAGS_NONE,
            &HSTRING::from(path.as_os_str()),
        )?;
        let reader = MFCreateSourceReaderFromByteStream(&file, None)?;
        let format = MFCreateMediaType()?;
        format.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        format.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
        reader.SetCurrentMediaType(stream, None, &format)?;
        let format = reader.GetCurrentMediaType(stream)?;
        let rate = format.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?;
        let channels = format.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as usize;

        let wanted = (rate as f32 * MAX_SECONDS) as usize;
        while samples.len() < wanted {
            let mut flags = 0;
            let mut sample = None;
            reader.ReadSample(stream, 0, None, Some(&mut flags), None, Some(&mut sample))?;
            if let Some(sample) = sample {
                let buffer = sample.ConvertToContiguousBuffer()?;
                let mut data = std::ptr::null_mut();
                let mut bytes = 0;
                buffer.Lock(&mut data, None, Some(&mut bytes))?;
                let values = std::slice::from_raw_parts(data as *const f32, bytes as usize / 4);
                let mono = values.chunks(channels).map(|c| c.iter().sum::<f32>() / channels as f32);
                samples.extend(mono);
                buffer.Unlock()?;
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                break;
            }
        }
        samples.truncate(wanted);
        Ok(Sound { rate, samples })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Loads a WAV file made of the given samples.
    fn load_wav(name: &str, rate: u32, samples: impl Iterator<Item = f32>) -> Result<Sound> {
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
        let sound = load(&path);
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
