/// Response time: long enough for a key press to weigh little, short enough to follow speech.
const SMOOTHING_SECONDS: f32 = 0.3;

/// Removes breath, bumps on the desk and the constant offset of cheap microphones.
const HIGH_PASS_HZ: f32 = 80.0;

/// Measures how loud the sound of a microphone is.
pub struct Meter {
    channels: Vec<Channel>,
    high_pass: f32,
    smoothing: f32,
}

#[derive(Clone, Default)]
struct Channel {
    last_input: f32,
    last_output: f32,
    power: f32,
}

impl Meter {
    pub fn new(channels: usize, sample_rate: f32) -> Self {
        Self {
            channels: vec![Channel::default(); channels],
            high_pass: (-std::f32::consts::TAU * HIGH_PASS_HZ / sample_rate).exp(),
            smoothing: 1.0 - (-1.0 / (SMOOTHING_SECONDS * sample_rate)).exp(),
        }
    }

    /// Takes the next samples, with the channels interleaved, and returns the current level.
    ///
    /// A microphone cannot tell the real sound pressure, only how close it is to its maximum
    /// (dBFS, from -100 to 0). Adding 100 gives a friendlier scale, where 100 is the maximum.
    pub fn process(&mut self, samples: &[f32]) -> f32 {
        for frame in samples.chunks(self.channels.len()) {
            for (channel, &input) in self.channels.iter_mut().zip(frame) {
                let output = input - channel.last_input + self.high_pass * channel.last_output;
                channel.last_input = input;
                channel.last_output = output;
                channel.power += self.smoothing * (output * output - channel.power);
            }
        }
        // Many microphones claim to be stereo but fill only one side, so the loudest one counts.
        let power = self.channels.iter().map(|c| c.power).fold(0.0, f32::max);
        // Doubling the power makes a full-scale sine read exactly 0 dBFS.
        let dbfs = 10.0 * (power * 2.0).max(1e-10).log10();
        (dbfs + 100.0).clamp(0.0, 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn sine(amplitude: f32, seconds: f32) -> Vec<f32> {
        (0..(RATE * seconds) as usize)
            .map(|i| amplitude * (std::f32::consts::TAU * 1000.0 * i as f32 / RATE).sin())
            .collect()
    }

    #[test]
    fn reads_the_level_of_a_sine() {
        for (amplitude, expected) in [(1.0, 100.0), (0.1, 80.0), (0.01, 60.0)] {
            let level = Meter::new(1, RATE).process(&sine(amplitude, 3.0));
            assert!((level - expected).abs() < 0.3, "{amplitude}: {level}");
        }
    }

    #[test]
    fn silence_and_a_constant_offset_are_quiet() {
        assert_eq!(Meter::new(1, RATE).process(&[0.0; 100]), 0.0);
        assert!(Meter::new(1, RATE).process(&vec![0.2; 240_000]) < 25.0);
    }

    #[test]
    fn one_silent_side_changes_nothing() {
        let mono = sine(0.1, 1.0);
        let stereo: Vec<f32> = mono.iter().flat_map(|&s| [0.0, s]).collect();
        let difference = Meter::new(1, RATE).process(&mono) - Meter::new(2, RATE).process(&stereo);
        assert!(difference.abs() < 0.01);
    }

    #[test]
    fn a_click_weighs_much_less_than_speech() {
        let click = Meter::new(1, RATE).process(&sine(0.3, 0.005));
        let speech = Meter::new(1, RATE).process(&sine(0.3, 1.0));
        assert!(speech - click > 15.0);
    }
}
