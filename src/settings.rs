use crate::{controls::Session, runtime::*};
use serde::{Deserialize, Serialize};
use KeyCode::*;
pub const TABS: [&str; 4] = ["Управление", "Звук", "Графика", "Мир"];
const DEFAULTS: [KeyCode; 24] = [
    KeyW,
    KeyS,
    KeyA,
    KeyD,
    ShiftLeft,
    ControlLeft,
    Space,
    KeyF,
    KeyE,
    KeyP,
    KeyH,
    KeyC,
    KeyR,
    KeyJ,
    KeyK,
    KeyL,
    KeyB,
    KeyZ,
    KeyT,
    KeyG,
    KeyQ,
    KeyX,
    KeyV,
    KeyI,
];
const NAMES: [&str; 24] = [
    "Вперёд",
    "Назад",
    "Влево",
    "Вправо",
    "Красться",
    "Бег",
    "Прыжок",
    "Действие",
    "Рюкзак",
    "Навыки",
    "Тело",
    "Крафт",
    "Затвор",
    "Удар",
    "Тяжёлый",
    "Фонарь",
    "Радио",
    "Сон",
    "Райан",
    "Бросок",
    "Повтор",
    "Отмена",
    "Прицел",
    "Сумка",
];
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub keys: [KeyCode; 24],
    #[serde(default)]pub turn_rate:u8,
    #[serde(skip_serializing)]pub sensitivity:u8,
    pub levels: [u8; 4],
    pub shadows: bool,
    pub light: bool,
    pub filter: bool,
    pub density: u8,
    pub crowd: u8,
    pub particles: u8,
    pub rain: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            keys: DEFAULTS,
            sensitivity:5,turn_rate:50,
            levels: [6, 8, 5, 6],
            shadows: true,
            light: true,
            filter: true,
            density: 5,
            crowd: 5,
            particles: 7,
            rain: true,
        }
    }
}
impl Config {
    pub fn load() -> Self {
        let mut c: Self = std::fs::read("saves/options.json")
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        c.turn_rate=if c.turn_rate==0{c.sensitivity.min(10).max(1)*10}else{c.turn_rate.min(100)};
        for v in c.levels.iter_mut().chain([
            &mut c.sensitivity,
            &mut c.density,
            &mut c.crowd,
            &mut c.particles,
        ]) {
            *v = (*v).min(10)
        }
        c
    }
    pub fn translate(&self, k: KeyCode) -> KeyCode {
        self.keys
            .iter()
            .position(|&a| a == k)
            .map(|i| DEFAULTS[i])
            .unwrap_or(if DEFAULTS.contains(&k) { F24 } else { k })
    }
    pub fn label(&self, tab: usize, i: usize) -> (String, String) {
        let pct = |v: u8| format!("{}%", v as u16 * 10);
        let on = |v| {
            if v {
                "Вкл".to_string()
            } else {
                "Выкл".to_string()
            }
        };
        match tab {
            0 if i < 24 => (
                NAMES[i].into(),
                format!("{:?}", self.keys[i]).replace("Key", ""),
            ),
            0 => ("Чувствительность".into(), format!("{}%",self.turn_rate)),
            1 => (
                ["Общая громкость", "Эффекты", "Окружение", "Интерфейс"][i].into(),
                pct(self.levels[i]),
            ),
            2 => (
                ["Тени", "Свет", "Фильтр"][i].into(),
                on([self.shadows, self.light, self.filter][i]),
            ),
            _ if i == 3 => ("Дождь".into(), on(self.rain)),
            _ => (
                ["Находки", "Патрули", "Частицы"][i].into(),
                pct([self.density, self.crowd, self.particles][i]),
            ),
        }
    }
}
pub fn count(tab: usize) -> usize {
    [25, 4, 3, 4][tab]
}
pub fn rect(tab: usize, k: usize) -> (f32, f32, f32) {
    if k < 4 {
        return (184. + k as f32 * 228., 170., 217.);
    }
    let i = k - 4;
    if tab == 0 && i < 24 {
        (
            185. + (i / 8) as f32 * 305.,
            217. + (i % 8) as f32 * 40.,
            293.,
        )
    } else if tab == 0 {
        (185., 547., 902.)
    } else {
        (185., 244. + i as f32 * 68., 902.)
    }
}
pub fn hit(tab: usize, p: Vec2) -> Option<usize> {
    (0..4 + count(tab)).find(|&k| {
        let (x, y, w) = rect(tab, k);
        p.x >= x && p.x < x + w && (p.y - y).abs() < 18.
    })
}
impl Session {
    fn persist(&mut self) {
        self.weather = self.cfg.rain;
        self.effects = self.cfg.filter;
        self.volume = self.cfg.levels[0] as f32 / 10.;
        if std::fs::create_dir_all("saves")
            .and_then(|_| {
                std::fs::write("saves/options.json", serde_json::to_vec(&self.cfg).unwrap())
            })
            .is_err()
        {
            self.g.tell("Настройки не записаны");
        }
    }
    pub fn bind(&mut self, i: usize, k: KeyCode) {
        self.binding = None;
        if k == Escape {
            return;
        }
        if matches!(
            k,
            Enter
                | F1
                | F5
                | F9
                | F24
                | Digit1
                | Digit2
                | Digit3
                | ArrowLeft
                | ArrowRight
                | ArrowDown
                | ArrowUp
                | Tab
        ) {
            self.g.tell("Эта клавиша зарезервирована");
            return;
        }
        if let Some(j) = self.cfg.keys.iter().position(|&v| v == k) {
            self.cfg.keys.swap(i, j)
        } else {
            self.cfg.keys[i] = k;
        }
        self.persist();
    }
    pub fn configure(&mut self, k: &ButtonInput<KeyCode>) {
        let key = |a| k.just_pressed(a);
        let dx = key(ArrowRight) as i32 - key(ArrowLeft) as i32;
        let dy = key(ArrowDown) as i32 - key(ArrowUp) as i32;
        let select = key(Enter) || key(Space);
        if key(Tab) {
            self.tab = (self.tab + 1) % 4;
            self.row = self.tab;
            return;
        }
        self.row = (self.row as i32 + dy).rem_euclid(4 + count(self.tab) as i32) as usize;
        if self.row < 4 {
            if dx != 0 || select {
                self.tab = (self.row as i32 + dx).rem_euclid(4) as usize;
                self.row = self.tab;
            }
            return;
        }
        if dx == 0 && !select {
            return;
        }
        let i = self.row - 4;
        let (x, _, w) = rect(self.tab, self.row);
        let delta = if dx != 0 {
            dx
        } else if self.pointer.is_some_and(|p| p.x < x + w * 0.5) {
            -1
        } else {
            1
        };
        let adjust = |n: &mut u8| *n = (*n as i32 + delta).clamp(0, 10) as u8;
        let c = &mut self.cfg;
        match self.tab {
            0 if i < 24 => {
                if select {
                    self.binding = Some(i)
                }
                return;
            }
            0 => c.turn_rate=(c.turn_rate as i32+delta).clamp(1,100)as u8,
            1 => adjust(&mut c.levels[i]),
            2 => match i {
                0 => c.shadows = !c.shadows,
                1 => c.light = !c.light,
                _ => c.filter = !c.filter,
            },
            _ => match i {
                0 => adjust(&mut c.density),
                1 => adjust(&mut c.crowd),
                2 => adjust(&mut c.particles),
                _ => c.rain = !c.rain,
            },
        }
        self.persist();
    }
}
