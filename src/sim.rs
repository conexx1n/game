use crate::{
    body::*,
    items::{
        Item::{self, *},
        *,
    },
    story::*,
    world::{Species::*, *},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Action {
    Hit(Item, bool, bool),
    Reload(Item),
    Heal(Item, usize),
    Wait,
    Unjam(Item),
}
#[derive(Default)]
pub struct Input {
    pub cursor: Option<(f32, f32)>,
    pub axis: f32,
    pub forward: f32,
    pub aim_z: f32,
    pub run: bool,
    pub jump: bool,
    pub aim: bool,
    pub shoot: bool,
    pub heavy: bool,
    pub reload: bool,
    pub sneak: bool,
    pub face: f32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(skip)]
    pub vault: Option<crate::obstacles::Vault>,
    #[serde(skip)]
    pub dust: f32,
    #[serde(skip)]
    pub fragments: Vec<crate::wildlife::Fragment>,
    #[serde(skip)]
    shot_cursor: Option<(f32, f32)>,
    #[serde(default)]
    pub depth: f32,
    #[serde(default)]
    pub face_z: f32,
    #[serde(default)]
    pub ryan_z: f32,
    #[serde(skip)]
    pub stride: f32,
    #[serde(skip)]
    pub running: bool,
    #[serde(skip)]
    pub crouched: bool,
    #[serde(skip)]
    pub aiming: bool,
    #[serde(skip)]
    pub noise_depth: Option<f32>,
    #[serde(skip)]
    pub trails: Vec<(f32, f32, f32)>,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub face: f32,
    pub walking: bool,
    pub grounded: bool,
    pub hidden: bool,
    pub torch: bool,
    pub clock: f32,
    pub body: Body,
    pub bag: Bag,
    pub cap: usize,
    pub quick: Vec<Option<Item>>,
    #[serde(default)]
    pub layout: [Option<Item>; 30],
    #[serde(default)]
    pub travel: crate::districts::Travel,
    #[serde(default)]
    pub xp: u32,
    #[serde(default)]
    pub skills: Vec<u8>,
    #[serde(default)]
    pub life: crate::survival::Life,
    #[serde(default)]
    pub knife_hits: u8,
    #[serde(default)]
    pub jam: [bool; 10],
    pub equipped: Option<Item>,
    pub mags: Vec<u8>,
    pub story: Story,
    pub objects: Vec<Object>,
    pub enemies: Vec<Enemy>,
    pub job: Option<(Action, f32)>,
    pub hurt: f32,
    pub caught: f32,
    pub raid: bool,
    pub integrity: f32,
    pub seed: u32,
    pub blood: Vec<(f32, f32)>,
    pub footsteps: f32,
    pub pulse: f32,
    pub exhaust: bool,
    #[serde(skip)]
    pub noise: Option<(f32, f32)>,
    #[serde(skip)]
    pub message: String,
    #[serde(skip)]
    pub ttl: f32,
    #[serde(skip)]
    pub sound: usize,
    #[serde(skip)]
    pub flash: f32,
    #[serde(skip)]
    pub autosave: bool,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            depth: 0.,
            face_z: 0.,
            ryan_z: 28.,
            stride: 0.,
            running: false,
            crouched: false,
            aiming: false,
            noise_depth: None,
            trails: vec![],
            x: 0.,
            y: 0.,
            vy: 0.,
            face: 1.,
            walking: false,
            grounded: true,
            hidden: false,
            torch: false,
            clock: 0.,
            body: Body::default(),
            bag: Bag(vec![
                (Knife, 1),
                (Bandage, 2),
                (Water, 1),
                (Snack, 1),
                (Bottle, 2),
                (Pistol, 1),
                (Round, 15),
            ]),
            cap: 12,
            quick: vec![Some(Knife), Some(Pistol), Some(Bandage)],
            layout: [None; 30],
            travel: Default::default(),
            skills: vec![0; 15],
            life: Default::default(),
            vault: None,
            dust: 0.,
            fragments: vec![],
            shot_cursor: None,
            xp: 0,
            knife_hits: 0,
            jam: [false; 10],
            equipped: Some(Knife),
            mags: vec![0, 0, 0, 0, 6, 0, 0, 0, 0, 0],
            story: Story::default(),
            objects: layout(),
            enemies: population(),
            job: None,
            hurt: 0.,
            caught: 0.,
            raid: false,
            integrity: 100.,
            seed: 1432,
            blood: vec![],
            footsteps: 0.,
            pulse: 0.,
            exhaust: false,
            noise: None,
            message: String::new(),
            ttl: 0.,
            sound: 0,
            flash: 0.,
            autosave: false,
        }
    }
}
pub fn slot(i: Item) -> usize {
    WEAPONS.iter().position(|&w| w == i).unwrap_or(0)
}
pub const TREE: [usize; 15] = [0, 2, 6, 7, 8, 3, 5, 9, 10, 11, 1, 4, 12, 13, 14];
pub const SKILLS: [(&str, &str); 15] = [
    ("Сила", "+12% к урону"),
    ("Защита", "−10% от атак"),
    ("Выносливость", "−15% затрат бега"),
    ("Стрелок", "−15% к перезарядке"),
    ("Медик", "−15% ко времени лечения"),
    ("Носильщик", "+4 кг без штрафа"),
    ("Тихая подошва", "−20% шума"),
    ("Садовод", "Рост быстрее"),
    ("Спокойствие", "−20% паники"),
    ("Тень", "−15% заметности"),
    ("Утепление", "−20% холода"),
    ("Самоконтроль", "Быстрее успокоение"),
    ("Пластика", "+10% тихого шага"),
    ("Мастер", "Ранг 2: без станка"),
    ("Стойкость", "Дольше без сна"),
];
impl Game {
    pub fn points(&self) -> u32 {
        (1 + self.xp / 100).saturating_sub(self.skills.iter().map(|&v| v as u32).sum())
    }
    pub fn learn(&mut self, n: usize) {
        let Some(pos) = TREE.iter().position(|&v| v == n) else {
            return;
        };
        if self.skills[n] >= 3 {
            self.tell("Достигнут предел")
        } else if pos >= 5 && self.skills[TREE[pos % 5]] == 0 {
            self.tell("Сначала открой верхний навык ветки")
        } else if self.points() == 0 {
            self.tell("Нужно ещё одно очко навыков")
        } else {
            self.skills[n] += 1;
            self.tell(format!("{} • ранг {}", SKILLS[n].0, self.skills[n]))
        }
    }
    pub fn weight(&self) -> f32 {
        self.bag.kg()
            + WEAPONS
                .iter()
                .zip(&self.mags)
                .map(|(&i, &n)| i.weapon().unwrap().ammo.grams() as f32 * n as f32 / 1000.)
                .sum::<f32>()
    }
    pub fn load(&self) -> f32 {
        ((self.weight() - 3. - self.skills[5] as f32 * 4.) / 18.).clamp(0., 1.55)
    }

