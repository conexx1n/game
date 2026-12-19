use crate::{items::Item::*, sim::Game, world::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const NAMES: [&str; 30] = [
    "Укрытие",
    "Рыночная улица",
    "Северная набережная",
    "Автовокзал",
    "Старые доки",
    "Мотель",
    "Школьный двор",
    "Пожарная часть",
    "Речной парк",
    "Железная дорога",
    "Мельница",
    "Площадь Свободы",
    "Кинотеатр",
    "Оранжерея",
    "Почтовая улица",
    "Карантин",
    "Старая церковь",
    "Станция связи",
    "Депо",
    "Западный рынок",
    "Склады",
    "Шоссе 24",
    "Электростанция",
    "Литейный цех",
    "Резервуар",
    "Пункт эвакуации",
    "Красная линия",
    "Тоннель",
    "Северный форт",
    "Окраина",
];
pub const SIGNS: [&str; 30] = [
    "DINER",
    "MARKET",
    "PIER",
    "BUS STOP",
    "DOCKS",
    "MOTEL",
    "SCHOOL",
    "FIRE DEPT",
    "PARK",
    "RAIL",
    "MILL",
    "PLAZA",
    "CINEMA",
    "GARDEN",
    "POST",
    "QUARANTINE",
    "CHAPEL",
    "RADIO",
    "DEPOT",
    "MARKET",
    "STORAGE",
    "ROUTE 24",
    "POWER",
    "STEEL",
    "WATER",
    "EVAC",
    "RED LINE",
    "TUNNEL",
    "FORT",
    "END",
];
pub const ROOMS: [&str; 5] = ["Закусочная", "Аптека", "Мастерская", "Участок", "Магазин"];
pub fn row(z: f32) -> usize {
    (-street(z) / BLOCK) as usize
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Area {
    pub objects: Vec<Object>,
    pub enemies: Vec<Enemy>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Travel {
    pub id: u8,
    pub areas: BTreeMap<u8, Area>,
    pub entrance: (f32, f32),
    pub explored: u32,
}
fn monster(x: f32, z: f32, k: Species) -> Enemy {
    let mut e = Enemy::new(x, k);
    e.depth = z;
    e.target_z = z;
    e.home_z = z;
    e
}
pub fn expand(v: &mut Vec<Object>) {
    for o in v.iter_mut().filter(|o| o.kind == Kind::Stash) {
        for i in [Compact, Pocket] {
            if o.items.count(i) == 0 {
                o.items.put(i, 1)
            }
        }
    }
    for r in 0..30 {
        let z = -(r as f32) * BLOCK;
        let u = if r == 0 {
            -305.
        } else {
            ((r * 5) % 12) as f32 * ALLEY + 211.
        };
        v.push(Object::new(u, Kind::Portal(1), "Спуститься в коллектор").at(z + 49.));
        let id = 2 + r as u8;
        let x = if r == 0 {
            -ALLEY + 211.
        } else {
            ((r * 7 + 1) % 13) as f32 * ALLEY + 211.
        };
        v.push(Object::new(x, Kind::Portal(id), &format!("Войти • {}", ROOMS[r % 5])).at(z - 138.));
        if r >= 3 {
            for k in 0..5 {
                let x = ((r * 3 + k * 5) % 14) as f32 * ALLEY + 110.;
                let i = [
                    Water, Can, Shell, Cloth, Round, Cartridge, Bandage, Antiseptic, Tool, Knife,
                ][(r + k * 3) % 10];
                v.push(
                    Object::drop(
                        x,
                        i,
                        if matches!(i, Shell | Cartridge | Round) {
                            6
                        } else {
                            1
                        },
                    )
                    .at(z + if k % 2 == 0 { 85. } else { -80. }),
                )
            }
            if r % 3 == 0 {
                v.push(Object::new(-145., Kind::Checkpoint, "Полевой лагерь").at(z - 60.))
            }
            if r % 4 == 1 {
                v.push(Object::new(1170., Kind::Bench, "Верстак").at(z + 68.))
            }
        }
    }
}
pub fn patrols() -> Vec<Enemy> {
    let mut out = Vec::new();
    for r in 3..30 {
        for j in 0..5 {
            let x = 720. + ((r * 7 + j * 3) % 15) as f32 * 347.;
            out.push(monster(
                x,
                -(r as f32) * BLOCK + if j % 2 == 0 { 80. } else { -60. },
                [
                    Species::Walker,
                    Species::Runner,
                    Species::Crawler,
                    Species::Listener,
                    Species::Looter,
                    Species::Heavy,
                ][(r + j) % 6],
            ))
        }
    }
    out
}
fn create(id: u8, surface: &[Object]) -> Area {
    let mut a = Area::default();
    if id == 1 {
        for o in surface.iter().filter(|o| o.kind == Kind::Portal(1)) {
            a.objects
                .push(Object::new(o.x, Kind::Portal(0), "Лестница • на улицу").at(o.depth))
        }
        for r in 0..30 {
            let z = -(r as f32) * BLOCK;
            for k in 0..4 {
                let x = ((r + k * 3) % 13) as f32 * ALLEY;
                let item = [Bottle, Bandage, Shell, Knife, Cloth, Water, Round, Kit][(r + k) % 8];
                a.objects.push(
                    Object::drop(x, item, if matches!(item, Round | Shell) { 5 } else { 1 })
                        .at(z - 70.),
                );
                a.enemies.push(monster(
                    x + 260.,
                    z + 35.,
                    [
                        Species::Crawler,
                        Species::Listener,
                        Species::Ambush,
                        Species::Walker,
                    ][(r + k) % 4],
                ))
            }
            if r % 4 == 2 {
                a.objects
                    .push(Object::new(-140., Kind::Checkpoint, "Сервисная станция").at(z - 60.))
            }
        }
    } else {
        let k = (id - 2) as usize % 5;
        a.objects
            .push(Object::new(0., Kind::Portal(0), "Выйти на улицу").at(127.));
        a.objects.push(
            Object::new(
                -168.,
                if k == 2 { Kind::Bench } else { Kind::Hide },
                if k == 2 { "Верстак" } else { "Шкаф" },
            )
            .at(-90.),
        );
        for (j, i) in [
            [Can, Water, Knife],
            [Bandage, Antiseptic, Kit],
            [Tool, Tape, Wood],
            [Compact, Round, Shotgun],
            [Pocket, Snack, Shell],
        ][k]
            .into_iter()
            .enumerate()
        {
            a.objects.push(
                Object::drop(
                    -85. + j as f32 * 115.,
                    i,
                    if matches!(i, Round | Shell) { 6 } else { 1 },
                )
                .at(-70.),
            )
        }
    }
    a
}
impl Game {
    pub fn location(&self) -> String {
        match self.travel.id {
            0 => avenue(self.x, self.depth).into(),
            1 => format!(
                "Коллектор  {:02}  /  {}",
                row(self.depth) + 1,
                ["Шлюз", "Стоки", "Насосная", "Отстойник"][row(self.depth) % 4]
            ),
            id => ROOMS[(id - 2) as usize % 5].into(),
        }
    }
    pub fn visit(&mut self, id: u8, x: f32, z: f32) {
        if self.raid || !self.grounded {
            self.tell("Сейчас проход недоступен");
            return;
        }
        let old = self.travel.id;
        let next = self
            .travel
            .areas
            .remove(&id)
            .unwrap_or_else(|| create(id, &self.objects));
        self.travel.areas.insert(
            old,
            Area {
                objects: std::mem::replace(&mut self.objects, next.objects),
                enemies: std::mem::replace(&mut self.enemies, next.enemies),
            },
        );
        if old == 0 {
            self.travel.entrance = (x, z)
        }
        (self.x, self.depth) = if id >= 2 {
            (0., 95.)
        } else if old >= 2 {
            self.travel.entrance
        } else {
            (x, z)
        };
        self.travel.id = id;
        self.unstuck();
        self.story.ryan_x = self.x + 25.;
        self.ryan_z = self.depth;
        self.trails.clear();
        self.noise = None;
        self.noise_depth = None;
        self.walking = false;
        self.sound = 3;
        self.tell(self.location());
    }
}
