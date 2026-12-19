use crate::controls::{Page, Session};
use rodio::{buffer::SamplesBuffer, OutputStream, OutputStreamHandle, Sink, Source};
use std::{fs, path::Path};
const NAMES: [&str; 15] = [
    "rain", "step", "shot", "reload", "menu", "breath", "memory", "knife", "impact", "heart",
    "static", "nocturne", "fall", "wood", "metal",
];
type Clip = rodio::source::Buffered<SamplesBuffer<f32>>;
// RIFF PCM16. Skip metadata chunks from audio editors.
fn load(path: &Path) -> Option<Clip> {
    let bytes = fs::read(path).ok()?;
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut chunks = bytes.get(12..)?;
    let mut fmt = None;
    while chunks.len() >= 8 {
        let size = u32::from_le_bytes(chunks[4..8].try_into().ok()?) as usize;
        let data = chunks.get(8..8 + size)?;
        match &chunks[..4] {
            b"fmt " if size >= 16 => {
                let channels = u16::from_le_bytes([data[2], data[3]]);
                let rate = u32::from_le_bytes(data[4..8].try_into().ok()?);
                if data[..2] != [1, 0]
                    || data[14..16] != [16, 0]
                    || !(1..=2).contains(&channels)
                    || !(8000..=192000).contains(&rate)
                {
                    return None;
                }
                fmt = Some((channels, rate));
            }
            b"data" => {
                let (channels, rate) = fmt?;
                if size == 0 || size % (2 * channels as usize) != 0 {
                    return None;
                }
                let samples = data
                    .chunks_exact(2)
                    .map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.)
                    .collect::<Vec<_>>();
                return Some(SamplesBuffer::new(channels, rate, samples).buffered());
            }
            _ => {}
        }
        chunks = chunks.get(8 + size + size % 2..)?;
    }
    None
}
pub struct Mixer {
    device: Option<(OutputStream, OutputStreamHandle)>,
    clips: Vec<Vec<Clip>>,
    next: [usize; 15],
    timers: [f32; 3],
    dying: bool,
    track: Option<usize>,
    music: Option<Sink>,
}
impl Mixer {
    pub fn new() -> Self {
        let mut root = std::path::PathBuf::from("assets/sounds");
        if !root.is_dir() {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(game) = exe.ancestors().nth(3) {
                    root = game.join("assets/sounds");
                }
            }
        }
        let clips = NAMES
            .iter()
            .map(|name| {
                (1..=3)
                    .filter_map(|v| load(&root.join(format!("{name}_{v}.wav"))))
                    .collect()
            })
            .collect();
        Self {
            device: OutputStream::try_default().ok(),
            clips,
            next: [0; 15],
            timers: [0.; 3],
            dying: false,
            track: None,
            music: None,
        }
    }
    fn play(&mut self, id: usize, gain: f32) {
        if gain <= 0. {
            return;
        }
        let Some((_, handle)) = &self.device else {
            return;
        };
        let Some(bank) = self.clips.get(id).filter(|v| !v.is_empty()) else {
            return;
        };
        let n = &mut self.next[id];
        let clip = bank[*n % bank.len()].clone();
        *n += 1;
        let _ = handle.play_raw(clip.amplify(gain));
    }
    pub fn tick(&mut self, s: &mut Session, dt: f32, ui: bool) {
        let vol = |ch: usize| s.volume * s.cfg.levels[ch] as f32 / 10.;
        let l = &s.g.life;
        let fx = std::mem::take(&mut s.g.sound);
        for t in &mut self.timers {
            *t -= dt;
        }
        if s.page == Page::Death && !self.dying {
            self.play(12, vol(1));
        }
        self.dying = s.page == Page::Death;
        if (ui || fx == 4) && !self.dying && self.timers[2] <= 0. {
            self.play(4, vol(3));
            self.timers[2] = 0.1;
        }
        if fx != 0 && fx != 4 {
            self.play(fx, vol(1) * if fx == 1 { 1. - l.panic * 0.008 } else { 1. });
        }
        if self.timers[0] <= 0. {
            self.timers[0] = 4.68;
            if s.weather {
                self.play(
                    0,
                    vol(2)
                        * if !s.playing || s.g.travel.id == 0 {
                            1.
                        } else {
                            0.2
                        },
                );
            }
        }
        if s.playing && !self.dying && l.panic > 25. && self.timers[1] <= 0. {
            self.play(9, vol(1) * l.panic / 90.);
            self.timers[1] = 1.2 - l.panic * 0.007;
        }
        let radio = s.playing && !self.dying && l.radio;
        let tune = radio && l.channel() == 2 && l.night();
        let desired = if !s.playing || tune {
            Some(11)
        } else if radio {
            Some(10)
        } else {
            None
        };
        if self.track != desired {
            self.music = None;
            self.track = desired;
            if let (Some((_, h)), Some(clip)) =
                (&self.device, desired.and_then(|n| self.clips[n].first()))
            {
                if let Ok(sink) = Sink::try_new(h) {
                    sink.set_volume(0.);
                    sink.append(clip.clone().repeat_infinite());
                    self.music = Some(sink);
                }
            }
        }
        if let Some(m) = &self.music {
            let gain = vol(2)
                * if !s.playing {
                    0.62
                } else if tune || l.channel() == 3 {
                    1.
                } else {
                    0.18
                };
            m.set_volume(m.volume() + (gain - m.volume()) * (1. - (-dt * 8.).exp()));
        }
    }
}
#[test]
fn audio_assets() {
    for name in NAMES {
        let clip = load(Path::new(&format!("assets/sounds/{name}_1.wav"))).unwrap();
        assert_eq!(clip.channels(), 2);
        assert!(clip.total_duration().unwrap().as_secs_f32() > 0.1);
        assert!(clip.into_iter().all(|v| v.abs() < 0.4));
    }
}
