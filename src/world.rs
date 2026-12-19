use crate::items::{
    Bag,
    Item::{self, *},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Loot,
    Door,
    Window,
    Hide,
    Generator,
    Radio,
    Bench,
    Stash,
    Checkpoint,
    Npc(usize),
    Terminal,
    Phone,
    Camera,
    Lab,
    Gate,
    Trial,
    Vehicle,
    Switch,
    Mirror,
    Portal(u8),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Object {
    #[serde(default)]
    pub depth: f32,
    pub x: f32,
    pub kind: Kind,
    pub title: String,
    pub items: Bag,
    #[serde(default)]
    pub feature: crate::survival::Feature,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<Option<Item>>,
    pub active: bool,
    pub locked: bool,
}
impl Object {
    pub fn new(x: f32, kind: Kind, title: &str) -> Self {
        Self {
            x,
            kind,
            depth: match kind {
                Kind::Npc(n) => [-108., 96., -106., 92., -80., 112., -90., 0.][n],
                Kind::Stash => -88.,
                Kind::Bench => -114.,
                Kind::Checkpoint => -28.,
                Kind::Door => 0.,
                Kind::Gate => 94.,
                Kind::Vehicle => 108.,
                Kind::Loot => 0.,
                _ => {
                    if (x as i32 / 70) % 2 == 0 {
                        -98.
                    } else {
                        96.
                    }
                }
            },
            title: title.into(),
            items: Bag::default(),
            feature: Default::default(),
            cells: Vec::new(),
            active: false,
            locked: false,
        }
    }
    pub fn at(mut self, z: f32) -> Self {
        self.depth = z;
        self
    }
    pub fn drop(x: f32, i: Item, n: u16) -> Self {
        let mut o = Self::new(x, Kind::Loot, i.name());
        o.items.put(i, n);
        o
    }
}
pub const PLATFORMS: &[(f32, f32, f32)] = &[
    (925., 1050., 48.),
    (1450., 1630., 65.),
    (2110., 2220., 52.),
    (2730., 2970., 72.),
    (3330., 3440., 48.),
    (3870., 3980., 62.),
    (4350., 4510., 74.),
    (5020., 5210., 58.),
    (5640., 5890., 62.),
];
pub fn district(x: f32) -> &'static str {
    match x as i32 {
        ..=540 => "Укрытие",
        541..=1750 => "Жилой квартал",
        1751..=2900 => "Больница",
        2901..=3900 => "Мост",
        3901..=4950 => "Промзона",
        _ => "Лаборатория",
    }
}
pub const BLOCK: f32 = 800.;
pub const DOORS: [f32; 4] = [610., 1810., 4700., 4990.];
pub const VEHICLE_X: f32 = 1000.;
pub const NORTH: f32 = -29. * BLOCK - 145.;
pub const ALLEY: f32 = 236. / 0.54;
pub fn street(z: f32) -> f32 {
    (z / BLOCK).round().clamp(-29., 0.) * BLOCK
}
pub fn avenue(x: f32, z: f32) -> &'static str {
    if z < -2000. {
        return crate::districts::NAMES[crate::districts::row(z)];
    }
    if (street(z) - z).abs() > 145. {
        if z > -800. {
            "Фонарный переулок"
        } else {
            "Северный проезд"
        }
    } else if z < -1200. {
        "Северная набережная"
    } else if z < -400. {
        "Рыночная улица"
    } else {
        district(x)
    }
}
pub fn pavement(x: f32, z: f32) -> bool {
    (NORTH..=145.).contains(&z)
        && ((street(z) - z).abs() <= 145. || (x - (x / ALLEY).round() * ALLEY).abs() <= 72.)
}
pub fn passage(x: f32, z: f32, u: f32, v: f32) -> bool {
    let steps = ((u - x).hypot(v - z) / 8.).ceil() as i32;
    (1..=steps.min(1024)).all(|i| {
        let f = i as f32 / steps as f32;
        pavement(x + (u - x) * f, z + (v - z) * f)
    })
}
pub fn layout() -> Vec<Object> {
    use Kind::*;
    let mut v = vec![];
    for (x, k, t) in [
        (-525., Trial, "Стенд состояний"),
        (-435., Terminal, "Архив • проверка финала"),
        (-335., Camera, "Камера"),
        (-245., Mirror, "Зеркало"),
        (-150., Npc(1), "Сара"),
        (-75., Npc(0), "Эмили"),
        (0., Checkpoint, "Записать прогресс"),
        (84., Stash, "Хранилище"),
        (171., Bench, "Верстак"),
        (255., Npc(2), "Томас"),
        (330., Npc(3), "Ребекка"),
        (402., Npc(6), "Лео"),
        (480., Gate, "Оборона укрытия"),
        (DOORS[0], Door, "Ворота"),
        (760., Phone, "Телефон"),
        (850., Hide, "Шкаф • спрятаться"),
        (VEHICLE_X, Vehicle, "Автомобиль"),
        (1330., Window, "Окно • перелезть"),
        (1540., Radio, "Радио"),
        (1730., Checkpoint, "Контрольная точка"),
        (DOORS[1], Door, "Дверь больницы"),
        (1950., Hide, "Шкаф • спрятаться"),
        (2150., Generator, "Генератор"),
        (2510., Bench, "Верстак"),
        (2670., Window, "Окно • перелезть"),
        (2890., Checkpoint, "Контрольная точка"),
        (3000., Npc(4), "Мэл"),
        (3080., Npc(5), "Riverton Guard"),
        (3480., Hide, "Гараж"),
        (3730., Radio, "Радио"),
        (4040., Hide, "Шкаф"),
        (4300., Switch, "Пульт пожарной двери"),
        (DOORS[2], Door, "Пожарная дверь"),
        (4920., Checkpoint, "Контрольная точка"),
        (DOORS[3], Door, "Лаборатория • ключ"),
        (5210., Hide, "Шкаф"),
        (5510., Lab, "Холодильник"),
        (5970., Terminal, "Терминал Helix"),
    ] {
        let mut o = Object::new(x, k, t);
        o.locked = x == 1810. || x == 4700. || x == 4990.;
        if k == Stash {
            for i in [
                Knife, Bat, Hammer, Pipe, Pistol, Revolver, Shotgun, Rifle, Round, Shell,
                Cartridge, Bandage, Patch, Splint, Kit, Tourniquet, Pills, Antiseptic, Surgery,
                Water, Can, Snack, Cloth, Tape, Wood, Pouch, Sewing, Bottle, Fuel, Tool,
            ] {
                o.items.put(
                    i,
                    if i.weapon().is_some() {
                        1
                    } else {
                        i.stack() * 3
                    },
                )
            }
            o.items.put(Serum, 3)
        }
        if k == Lab {
            o.items.put(Protocol, 1)
        }
        if k == Vehicle {
            o.items.put(Bat, 1);
            o.items.put(Water, 2)
        }
        v.push(o)
    }
    for (x, t, i, n) in [
        (693., "Ящик", Bottle, 3),
        (1080., "Ключница", Key, 1),
        (1210., "Рюкзак", Pack, 1),
        (1430., "Кухня", Can, 2),
        (1635., "Тело", Round, 14),
        (1880., "Шкафчик", Kit, 1),
        (2090., "Канистра", Fuel, 1),
        (2360., "Аптечный шкаф", Splint, 1),
        (2600., "Медсумка", Bandage, 3),
        (2810., "Кулер", Water, 2),
        (3210., "Багажник", Shotgun, 1),
        (3370., "Сейф", Shell, 8),
        (3560., "Армейский ящик", Military, 1),
        (3890., "Контейнер", Rifle, 1),
        (4110., "Склад", Cartridge, 15),
        (4510., "Стол", Kit, 1),
        (4800., "Ящик", Water, 2),
        (5140., "Сейф", Revolver, 1),
        (5700., "Архив", Round, 20),
    ] {
        let mut o = Object::drop(x, i, n).at(if (x as i32 / 100) % 2 == 0 { -72. } else { 86. });
        o.title = t.into();
        o.locked = x == 3370.;
        v.push(o)
    }
    for (x, z, name, item, count) in [
        (35., -386., "Сумка курьера", Bandage, 2),
        (-290., -735., "Лавка бакалейщика", Can, 2),
        (410., -1110., "Ящик ремонтника", Tape, 2),
        (150., -1650., "Сумка рыбака", Water, 2),
        (1080., -880., "Аптечный киоск", Antiseptic, 1),
        (1325., -1420., "Патрульный ящик", Round, 8),
        (2190., -510., "Медсумка", Kit, 1),
        (3050., -1600., "Склад порта", Shell, 5),
        (3930., -810., "Мастерская", Tool, 1),
        (5250., -1640., "Охрана причала", Cartridge, 8),
    ] {
        let mut o = Object::drop(x, item, count).at(z);
        o.title = name.into();
        v.push(o)
    }
    v.push(Object::new(-112., Checkpoint, "Сохранить • рынок").at(-875.));
    v.push(Object::new(-172., Bench, "Мастерская у реки").at(-1530.));
    v.push(Object::new(815., Hide, "Укрытие • киоск").at(-730.));
    crate::districts::expand(&mut v);
    v
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Species {
    Walker,
    Runner,
    Listener,
    Crawler,
    Heavy,
    Ambush,
    Soldier,
    Unknown,
    Hospital,
    Fireman,
    Looter,
    Guard,
    Hunter,
    Survivor,
    Armless,
    Frozen,
    Toxic,
    Deer,
    Dog,
    Wolf,
    Boar,
    Rat,
}
use Species::*;
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum State {
    Idle,
    Alert,
    Search,
    Chase,
    Attack,
    Lost,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Enemy {
    #[serde(default)]
    pub infected: bool,
    #[serde(default)]
    pub missing: u8,
    #[serde(skip)]
    pub night_boost: f32,
    #[serde(skip)]
    pub falling: f32,
    #[serde(default)]
    pub depth: f32,
    #[serde(default)]
    pub target_z: f32,
    #[serde(default)]
    pub home_z: f32,
    #[serde(skip)]
    pub step_z: f32,
    pub kind: Species,
    pub x: f32,
    pub home: f32,
    pub target: f32,
    pub hp: f32,
    pub state: State,
    pub time: f32,
    pub cooldown: f32,
    pub dir: f32,
    pub hostile: bool,
    pub raid: bool,
    pub stunned: f32,
    #[serde(default)]
    pub haul: Bag,
    #[serde(default)]
    pub tactic: f32,
}
impl Enemy {
    pub fn new(x: f32, kind: Species) -> Self {
        Self {
            x,
            kind,
            infected: false,
            missing: 0,
            night_boost: 0.,
            home: x,
            depth: 0.,
            target_z: 0.,
            home_z: 0.,
            step_z: 0.,
            target: x,
            hp: match kind {
                Rat => 12.,
                Dog => 45.,
                Wolf => 68.,
                Boar => 122.,
                Heavy | Fireman => 210.,
                Soldier => 135.,
                Hospital => 400.,
                Crawler | Runner => 48.,
                _ => 75.,
            },
            state: State::Idle,
            time: 0.,
            cooldown: 0.,
            dir: -1.,
            falling: 0.,
            hostile: !matches!(kind, Guard | Survivor | Deer | Dog | Wolf | Boar | Rat),
            haul: Bag::default(),
            tactic: 0.,
            raid: false,
            stunned: 0.,
        }
    }
    pub fn name(&self) -> &'static str {
        match self.kind {
            Walker => "Бродяга",
            Runner => "Бегун",
            Listener => "Слушатель",
            Crawler => "Ползун",
            Heavy => "Тяжёлый",
            Ambush => "Засадник",
            Soldier => "Военный",
            Unknown => "Неизвестный",
            Hospital => "Больничный",
            Fireman => "Пожарный",
            Looter => "Мародёр",
            Guard => "Охрана",
            Hunter => "Охотник",
            Survivor => "Выживший",
            Armless => "Кусака",
            Frozen => "Обледенелый",
            Toxic => "Токсичный",
            Deer => "Олень",
            Dog => "Пёс",
            Wolf => "Волк",
            Rat => "Крыса",
            Boar => "Кабан",
        }
    }
    pub fn human(&self) -> bool {
        matches!(self.kind, Looter | Guard | Hunter | Survivor)
    }
    pub fn speed(&self) -> f32 {
        if self.missing & 2 != 0 {
            return 46.;
        }
        (match self.kind {
            Dog => 148.,
            Wolf => 177.,
            Boar => 126.,
            Rat => 169.,
            Runner => 224.,
            Heavy | Fireman => 52.,
            Crawler => 92.,
            Listener => 123.,
            Hospital => 156.,
            Unknown => 178.,
            Walker => 66.,
            _ => 112.,
        }) * (if self.infected { 1.28 } else { 1. })
            * (1. + self.night_boost * 0.23)
    }
    pub fn range(&self) -> f32 {
        if self.human() && !matches!(self.kind, Survivor) {
            238.
        } else {
            42.
        }
    }
    pub fn change(&mut self, s: State) {
        self.state = s;
        self.time = 0.
    }
    pub fn sense(
        &mut self,
        dt: f32,
        player: f32,
        player_z: f32,
        noise_z: f32,
        visible: bool,
        noise: Option<(f32, f32)>,
        clock: f32,
    ) -> f32 {
        use State::*;
        self.step_z = 0.;
        self.time += dt;
        self.cooldown -= dt;
        self.stunned -= dt;
        if self.stunned > 0. {
            return 0.;
        }
        let d = (player - self.x).hypot(player_z - self.depth);
        let vision = match self.kind {
            Listener => 26.,
            Ambush if self.state == Idle => 58.,
            Crawler => 125.,
            Hunter => 445.,
            _ => 288.,
        };
        let vision = vision * (1. + self.night_boost * 0.58);
        if self.infected || self.beast().is_some() && !self.timid() && visible && d < 95. {
            self.hostile = true;
        }
        if self.timid() {
            self.hostile = false;
            let sound = noise.filter(|&(x, r)| (x - self.x).hypot(noise_z - self.depth) < r);
            if (visible && d < 200.) || sound.is_some() {
                let source = if visible && d < 200. {
                    player
                } else {
                    sound.unwrap().0
                };
                if self.state != Search || self.cooldown <= 0. {
                    self.dir = if self.x < source { -1. } else { 1. };
                }
                self.state = Search;
                self.time = 0.;
            }
            if self.state == Search && self.time < 1.25 {
                return self.dir * dt * if self.crawling() { 42. } else { 155. };
            }
            self.state = Idle;
            return 0.;
        }
        let sees = visible
            && self.hostile
            && !self.timid()
            && d < vision
            && (self.dir * (player - self.x) > 0.
                || d < 82. + self.night_boost * 110.
                || self.state == Chase
                || self.raid);
        let heard = noise.filter(|(x, r)| {
            (x - self.x).hypot(noise_z - self.depth)
                < r * if self.kind == Listener { 2.6 } else { 1. }
        });
        if self.state == Attack {
            return 0.;
        }
        if sees {
            self.target = player;
            self.target_z = player_z;
            if self.state != Chase {
                self.change(Chase)
            } else {
                self.time = 0.
            }
        } else if let Some((x, _)) = heard {
            self.target = x;
            self.target_z = noise_z;
            if !matches!(self.state, Alert | Search | Chase) {
                self.change(Alert)
            }
        }
        let mut speed = self.speed();
        match self.state {
            Idle => {
                if self.raid {
                    self.target = 465.;
                    self.target_z = 0.;
                    self.change(Search)
                } else if matches!(self.kind, Ambush | Listener | Crawler) {
                    return 0.;
                } else {
                    self.target_z = self.home_z + 32. * (clock * 0.42 + self.home).cos();
                    self.target = self.home + 82. * (clock * 0.54 + self.home).sin();
                    speed = 23.
                }
            }
            Alert => {
                self.dir = (self.target - self.x).signum();
                if self.time > 0.38 {
                    self.change(Search)
                }
                return 0.;
            }
            Search => {
                speed *= 0.66;
                if (self.target - self.x).hypot(self.target_z - self.depth) < 5. || self.time > 6. {
                    self.change(Lost)
                }
            }
            Chase => {
                if sees && d < self.range() && self.cooldown <= 0. {
                    self.change(Attack);
                    return 0.;
                }
                if !sees && self.time > 1.7 {
                    self.change(Search)
                }
                if sees && d < self.range() * 0.73 {
                    return 0.;
                }
                if self.kind == Runner && (self.home - self.x).abs() > 395. {
                    speed *= 0.43
                }
            }
            Lost => {
                if self.time < 1.7 {
                    self.dir = (clock * 4.).sin().signum();
                    return 0.;
                }
                self.target = self.home;
                self.target_z = self.home_z;
                speed *= 0.49;
                if (self.x - self.home).abs() < 6. {
                    self.change(Idle)
                }
            }
            Attack => {}
        }
        if self.kind == Unknown {
            speed *= 1. + 0.78 * (clock * 7.).sin()
        }
        let (u, v) = crate::ecology::waypoint(self.x, self.depth, self.target, self.target_z);
        let dx = u - self.x;
        if dx.abs() > 1. {
            self.dir = dx.signum()
        }
        let dz = v - self.depth;
        let fraction = (speed * dt / dx.hypot(dz).max(0.001)).min(1.);
        self.step_z = dz * fraction;
        dx * fraction
    }
}
pub fn population() -> Vec<Enemy> {
    [
        (1130., Walker),
        (1580., Runner),
        (2010., Listener),
        (2260., Crawler),
        (2440., Hospital),
        (2770., Ambush),
        (3150., Guard),
        (3300., Looter),
        (3520., Survivor),
        (3700., Hunter),
        (3950., Soldier),
        (4230., Heavy),
        (4580., Fireman),
        (5290., Soldier),
        (5780., Unknown),
    ]
    .into_iter()
    .enumerate()
    .map(|(n, (x, k))| {
        let mut e = Enemy::new(x, k);
        e.home_z = [-42., 85., 0., -85., 56.][n % 5];
        e.depth = e.home_z;
        e.target_z = e.depth;
        e
    })
    .chain(
        [
            (970., -805., Runner),
            (1390., -1600., Walker),
            (2090., -740., Listener),
            (2700., -1630., Ambush),
            (3420., -860., Walker),
            (4090., -1540., Heavy),
            (5590., -825., Soldier),
        ]
        .into_iter()
        .map(|(x, z, k)| {
            let mut e = Enemy::new(x, k);
            e.home_z = z;
            e.depth = z;
            e.target_z = z;
            e
        }),
    )
    .chain(crate::districts::patrols())
    .collect()
}
pub fn blocked(objects: &[Object], a: f32, b: f32) -> bool {
    objects
        .iter()
        .any(|o| o.kind == Kind::Door && !o.active && o.x > a.min(b) && o.x <= a.max(b))
}