    pub fn tell(&mut self, s: impl Into<String>) {
        self.message = s.into();
        self.ttl = 3.4
    }
    pub fn random(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed >> 8
    }
    pub fn safe(&self) -> bool {
        self.travel.id != 1
            && (self.travel.id >= 2 || (self.x < 550. && self.depth >= -1800.))
            && !self.raid
            && !self.enemies.iter().any(|e| {
                e.hp > 0. && e.hostile && (self.x - e.x).hypot(self.depth - e.depth) < 240.
            })
    }
    pub fn distance(&self, o: &Object) -> f32 {
        (o.x - self.x).hypot(o.depth - self.depth)
    }
    pub fn near(&self) -> Option<usize> {
        self.objects
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                (self.distance(o) < 54.
                    || o.kind == Kind::Vehicle
                        && (self.x - o.x).abs() < 120.
                        && (self.depth - o.depth + 12.).abs() < 56.)
                    && crate::obstacles::clear(self.travel.id, self.x, self.depth, o.x, o.depth)
                    && (o.kind == Kind::Door || !blocked(&self.objects, self.x, o.x))
                    && (!matches!(o.kind, Kind::Loot | Kind::Lab | Kind::Vehicle)
                        || !o.items.0.is_empty())
            })
            .min_by(|(_, a), (_, b)| self.distance(a).total_cmp(&self.distance(b)))
            .map(|(n, _)| n)
    }
    pub fn clean(&mut self) {
        if self.equipped.is_some_and(|i| self.bag.count(i) == 0) {
            self.equipped = None
        }
        for q in &mut self.quick {
            if q.is_some_and(|i| self.bag.count(i) == 0) {
                *q = None
            }
        }
    }
    pub fn use_item(&mut self, i: Item, p: usize) -> bool {
        if self.job.is_some() || self.bag.count(i) == 0 {
            return false;
        }
        if i.weapon().is_some() {
            self.equipped = Some(i);
            self.tell(i.name());
            return true;
        }
        if i.medical() {
            match self.body.duration(i, p, self.safe()) {
                Ok(t) => {
                    self.job = Some((Action::Heal(i, p), t * (1. - 0.15 * self.skills[4] as f32)));
                    return true;
                }
                Err(e) => {
                    self.tell(e);
                    return false;
                }
            }
        }
        match i {
            Tea => {
                self.life.panic = (self.life.panic - 45.).max(0.);
                self.life.temp = (self.life.temp + 1.).min(37.);
                self.body.water = (self.body.water + 25.).min(100.);
            }
            Cigarette => {
                self.life.panic = (self.life.panic - 25. / (1. + self.life.dependence)).max(0.);
                self.life.dependence += 1.;
            }
            Meat | Greens => self.body.food = (self.body.food + 39.).min(100.),
            Water => self.body.water = (self.body.water + 44.).min(100.),
            Can | Snack => {
                self.body.food = (self.body.food + if i == Can { 50. } else { 24. }).min(100.)
            }
            Pack if self.cap < 20 => self.cap = 20,
            Military if self.cap < 28 => self.cap = 28,
            Bottle => {
                let x = (self.x + self.face * 252.).clamp(-570., 6080.);
                self.noise_depth = Some((self.depth + self.face_z * 252.).clamp(NORTH, 145.));
                self.noise = Some((x, 390.));
                self.sound = 3;
                self.tell("Звон стекла отвлекает заражённых")
            }
            _ => {
                self.tell("Используется в рецепте или у объекта");
                return false;
            }
        }
        self.bag.take(i, 1);
        self.clean();
        true
    }
    pub fn raid(&mut self) {
        if self.raid || self.story.has("defended") {
            return;
        }
        self.raid = true;
        // The raid breaches the outer gate even if it was closed before the alarm.
        for door in &mut self.objects {
            if door.kind == Kind::Door && door.x == 610. {
                door.active = true;
            }
        }
        self.integrity = 100.;
        let betray = !self.story.has("flag_leo_list_found") && self.story.trust[6] <= 30;
        if betray {
            self.story.set("flag_leo_betrayed");
            self.integrity -= 25.;
            if let Some(o) = self.objects.iter_mut().find(|o| o.kind == Kind::Stash) {
                o.items.take(Serum, 1);
                o.items.take(Water, 1);
            }
        }
        for (n, k) in [Walker, Runner, Looter, Heavy].into_iter().enumerate() {
            if n == 3 && self.story.trust[4] > 20 {
                break;
            }
            let mut e = Enemy::new(690. + n as f32 * 108., k);
            e.raid = true;
            self.enemies.push(e)
        }
        self.tell(if betray {
            "Лео открыл ворота! Защити укрытие"
        } else {
            "Защити укрытие"
        })
    }
    fn start_action(&mut self, c: &Input) {
        let Some(i) = self.equipped else { return };
        let Some(w) = i.weapon() else { return };
        let ammo = self.mags[slot(i)];
        let arm = self.body.arm(4);
        if self.jam[slot(i)] {
            if c.reload {
                self.job = Some((Action::Unjam(i), 0.9 / arm))
            } else if c.shoot {
                self.tell("Затвор заклинило • нажми R")
            }
            return;
        }
        if c.reload && w.mag > ammo && self.bag.count(w.ammo) > 0 {
            self.job = Some((
                Action::Reload(i),
                w.reload * (1. - 0.15 * self.skills[3] as f32) / arm,
            ));
            return;
        }
        if !c.shoot && !c.heavy {
            return;
        }
        let gun = w.mag > 0;
        let heavy = c.heavy && !gun;
        if gun && ammo == 0 {
            self.tell("Нет патронов • R — перезарядка");
            return;
        }
        let cost = if gun {
            3.
        } else if heavy {
            28.
        } else {
            13.
        };
        if self.body.energy < cost {
            return;
        }
        self.body.energy -= cost;
        let speed = if gun { arm } else { self.body.arm(3) }
            * if self.body.energy < 20. { 0.62 } else { 1. };
        self.job = Some((
            Action::Hit(i, heavy, c.aim),
            w.wind * if heavy { 2. } else { 1. } / speed,
        ))
    }
    fn finish(&mut self, a: Action) {
        match a {
            Action::Wait => {}
            Action::Unjam(i) => {
                self.jam[slot(i)] = false;
                self.sound = 3;
                self.tell("Затвор свободен")
            }
            Action::Heal(i, p) => {
                if self.body.duration(i, p, self.safe()).is_ok() && self.bag.take(i, 1) {
                    self.body.apply(i, p);
                    self.tell(format!("{} • {}", PARTS[p], i.name()));
                    self.sound = 4;
                    self.clean()
                } else {
                    self.tell("Лечение прервано")
                }
            }
            Action::Reload(i) => {
                let w = i.weapon().unwrap();
                let n = (w.mag - self.mags[slot(i)]).min(self.bag.count(w.ammo).min(255) as u8);
                if self.bag.take(w.ammo, n as u16) {
                    self.mags[slot(i)] += n;
                    self.sound = 3
                }
            }
            Action::Hit(i, heavy, aim) => {
                let w = i.weapon().unwrap();
                let gun = w.mag > 0;
                self.job = Some((Action::Wait, w.recovery * if heavy { 1.5 } else { 1. }));
                if gun {
                    if self.random() % 100 >= 96 {
                        self.jam[slot(i)] = true;
                        self.tell("Осечка • R устранить задержку");
                        self.sound = 3;
                        return;
                    }
                    self.mags[slot(i)] -= 1;
                    self.flash = 0.1;
                    self.sound = 2;
                    self.noise = Some((self.x, 780.))
                } else {
                    self.life.swing = (self.life.swing + 1) % 3;
                    self.sound = if i == Knife { 7 } else { 8 };
                    self.noise = Some((self.x, 96.))
                }
                let accuracy = (if aim { 103. } else { 83. }) * self.body.arm(4)
                    - self.body.pain() * 0.25
                    - if self.body.weak > 0. { 16. } else { 0. };
                if gun && (self.random() % 100) as f32 >= accuracy {
                    self.tell("Промах");
                    return;
                }
                let roll = if gun { self.random() } else { 0 };
                let target = self
                    .enemies
                    .iter_mut()
                    .filter(|e| {
                        let dx = e.x - self.x;
                        let dz = e.depth - self.depth;
                        let along = dx * self.face + dz * self.face_z;
                        let on_sprite = gun
                            && self.shot_cursor.is_some_and(|(x, y)| {
                                let h = 23. + dz * 0.38184 - y;
                                (x - dx * 0.54).abs() < if e.beast().is_some() { 18. } else { 10. }
                                    && (-2.0..=42.).contains(&h)
                            });
                        let side = if on_sprite {
                            0.
                        } else {
                            (dx * self.face_z - dz * self.face).abs()
                        };
                        e.hp > 0.
                            && along >= -7.
                            && side
                                < if gun {
                                    if i == Rifle && aim {
                                        10. + along * 0.025
                                    } else if i == Shotgun {
                                        20. + along * 0.2
                                    } else {
                                        14. + along * 0.08
                                    }
                                } else {
                                    19. + along * 0.78
                                }
                            && dx.hypot(dz) < w.reach
                            && self.y < if gun { 90. } else { 46. }
                            && passage(self.x, self.depth, e.x, e.depth)
                            && crate::obstacles::clear(
                                self.travel.id,
                                self.x,
                                self.depth,
                                e.x,
                                e.depth,
                            )
                            && (gun
                                || crate::obstacles::path(
                                    self.travel.id,
                                    self.x,
                                    self.depth,
                                    e.x,
                                    e.depth,
                                ))
                            && !blocked(&self.objects, self.x, e.x)
                    })
                    .min_by(|a, b| {
                        (a.x - self.x)
                            .hypot(a.depth - self.depth)
                            .total_cmp(&(b.x - self.x).hypot(b.depth - self.depth))
                    });
                if let Some(e) = target {
                    let armor = match e.kind {
                        Heavy | Fireman if !gun => 0.39,
                        Soldier | Fireman => 0.68,
                        Hospital => 0.,
                        Frozen => {
                            if gun {
                                0.25
                            } else {
                                2.2
                            }
                        }
                        _ => 1.,
                    };
                    let dmg = w.damage
                        * (1. + 0.12 * self.skills[0] as f32)
                        * armor
                        * if gun { 1. } else { self.body.arm(3) }
                        * if heavy { 1.9 } else { 1. };
                    e.hp -= dmg;
                    if gun && dmg > 0. {
                        let dz = e.depth - self.depth;
                        let zone = if let Some((_, y)) = self.shot_cursor {
                            let h = 23. + dz * 0.38184 - y;
                            if h > if e.beast().is_some() { 19. } else { 28. } {
                                1
                            } else if h < 11. {
                                3
                            } else {
                                2
                            }
                        } else {
                            (1 + roll / 100 % 3) as u8
                        };
                        if let Some(part) = e.dismember(
                            i,
                            (e.x - self.x).hypot(dz),
                            zone,
                            roll,
                            (self.face, self.face_z),
                            self.travel.id,
                        ) {
                            self.trails.push((e.x, e.depth, self.clock));
                            if self.fragments.len() >= 32 {
                                self.fragments.remove(0);
                            }
                            self.fragments.push(part);
                        }
                    }
                    e.hostile = !e.timid();
                    if e.timid() {
                        e.dir = if e.x < self.x { -1. } else { 1. };
                        e.change(State::Search);
                    } else {
                        e.target = self.x;
                        e.target_z = self.depth;
                        e.change(State::Chase);
                    }
                    if heavy || dmg >= 38. {
                        e.stunned = 0.55
                    }
                    if e.kind == Hospital {
                        self.tell("Он не останавливается. Беги!")
                    } else if e.hp <= 0. {
                        self.xp += 35;
                        self.objects.push(e.corpse());
                        if e.kind == Survivor {
                            self.story.lead(-15)
                        }
                    }
                    if i == Knife && dmg > 0. {
                        self.knife_hits += 1;
                        if self.knife_hits >= 5 {
                            self.knife_hits = 0;
                            self.bag.take(Knife, 1);
                            self.clean();
                            self.tell("Лезвие сломалось");
                        }
                    }
                }
            }
        }
    }
    pub fn tick(&mut self, dt: f32, c: Input) {
        self.clock += dt;
        self.dust = (self.dust - dt).max(0.);
        for f in &mut self.fragments {
            f.advance(dt)
        }
        self.fragments.retain(|f| f.age < 18.);
        self.survive(dt);
        self.factions(dt, None);
        self.ttl -= dt;
        self.flash -= dt;
        self.hurt -= dt;
        self.caught -= dt;
        self.footsteps -= dt;
        self.pulse -= dt;
        let load = self.load();
        let mobility = self.body.mobility();
        let incapacitated = self.body.blackout > 0. || self.caught > 0.;
        let heal = matches!(self.job, Some((Action::Heal(..), _)));
        let free = !incapacitated && !self.hidden && !heal;
        let climbing =
            self.vault.is_some() || free && c.jump && self.start_vault(c.axis, c.forward);
        let free = free && !climbing;
        let norm = c.axis.hypot(c.forward).max(1.);
        let (axis, forward) = if free {
            (c.axis / norm, c.forward / norm)
        } else {
            (0., 0.)
        };
        self.walking = axis != 0. || forward != 0.;
        self.crouched = c.sneak;
        self.aiming = c.aim;
        let aim_len = c.face.hypot(c.aim_z);
        if !climbing && aim_len > 0.001 {
            let theta = c.aim_z.atan2(c.face) + if c.aim||c.shoot{self.life.panic}else{0.} * 0.0015 * (self.clock * 27.).sin();
            (self.face_z, self.face) = theta.sin_cos();
        } else if self.walking {
            self.face = axis;
            self.face_z = forward;
        }
        if self.body.energy < 1. {
            self.exhaust = true
        } else if self.body.energy > 23. {
            self.exhaust = false
        }
        let run = self.walking && c.run && !self.exhaust && mobility > 0.53 && !c.sneak && !c.aim;
        let speed = if run {
            224.
        } else if c.sneak {
            56. * (1. + self.skills[12] as f32 * 0.10)
        } else if c.aim {
            64.
        } else {
            125.
        };
        let distance = dt
            * speed
            * mobility
            * (1. - load * 0.32)
            * if self.life.grab > 0. { 0.35 } else { 1. }
            * (1. - self.body.pain() * 0.003)
            * if self.body.energy < 12. { 0.67 } else { 1. };
        let inside = self.travel.id >= 2;
        let next = (self.x + axis * distance).clamp(
            if inside { -205. } else { -575. },
            if inside { 205. } else { 6080. },
        );
        let z = (self.depth + forward * distance).clamp(
            if inside { -123. } else { NORTH },
            if inside { 128. } else { 145. },
        );
        let before = (self.x, self.depth);
        if crate::obstacles::path(self.travel.id, self.x, self.depth, next, self.depth)
            && pavement(next, self.depth)
            && !blocked(&self.objects, self.x, next)
        {
            self.x = next
        }
        let z = if crate::obstacles::path(self.travel.id, self.x, self.depth, self.x, z)
            && pavement(self.x, z)
        {
            z
        } else {
            self.depth
        };
        self.depth = z;
        if !inside {
            let bit = 1u32 << crate::districts::row(z);
            if self.travel.explored & bit == 0 && (street(z) - z).abs() < 130. {
                self.travel.explored |= bit;
                if bit > 1 {
                    self.xp += 50;
                    self.tell(format!("{}   +50 опыта", self.location()))
                }
            }
        }
        let moved = (before.0 - self.x).hypot(before.1 - z);
        self.walking = moved > 0.001;
        self.running = run && self.walking;
        self.stride += moved * 0.085;
        if run {
            self.body.energy -= dt
                * (1. - 0.15 * self.skills[2] as f32)
                * (18. + load * 12. + if self.equipped == Some(Bat) { 5. } else { 0. })
                / mobility
        }
        if free && c.jump && self.grounded && self.body.energy >= 13. {
            self.vy = 425. * mobility.sqrt();
            self.grounded = false;
            self.body.energy -= 13.;
            self.noise = Some((self.x, 193.))
        }
        if climbing {
            self.climb(dt)
        } else {
            let old = self.y;
            self.vy -= 875. * dt;
            self.y += self.vy * dt;
            self.grounded = false;
            let floor = PLATFORMS
                .iter()
                .filter(|&&(a, b, h)| {
                    self.travel.id == 0
                        && self.x >= a
                        && self.x <= b
                        && self.depth.abs() < 34.
                        && old >= h
                })
                .map(|p| p.2)
                .fold(0., f32::max);
            if self.y <= floor {
                if self.vy < -240. {
                    self.noise = Some((self.x, 215.));
                    self.sound = 1
                }
                self.vy = 0.;
                self.y = floor;
                self.grounded = true
            }
        }
        if self.walking && self.grounded && self.footsteps <= 0. {
            self.footsteps = if run { 0.27 } else { 0.46 };
            self.sound = 1;
            self.noise.get_or_insert((
                self.x,
                if run {
                    290.
                } else if c.sneak {
                    3.
                } else {
                    70. * (1. - 0.2 * self.skills[6] as f32)
                },
            ));
            if self.body.parts.iter().any(|z| z.bleed > 0) {
                self.trails.push((self.x, self.depth, self.clock))
            }
        }
        self.trails.retain(|p| self.clock - p.2 < 45.);
        self.body.tick(dt, !run && self.job.is_none(), load);
        if let Some((a, t)) = self.job {
            if t <= dt {
                self.job = None;
                self.finish(a)
            } else {
                self.job = Some((a, t - dt))
            }
        } else if free {
            self.shot_cursor = c.cursor;
            self.start_action(&c)
        }
        if self.pulse <= 0. {
            self.pulse = 1.2;
            if self.body.energy < 19. {
                self.sound = 5
            }
            for o in &self.objects {
                if o.active && matches!(o.kind, Kind::Generator | Kind::Radio | Kind::Vehicle) {
                    if self.noise.is_none() {
                        self.noise_depth = Some(o.depth);
                        self.noise = Some((o.x, 340.));
                    }
                }
            }
        }
        self.civilians(dt);
        self.ai(dt, c.sneak);
        self.noise = None;
        self.noise_depth = None;
        self.companion(dt);
        let region = (self.x.max(0.) / 1000.) as u8;
        if region > self.story.progress {
            self.story.progress = region;
            if self.safe()
                || !self
                    .enemies
                    .iter()
                    .any(|e| e.hp > 0. && (e.x - self.x).abs() < 120.)
            {
                self.autosave = true
            }
        }
    }
    fn ai(&mut self, dt: f32, sneak: bool) {
        let mut hit = None;
        for e in &mut self.enemies {
            if e.hp <= 0.
                || (!e.raid
                    && ((self.depth - e.depth).abs() > 1100. || (self.x - e.x).abs() > 1250.))
            {
                continue;
            }
            if e.kind == Guard {
                e.hostile = e.hostile || self.story.trust[4] < -20 || self.story.trust[5] < -20
            }
            let d = (self.x - e.x).hypot(self.depth - e.depth);
            let clear = crate::obstacles::clear(self.travel.id, e.x, e.depth, self.x, self.depth)
                && passage(e.x, e.depth, self.x, self.depth)
                && !blocked(&self.objects, e.x, self.x);
            let visible = !self.hidden
                && clear
                && (!sneak
                    || (d < 58. * (1. - 0.15 * self.skills[9] as f32)
                        && (self.x - e.x) * e.dir > d * 0.56))
                && (e.beast().is_some()
                    || self.travel.id == 1
                    || self.depth < -1950.
                    || self.x > 550.
                    || e.raid);
            if e.raid && e.x < 490. {
                self.integrity -= dt * 4.
            }
            e.night_boost = if e.nocturnal() {
                self.life.darkness()
            } else {
                0.
            };
            let dx = e.sense(
                dt,
                self.x,
                self.depth,
                self.noise_depth.unwrap_or(self.depth),
                visible,
                self.noise,
                self.clock,
            );
            let nz = (e.depth + e.step_z).clamp(NORTH, 145.);
            if crate::obstacles::path(self.travel.id, e.x, e.depth, e.x, nz) && pavement(e.x, nz) {
                e.depth = nz;
            }
            let next = (e.x + dx).clamp(
                if e.beast().is_some() || e.raid || self.travel.id == 1 || e.depth < -1950. {
                    -560.
                } else {
                    555.
                },
                6080.,
            );
            if crate::obstacles::path(self.travel.id, e.x, e.depth, next, e.depth)
                && pavement(next, e.depth)
                && !blocked(&self.objects, e.x, next)
            {
                if e.timid() && next == e.x && dx != 0. {
                    e.dir = -e.dir;
                    e.cooldown = 1.;
                }
                e.x = next
            } else if e.timid() && dx != 0. {
                e.dir = -e.dir;
                e.cooldown = 1.;
            }
            if e.timid() {
                continue;
            }
            if e.state == State::Attack
                && e.stunned <= 0.
                && e.time
                    > if matches!(e.kind, Heavy | Fireman) {
                        0.81
                    } else {
                        0.39
                    }
            {
                e.change(State::Chase);
                e.cooldown = 1.3;
                if clear
                    && !self.hidden
                    && d < e.range() + 10.
                    && (self.y < 44. || e.human())
                    && self.hurt <= 0.
                {
                    if e.human()
                        || crate::obstacles::path(self.travel.id, e.x, e.depth, self.x, self.depth)
                    {
                        hit = Some((
                            e.kind,
                            e.crawling(),
                            e.missing & 1 != 0 || e.kind == Armless,
                            e.beast().is_some() && !e.infected,
                        ))
                    }
                }
            }
        }
        if let Some((k, crawling, weak, animal)) = hit {
            let r = self.random();
            let human = matches!(k, Guard | Looter | Hunter | Survivor);
            if crawling && !weak && !animal {
                self.life.grab = 3.;
            }
            let part = if crawling {
                5 + r as usize % 3
            } else {
                r as usize % 8
            };
            let dmg = match k {
                Heavy | Fireman | Hospital => 36.,
                Soldier | Hunter => 24.,
                _ => 15.,
            };
            let dmg = dmg * if weak { 0.45 } else { 1. } * (1. - 0.1 * self.skills[1] as f32);
            self.body
                .hurt(part, dmg, !human && !animal && r % 4 == 0, r / 8);
            self.hurt = 0.72;
            self.job = None;
            self.sound = 5;
            self.tell(format!("Ранение: {} • −{}", PARTS[part], dmg));
            if !weak && matches!(k, Runner | Walker) {
                self.caught = 0.7
            }
            if !weak && matches!(k, Heavy | Fireman) && r % 2 == 0 {
                if let Some(i) = self.equipped.take() {
                    self.bag.take(i, 1);
                    self.objects
                        .push(Object::drop(self.x - 22. * self.face, i, 1).at(self.depth));
                    self.clean()
                }
            }
        }
        if self.raid && (self.integrity <= 0. || !self.enemies.iter().any(|e| e.raid && e.hp > 0.))
        {
            self.raid = false;
            if self.integrity > 0. {
                self.story.lead(20);
                self.story.set("defended");
                self.tell("Укрытие спасено • авторитет +20");
                self.autosave = true
            } else {
                self.story.lead(-15);
                self.enemies.retain(|e| !e.raid);
                self.tell("Оборона провалена")
            }
        }
    }
    fn companion(&mut self, dt: f32) {
        let s = &mut self.story;
        let ghost = s.ghost();
        s.ryan_timer -= dt;
        s.distortion = (s.distortion - dt).max(0.);
        s.next_glitch -= dt;
        let level = self.body.head();
        if s.next_glitch <= 0. {
            s.next_glitch = if level == 0 {
                72.
            } else {
                40. - level as f32 * 9.
            };
            if level > 0 || ghost {
                s.distortion = 0.65 + level as f32 * 0.34;
                self.sound = 6
            }
        }
        let target = if ghost && s.distortion > 0. && level >= 2 {
            self.x + 153. * self.face
        } else {
            self.x - 55. * self.face
        };
        let target_z = (self.depth - 48. * self.face_z + 25. * self.face).clamp(NORTH, 145.);
        let nz = self.ryan_z + (target_z - self.ryan_z).clamp(-220. * dt, 220. * dt);
        if (ghost || crate::obstacles::path(self.travel.id, s.ryan_x, self.ryan_z, s.ryan_x, nz))
            && pavement(s.ryan_x, nz)
        {
            self.ryan_z = nz
        } else {
            s.ryan_x += (self.x - s.ryan_x).clamp(-245. * dt, 245. * dt)
        }
        let dx = target - s.ryan_x;
        let next = s.ryan_x + dx.clamp(-245. * dt, 245. * dt);
        if (ghost
            || crate::obstacles::path(self.travel.id, s.ryan_x, self.ryan_z, next, self.ryan_z))
            && pavement(next, self.ryan_z)
            && (ghost || !blocked(&self.objects, s.ryan_x, next))
        {
            s.ryan_x = next
        }
        if (ghost && dx.abs() > 130.) || dx.hypot(self.depth - self.ryan_z) > 610. {
            s.ryan_x = self.x;
            self.ryan_z = self.depth
        }
        if self.travel.id >= 2 {
            s.ryan_x = s.ryan_x.clamp(-205., 205.);
            self.ryan_z = self.ryan_z.clamp(-123., 128.)
        }
        s.ryan_y += (self.y - s.ryan_y) * (dt * 9.).min(1.);
        if !ghost && s.ryan_timer <= 0. {
            if let Some(e) = self.enemies.iter_mut().find(|e| {
                e.hostile
                    && e.hp > 0.
                    && (e.x - s.ryan_x).hypot(e.depth - self.ryan_z) < 60.
                    && crate::obstacles::path(self.travel.id, s.ryan_x, self.ryan_z, e.x, e.depth)
                    && passage(s.ryan_x, self.ryan_z, e.x, e.depth)
                    && !blocked(&self.objects, s.ryan_x, e.x)
            }) {
                e.stunned = 1.;
                s.ryan_timer = 7.;
                self.tell("Райан: Давай, я его задержу!")
            }
        }
    }
}
