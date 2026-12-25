//! Speakers.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use ssasr_j2me::mixer::{mixer, Mixer, Speaker};
use ssasr_j2me::rt::{host, SoundEvent};

pub struct Sound {
    speaker: Speaker,
    _stream: Stream,
}

impl Sound {
    /// `None` if the computer has nothing to play sounds with.
    pub fn start(font: &[u8], volume: f32) -> Option<Sound> {
        let device = cpal::default_host().default_output_device()?;
        let found = device.default_output_config().ok()?;
        let (format, config) = (found.sample_format(), found.config());
        let (speaker, mixer) = mixer(font, config.sample_rate.0 as f64).ok()?;
        speaker.set_volume(volume);
        let stream = match format {
            SampleFormat::I16 => stream::<i16>(&device, &config, mixer),
            SampleFormat::U16 => stream::<u16>(&device, &config, mixer),
            SampleFormat::I32 => stream::<i32>(&device, &config, mixer),
            _ => stream::<f32>(&device, &config, mixer),
        }?;
        stream.play().ok()?;
        Some(Sound { speaker, _stream: stream })
    }

    /// Returns how many milliseconds a controller should vibrate, or 0.
    pub fn play(&mut self, events: Vec<SoundEvent>) -> i32 {
        while let Some(id) = self.speaker.ended() {
            host().sound_ended(id);
        }
        self.speaker.play(events)
    }

    pub fn set_volume(&self, volume: f32) {
        self.speaker.set_volume(volume);
    }
}

fn stream<T: SizedSample + FromSample<f32>>(device: &cpal::Device, config: &StreamConfig, mut mixer: Mixer) -> Option<Stream> {
    let channels = config.channels as usize;
    let mut both = Vec::new();
    let fill = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
        both.resize(out.len() / channels * 2, 0.0f32);
        mixer.render(&mut both);
        for (to, from) in out.chunks_exact_mut(channels).zip(both.chunks_exact(2)) {
            to.fill(T::EQUILIBRIUM);
            if channels == 1 {
                to[0] = T::from_sample((from[0] + from[1]) / 2.0);
            } else {
                (to[0], to[1]) = (T::from_sample(from[0]), T::from_sample(from[1]));
            }
        }
    };
    device.build_output_stream(config, fill, |e| eprintln!("sound: {e}"), None).ok()
}
