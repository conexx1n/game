use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const NAMES: [&str; 8] = [
    "Эмили",
    "Сара",
    "Томас",
    "Ребекка",
    "Мэл",
    "Riverton Guard",
    "Лео",
    "Райан",
];
pub const LINES: [&str; 8] = [
    "Раненым нужна вода. Поможешь?",
    "У меня остались пациенты. Есть бинт?",
    "Нам нечем укрепить дверь. Найдёшь планку?",
    "Можно мне немного еды?",
    "Дай нам топливо, и я отзову патруль.",
    "Мы пропустим тебя за воду.",
    "За консервы дам тебе патроны. Идёт?",
    "Спорим, до дождя мы бы уже добрались домой?",
];
#[derive(Clone, Serialize, Deserialize)]
pub struct Story {
    pub flags: BTreeSet<String>,
    pub trust: [i16; 8],
    pub authority: i16,
    pub ryan_x: f32,
    pub ryan_y: f32,
    pub ryan_timer: f32,
    pub distortion: f32,
    pub next_glitch: f32,
    pub progress: u8,
}
impl Default for Story {
    fn default() -> Self {
        Self {
            flags: BTreeSet::new(),
            trust: [10, 0, 0, 0, 0, 0, 0, 0],
            authority: 0,
            ryan_x: -56.,
            ryan_y: 0.,
            ryan_timer: 0.,
            distortion: 0.,
            next_glitch: 18.,
            progress: 0,
        }
    }
}
impl Story {
    pub fn has(&self, f: &str) -> bool {
        self.flags.contains(f)
    }
    pub fn set(&mut self, f: &str) {
        self.flags.insert(f.into());
    }
    pub fn trust(&mut self, n: usize, v: i16) {
        self.trust[n] = (self.trust[n] + v).clamp(-100, 100)
    }
    pub fn lead(&mut self, v: i16) {
        self.authority = (self.authority + v).clamp(0, 100)
    }
    pub fn average(&self) -> f32 {
        self.trust[..4].iter().sum::<i16>() as f32 / 4.
    }
    pub fn ghost(&self) -> bool {
        self.has("flag_ryan_dead")
    }
    pub fn ending(&self, stage: u8) -> &'static str {
        if stage == 4 {
            "Заражение"
        } else if self.has("flag_ryan_truth_seen")
            && self.has("flag_cctv_saved")
            && self.has("flag_publish_chosen")
        {
            "Правда"
        } else if self.has("flag_protocol_f_found") && self.authority >= 60 {
            "Жертва"
        } else if self.has("flag_flash_taken") && self.trust[0] >= 60 && stage <= 2 {
            "Выход"
        } else {
            "Одиночка"
        }
    }
}
