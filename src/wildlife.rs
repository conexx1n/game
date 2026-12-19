use crate::{
    items::Item,
    sim::Game,
    world::{Species::*, *},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Beast {
    Deer,
    Dog,
    Wolf,
    Boar,
    Rat,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Fore,
    Hind,
    Head,
}
#[derive(Clone)]
pub struct Fragment {
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub age: f32,
    pub part: Part,
    pub area: u8,
    dx: f32,
    dz: f32,
    vy: f32,
}
impl Fragment {
    pub fn advance(&mut self, dt: f32) {
        self.age += dt;
        if self.y <= 0. {
            return;
        }
        self.vy -= 410. * dt;
        self.y = (self.y + self.vy * dt).max(0.);
        self.x += self.dx * dt;
        self.z += self.dz * dt;
    }
}
impl Enemy {
    pub fn beast(&self) -> Option<Beast> {
        match self.kind {
            Deer => Some(Beast::Deer),
            Dog => Some(Beast::Dog),
            Wolf => Some(Beast::Wolf),
            Boar => Some(Beast::Boar),
            Rat => Some(Beast::Rat),
            _ => None,
        }
    }
    pub fn timid(&self) -> bool {
        !self.infected && matches!(self.kind, Deer | Rat)
    }
    pub fn nocturnal(&self) -> bool {
        self.infected || self.beast().is_none() && !self.human()
    }
    pub fn crawling(&self) -> bool {
        self.kind == Crawler || self.missing & 2 != 0
    }
    pub fn dismember(
        &mut self,
        weapon: Item,
        range: f32,
        zone: u8,
        roll: u32,
        dir: (f32, f32),
        area: u8,
    ) -> Option<Fragment> {
        if self.human() || self.kind == Hospital {
            return None;
        }
        let chance = match weapon {
            Item::Shotgun => 73,
            Item::Rifle | Item::Revolver => 49,
            _ => 14,
        } + if range < 85. { 20 } else { 0 };
        if roll % 100 >= chance {
            return None;
        }
        let (bit, part, height) = match zone {
            1 => (4, Part::Head, 36.),
            3 => (2, Part::Hind, 9.),
            _ => (1, Part::Fore, 23.),
        };
        if self.missing & bit != 0
            || bit == 1 && self.kind == Armless
            || bit == 2 && self.kind == Crawler
        {
            return None;
        }
        self.missing |= bit;
        if part == Part::Head {
            self.hp = 0.;
        }
        Some(Fragment {
            x: self.x,
            z: self.depth,
            y: height,
            age: 0.,
            part,
            area,
            dx: dir.0 * 78.,
            dz: dir.1 * 78.,
            vy: 67.,
        })
    }
}
impl Game {
    pub fn wildlife(&mut self, crowd: u8) {
        if self.life.fauna {
            return;
        }
        let es = if self.travel.id == 0 {
            &mut self.enemies
        } else if let Some(a) = self.travel.areas.get_mut(&0) {
            &mut a.enemies
        } else {
            return;
        };
        self.life.fauna = true;
        for row in 1..30 {
            for j in 0..(crowd as usize + 2) / 3 {
                let kind = [Dog, Rat, Boar, Wolf, Deer][(row - 1 + 2 * j) % 5];
                let mut e = crate::survival::spawn(
                    if j == 0 {
                        315.
                    } else {
                        760. + ((row * 3 + j * 7) % 11) as f32 * 410.
                    },
                    -BLOCK * row as f32 - 74.,
                    kind,
                );
                e.infected = (row + j) % 2 == 0;
                e.hostile = e.infected;
                es.push(e);
            }
        }
    }
}
