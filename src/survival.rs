use crate::{
    items::{Item::*, RECIPES},
    sim::Game,
    world::{Species::*, *},
};
use serde::{Deserialize, Serialize};
#[derive(Default, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub enum Feature {
    #[default]
    Plain,
    Corpse,
    Note(usize),
    Tap,
    Barrel,
    Garden,
    Scrap,
    Stick,
    Trade,
    Rescue(bool),
    Trap,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Life {
    pub temp: f32,
    pub wet: f32,
    pub panic: f32,
    pub awake: f32,
    pub dependence: f32,
    pub time: f32,
    pub rain: bool,
    pub radio: bool,
    pub freq: f32,
    pub recipes: u16,
    pub swing: u8,
    pub grab: f32,
    pub damage: [f32; 9],
    pub investigate: [Option<(f32, f32, f32)>; 8],
    pub toxin: Vec<(u8, f32, f32, f32)>,
    pub crops: Option<f32>,
    pub water: f32,
    pub event: u32,
    pub patrol: f32,
    pub jitter: f32,
    pub spoiled: bool,
    pub pulse: f32,
    pub seeded: bool,
    pub fauna: bool,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            temp: 37.,
            wet: 0.,
            panic: 0.,
            awake: 0.,
            dependence: 0.,
            time: 0.,
            rain: true,
            radio: false,
            freq: 91.2,
            recipes: 1,
            swing: 0,
            grab: 0.,
            damage: [0.; 9],
            investigate: [None; 8],
            toxin: vec![],
            crops: None,
            water: 0.,
            event: 0,
            patrol: 0.,
            jitter: 0.,
            spoiled: false,
            pulse: 0.,
            seeded: false,
            fauna: false,
        }
    }
}
impl Life {
    pub fn day(&self) -> u32 {
        1 + (self.time / 600.) as u32
    }
    pub fn night(&self) -> bool {
        self.darkness() > 0.55
    }
    pub fn hour(&self) -> f32 {
        (6. + self.time / 25.) % 24.
    }
    pub fn darkness(&self) -> f32 {
        let k = (((self.hour() - 12.).abs() - 5.) / 3.).clamp(0., 1.);
        k * k * (3. - 2. * k)
    }
    pub fn hallucinating(&self, rank: u8) -> bool {
        self.awake > 650. + rank as f32 * 140. || self.dependence > 2.4
    }
    pub fn channel(&self) -> usize {
        [91.2, 97.6, 104.3]
            .iter()
            .position(|&f| (self.freq - f).abs() < 0.32)
            .unwrap_or(3)
    }
}
fn point(x: f32, z: f32, title: &str, feature: Feature) -> Object {
    let mut o = Object::new(x, Kind::Switch, title).at(z);
    o.feature = feature;
    o
}
impl Game {
    pub fn populate(&mut self, density: u8, crowd: u8) {
        if self.life.seeded {
            return;
        }
        self.wildlife(crowd);
        self.life.seeded = true;
        let (os, es) = if self.travel.id == 0 {
            (&mut self.objects, &mut self.enemies)
        } else if let Some(a) = self.travel.areas.get_mut(&0) {
            (&mut a.objects, &mut a.enemies)
        } else {
            return;
        };
        os.extend([
            point(-122., 12., "Водопровод", Feature::Tap),
            point(185., 45., "Сбор дождевой воды", Feature::Barrel),
            point(308., -61., "Огород на крыше • уход", Feature::Garden),
            point(-185., -798., "Обмен • 2 ткани за воду", Feature::Trade),
        ]);
        for r in 0..30 {
            let z = -(r as f32) * BLOCK;
            let idx = 1 + r % 7;
            os.push(point(
                120.,
                z - 26.,
                &format!("Записка • {}", RECIPES[idx].out.name()),
                Feature::Note(idx),
            ));
            for j in 0..density as usize {
                let x = if j == 0 {
                    -205.
                } else {
                    ((j * 5 + r * 3) % 12) as f32 * ALLEY + 86.
                };
                let i = [Wood, Cloth, Herbs, Tape, Cigarette][(r + j) % 5];
                let mut o = Object::drop(x, i, 1).at(z + if j % 2 == 0 { 79. } else { -49. });
                o.feature = if i == Wood {
                    Feature::Stick
                } else {
                    Feature::Scrap
                };
                o.title = if i == Wood {
                    "Подобрать палку".into()
                } else {
                    format!("Находка • {}", i.name())
                };
                os.push(o);
            }
            if r >= 2 {
                for j in 0..crowd as usize {
                    let x = if j == 0 {
                        320.
                    } else {
                        750. + ((r * 13 + j * 5) % 14) as f32 * 340.
                    };
                    let kind = match j {
                        0 if r % 3 == 0 => Deer,
                        0 => Armless,
                        1 => Looter,
                        2 if r >= 22 => Frozen,
                        2 if (17..22).contains(&r) => Toxic,
                        2 => Crawler,
                        3 => Guard,
                        _ => Walker,
                    };
                    es.push(spawn(x, z + 23., kind));
                }
            }
        }
        self.clear_spawns();
    }
    pub fn special(&mut self, n: usize) -> bool {
        use Feature::*;
        let f = self.objects[n].feature;
        match f {
            Plain | Corpse | Scrap | Stick => return false,
            Note(i) if i < RECIPES.len() => {
                self.life.recipes |= 1 << i;
                self.tell(format!("Изучено: {}", RECIPES[i].out.name()));
                self.objects.remove(n);
            }
            Tap | Barrel => {
                if f == Tap && self.life.day() >= 14 {
                    self.tell("Водопровод пересох");
                } else if f == Barrel && self.life.water < 1. {
                    self.tell("В бочке мало воды");
                } else if self.bag.add(Water, 1, self.cap) {
                    if f == Barrel {
                        self.life.water -= 1.;
                    }
                    self.tell("Вода +1");
                } else {
                    self.tell("Рюкзак полон");
                }
            }
            Garden => {
                if let Some(t) = self.life.crops {
                    if t > self.life.time {
                        self.tell(format!("Урожай через {:.0} ч", (t - self.life.time) / 25.));
                    } else if self.bag.add(Greens, 2, self.cap) {
                        self.life.crops = None;
                        self.tell("Урожай с крыши: овощи ×2");
                    } else {
                        self.tell("Рюкзак полон");
                    }
                } else if self.bag.take(Water, 1) {
                    self.life.crops = Some(self.life.time + 600. - 100. * self.skills[7] as f32);
                    self.tell("Грядки политы");
                } else {
                    self.tell("Нужна вода");
                }
            }
            Trade => {
                let mut b = self.bag.clone();
                if b.take(Cloth, 2) && b.add(Water, 1, self.cap) {
                    self.bag = b;
                    self.tell("Обмен: вода +1");
                } else {
                    self.tell("Нужны две ткани и место");
                }
            }
            Rescue(trap) => {
                let o = self.objects.remove(n);
                if trap {
                    self.enemies.push(spawn(o.x + 90., o.depth, Looter));
                    self.tell("Засада! Сигнал был поддельным");
                } else {
                    self.xp += 100;
                    self.story.lead(5);
                    self.objects.push(Object::drop(o.x, Kit, 1).at(o.depth));
                    self.tell("Выживший спасён • +100 опыта");
                }
            }
            Trap => {
                self.objects.remove(n);
                self.tell("Ловушка обезврежена");
            }
            _ => {}
        }
        self.clean();
        true
    }
    pub fn rest(&mut self) {
        if !self.safe() || self.job.is_some() {
            self.tell("Спать можно только в безопасности");
            return;
        }
        self.life.time += 200.;
        self.life.awake = 0.;
        self.life.wet = 0.;
        self.life.temp = 37.;
        self.life.panic = 0.;
        self.life.dependence = (self.life.dependence - 1.).max(0.);
        self.body.food = (self.body.food - 12.).max(0.);
        self.body.water = (self.body.water - 15.).max(0.);
        self.tell("Восемь часов сна • голод и жажда выросли");
    }
    pub fn survive(&mut self, dt: f32) {
        let safe = self.safe();
        let covered = self.hidden || self.travel.id != 0 || self.depth - street(self.depth) < -105.;
        let threats = self
            .enemies
            .iter()
            .filter(|e| e.hp > 0. && e.hostile && (e.x - self.x).hypot(e.depth - self.depth) < 112.)
            .count();
        let l = &mut self.life;
        l.time += dt;
        l.awake += dt;
        l.grab -= dt;
        l.dependence = (l.dependence - dt / 500.).max(0.);
        if l.rain {
            l.water = (l.water + dt / 60.).min(6.);
        }
        l.wet = (l.wet
            + dt * if covered {
                -1.8
            } else if l.rain {
                0.72
            } else {
                -0.45
            })
        .clamp(0., 100.);
        let cold = !covered && l.wet > 40.;
        l.temp = (l.temp
            + dt * if cold {
                -0.035 * l.wet / 100. * (1. - self.skills[10] as f32 * 0.2)
            } else {
                0.052
            })
        .clamp(26., 37.);
        if l.temp < 32. {
            self.body.parts[1].hp -= dt * (32. - l.temp);
        }
        let darkness = (self.travel.id == 1 || l.night() || l.day() >= 14 && self.travel.id != 0)
            && !self.torch;
        let afraid = darkness && !self.story.ghost();
        // Ryan counts breaths in the dark; with a light, he can steady Alex instead.
        let previous = l.pulse;
        l.pulse = if afraid {
            (l.pulse + dt).min(30.)
        } else {
            (l.pulse - 3. * dt).max(0.)
        };
        let warning = previous < 5. && l.pulse >= 5.;
        let stress = if threats >= 2 {
            if self.torch && !self.story.ghost() {
                12.
            } else {
                16.
            }
        } else if afraid {
            1.2
        } else {
            0.
        };
        l.panic = (l.panic
            + dt * if stress > 0. {
                stress * (1. - 0.2 * self.skills[8] as f32)
            } else {
                -(if safe { 9. } else { 1. }) * (1. + 0.3 * self.skills[11] as f32)
            })
        .clamp(0., 100.);
        l.jitter -= dt;
        if l.hallucinating(self.skills[14]) && l.jitter <= 0. {
            l.jitter = 9.;
            self.sound = 1;
        }
        l.toxin.retain(|v| v.3 > l.time);
        if l.toxin
            .iter()
            .any(|&(id, x, z, _)| id == self.travel.id && (x - self.x).hypot(z - self.depth) < 26.)
        {
            self.body.parts[1].hp -= dt * 3.;
        }
        if l.day() >= 14 && self.travel.id >= 2 && matches!((self.travel.id - 2) % 5, 0 | 4) {
            for o in &mut self.objects {
                if o.kind == Kind::Loot {
                    o.items
                        .0
                        .retain(|(i, _)| !matches!(i, Can | Snack | Greens | Meat));
                }
            }
        }
        if l.day() >= 14 && !l.spoiled {
            l.spoiled = true;
            self.tell("Сеть погасла • водопровод пересох • продукты испортились");
        } else if warning {
            self.tell("Райан: Раз, два… Алекс, включи фонарь. Я боюсь темноты.");
        }
    }
    pub fn broadcast(&self) -> String {
        let l = &self.life;
        match l.channel() {
            0 => {
                if (l.time as u32 / 4) % 2 == 0 {
                    "Помогите… у рынка. X 340, Z −800"
                } else {
                    "Мы у машины… кто-нибудь слышит?"
                }
            }
            1 => "Бартер у рынка • X −185, Z −798",
            2 if l.night() => "Полночь FM • ночной джаз",
            2 => "Полночь FM • эфир с наступлением темноты",
            _ => "… ш-ш-ш …",
        }
        .into()
    }
    pub fn tune(&mut self, dt: f32, d: i32, accept: bool) {
        self.life.freq = (self.life.freq + d as f32 * dt * 2.4).clamp(88., 108.);
        if !accept {
            return;
        }
        if self.life.channel() == 0 && self.travel.id == 0 && self.life.event != self.life.day() {
            self.life.event = self.life.day();
            let trap = self.random() % 3 == 1;
            self.objects
                .push(point(340., -800., "Ответить на зов", Feature::Rescue(trap)));
            self.tell("Проверь сигнал: X 340, Z −800");
        } else {
            self.tell(self.broadcast());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rain_and_shelter() {
        let mut g = Game::default();
        g.depth = 0.;
        g.life.rain = true;
        g.hidden = false;
        for _ in 0..120 {
            g.survive(1.);
        }
        assert!(g.life.wet > 80. && g.life.temp < 37. && g.life.water > 1.9);
        g.hidden = true;
        for _ in 0..60 {
            g.survive(1.);
        }
        assert_eq!(g.life.wet, 0.);
        assert_eq!(g.life.temp, 37.);
    }
    #[test]
    fn distress_call_once_per_day() {
        let mut g = Game::default();
        let n = g.objects.len();
        g.life.freq = 91.2;
        g.tune(0., 0, true);
        g.tune(0., 0, true);
        assert_eq!(g.objects.len(), n + 1);
        assert!(matches!(g.objects[n].feature, Feature::Rescue(_)));
    }
    #[test]
    fn poison_respects_area_and_expiry() {
        let mut g = Game::default();
        let hp = g.body.parts[1].hp;
        g.life.toxin.push((1, g.x, g.depth, 2.));
        g.survive(0.5);
        assert_eq!(g.body.parts[1].hp, hp);
        g.life.toxin[0].0 = 0;
        g.survive(0.5);
        assert!(g.body.parts[1].hp < hp);
        g.survive(2.);
        assert!(g.life.toxin.is_empty());
    }
    #[test]
    fn corpse_keeps_loot() {
        let mut e = spawn(200., -800., Looter);
        e.haul.put(Water, 1);
        let o = e.corpse();
        assert!(matches!(o.feature, Feature::Corpse));
        assert_eq!(o.items.count(Water), 1);
        assert_eq!(e.haul.count(Water), 0);
        assert_eq!(o.depth, -800.);
    }
}
pub fn spawn(x: f32, z: f32, k: Species) -> Enemy {
    let mut e = Enemy::new(x, k);
    e.depth = z;
    e.home_z = z;
    e.target_z = z;
    e
}
