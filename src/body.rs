use crate::items::Item::{self, *};
use serde::{Deserialize, Serialize};
pub const PARTS: [&str; 8] = [
    "Голова",
    "Тело",
    "Живот",
    "Левая рука",
    "Правая рука",
    "Левая нога",
    "Правая нога",
    "Ступни",
];
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Zone {
    pub hp: f32,
    pub bleed: u8,
    pub fracture: bool,
    pub splint: f32,
    pub dirty: bool,
    pub infection: f32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Body {
    pub parts: [Zone; 8],
    pub energy: f32,
    pub food: f32,
    pub water: f32,
    pub pain: f32,
    pub relief: f32,
    pub stage: u8,
    pub incubation: f32,
    pub weak: f32,
    pub blackout: f32,
}
impl Default for Body {
    fn default() -> Self {
        Self {
            parts: [Zone {
                hp: 100.,
                bleed: 0,
                fracture: false,
                splint: 0.,
                dirty: false,
                infection: 0.,
            }; 8],
            energy: 100.,
            food: 86.,
            water: 78.,
            pain: 0.,
            relief: 0.,
            stage: 0,
            incubation: 0.,
            weak: 0.,
            blackout: 0.,
        }
    }
}
impl Body {
    pub fn dead(&self) -> bool {
        self.parts[0].hp <= 0. || self.parts[1].hp <= 0.
    }
    pub fn pain(&self) -> f32 {
        if self.relief > 0. {
            0.
        } else {
            self.pain
        }
    }
    pub fn head(&self) -> u8 {
        match self.parts[0].hp as u8 {
            60.. => 0,
            40..=59 => 1,
            20..=39 => 2,
            _ => 3,
        }
    }
    pub fn mobility(&self) -> f32 {
        self.parts[5..]
            .iter()
            .map(|z| {
                if z.fracture {
                    0.33
                } else if z.splint > 0. {
                    0.62
                } else {
                    0.42 + z.hp * 0.0058
                }
            })
            .fold(1., f32::min)
    }
    pub fn arm(&self, index: usize) -> f32 {
        let z = self.parts[index];
        0.35 + z.hp * 0.0065 - if z.fracture { 0.23 } else { 0. }
    }
    pub fn hurt(&mut self, p: usize, d: f32, bite: bool, roll: u32) {
        let z = &mut self.parts[p];
        z.hp = (z.hp - d).max(0.);
        self.pain = (self.pain + d).min(100.);
        if d >= 30. || bite || roll % 4 == 0 {
            z.bleed = z.bleed.max(if d >= 34. { 2 } else { 1 })
        }
        if p >= 3 && d >= 20. && roll % 3 == 0 {
            z.fracture = true;
            z.splint = 0.
        }
        if bite || roll % 5 == 0 {
            z.dirty = true
        }
        if bite && self.stage == 0 && roll % 3 != 0 {
            self.stage = 1;
            self.incubation = 0.
        }
        if p <= 1 && z.hp < 24. && roll % 2 == 0 {
            self.blackout = 2.
        }
    }
    pub fn tick(&mut self, dt: f32, rest: bool, load: f32) {
        let mut loss = 0.;
        for z in &mut self.parts {
            loss += z.bleed as f32 * 0.34;
            if z.dirty {
                z.infection += dt;
                if z.infection > 45. {
                    z.hp = (z.hp - dt * 0.14).max(0.);
                    loss += 0.06
                }
            }
            if z.splint > 0. {
                z.splint = (z.splint - dt).max(0.);
                if z.splint == 0. {
                    z.hp = (z.hp + 24.).min(100.)
                }
            }
        }
        self.food = (self.food - dt * 0.038).max(0.);
        self.water = (self.water - dt * 0.065).max(0.);
        let hungry = self.food < 12. || self.water < 12.;
        if self.water == 0. || self.food == 0. {
            loss += 0.18
        }
        if self.stage > 0 && self.stage < 4 {
            self.incubation += dt;
            if self.incubation >= 180. {
                self.stage += 1;
                self.incubation = 0.
            }
        }
        if self.stage == 4 {
            loss += 2.
        }
        self.parts[1].hp = (self.parts[1].hp - loss * dt).max(0.);
        self.relief = (self.relief - dt).max(0.);
        self.blackout = (self.blackout - dt).max(0.);
        self.weak = (self.weak - dt).max(0.);
        self.pain = (self.pain - dt * 0.85).max(0.);
        let cap = (100.
            - (100. - self.parts[2].hp) * 0.48
            - self.stage as f32 * 6.
            - if hungry { 20. } else { 0. })
        .max(15.);
        if rest {
            self.energy += dt * 15. * (0.35 + self.parts[1].hp * 0.0065)
                / (1. + load + self.pain() * 0.01 + if self.weak > 0. { 0.6 } else { 0. })
        }
        self.energy = self.energy.clamp(0., cap)
    }
    pub fn duration(&self, i: Item, p: usize, safe: bool) -> Result<f32, &'static str> {
        let z = self.parts[p];
        if matches!(i, Serum | Protocol | Surgery) && !safe {
            return Err("Нужно укрытие");
        }
        match i {
            Bandage if z.bleed < 2 && (z.bleed > 0 || z.hp < 100.) => Ok(2.),
            Patch if z.hp >= 65. && z.hp < 100. && z.bleed == 0 => Ok(1.),
            Splint if z.fracture => Ok(3.),
            Kit if z.hp < 100. || z.bleed > 0 => Ok(4.),
            Tourniquet if z.bleed == 2 => Ok(1.4),
            Pills if self.pain() > 0. => Ok(0.8),
            Antiseptic if z.dirty => Ok(1.6),
            Surgery if z.hp < 45. || z.fracture => Ok(5.),
            Serum if (1..=2).contains(&self.stage) && self.parts.iter().all(|z| !z.dirty) => Ok(4.),
            Serum if self.stage == 1 || self.stage == 2 => {
                Err("Сначала обработайте загрязнённые раны")
            }
            Protocol if (1..=3).contains(&self.stage) => Ok(5.),
            _ => Err("Не подходит для этой травмы или стадии"),
        }
    }
    pub fn apply(&mut self, i: Item, p: usize) {
        let z = &mut self.parts[p];
        let heal = match i {
            Bandage => {
                z.bleed = 0;
                22.
            }
            Patch => 10.,
            Splint => {
                z.fracture = false;
                z.splint = 35.;
                0.
            }
            Kit => {
                z.bleed = 0;
                45.
            }
            Tourniquet => {
                z.bleed = 0;
                0.
            }
            Pills => {
                self.relief = 60.;
                0.
            }
            Antiseptic => {
                z.dirty = false;
                z.infection = 0.;
                0.
            }
            Surgery => {
                z.fracture = false;
                z.splint = 0.;
                z.bleed = 0;
                z.dirty = false;
                z.infection = 0.;
                70.
            }
            Serum | Protocol => {
                if i == Serum && self.stage == 2 {
                    self.weak = 120.
                }
                self.stage = 0;
                self.incubation = 0.;
                0.
            }
            _ => 0.,
        };
        z.hp = (z.hp + heal).min(100.)
    }
}
