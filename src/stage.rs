use super::*;
pub(crate) struct Stage {
    background: Art,
    key: (i32, i32, u8),
    frame: Art,
    style: (bool, bool, bool),
}
impl Stage {
    pub fn new() -> Self {
        Self {
            background: Art::new(1, 1),
            key: (0, 0, 255),
            frame: Art::new(W, H),
            style: (true, true, true),
        }
    }
}
enum Draw {
    Fence(bool),
    Car(u32, i32),
    Detail(crate::survival::Feature),
    Human(Person),
    Thing(Kind, bool, bool),
    Platform(i32, i32),
}
impl Art {
    fn object(&mut self, a: i32, b: i32, k: Kind, on: bool, near: bool) {
        let c = match k {
            Kind::Checkpoint => TEAL,
            Kind::Stash | Kind::Bench => 0xe39948,
            Kind::Hide => 0x52716e,
            Kind::Lab => 0xb1ded2,
            _ => 0x697d88,
        };
        let mut h = 16;
        self.oval(a + 4, b + 2, 12, 4, INK, 140);
        match k {
            Kind::Portal(id) => {
                if id == 1 {
                    self.oval(a, b, 16, 8, INK, 256);
                    self.oval(a, b, 13, 6, 0x6d6758, 256);
                    for i in -3..=3 {
                        self.rect(a + i * 3, b - 3, 2, 7, INK)
                    }
                    self.rect(a - 6, b - 7, 12, 2, SUN);
                    h = 7
                } else if id == 0 {
                    h = 34;
                    for d in [-7, 7] {
                        self.rect(a + d, b - 34, 2, 34, SUN)
                    }
                    for i in 0..6 {
                        self.rect(a - 7, b - i * 6, 16, 2, 0x8a7961)
                    }
                } else {
                    self.rect(a - 12, b - 2, 25, 3, TEAL);
                    self.glow(a, b, 18, 12, TEAL, 80);
                    h = 28
                }
            }
            Kind::Door => {
                h = 33;
                for sign in [-1, 1] {
                    let end = if on { 25 } else { 0 };
                    for j in end..=57 {
                        let y = b + j * sign;
                        self.rect(a - 2, y - 28, 5, 30, INK);
                        self.rect(
                            a - 1,
                            y - 27,
                            3,
                            25,
                            if j % 8 < 2 { 0x80745c } else { 0x364553 },
                        );
                        if j % 7 == 0 {
                            self.rect(a - 2, y - 29, 4, 2, 0xe4b14c)
                        }
                    }
                    self.rect(a - 4, b + end * sign - 34, 9, 34, 0x202731);
                    self.rect(
                        a - 3,
                        b + end * sign - 34,
                        7,
                        3,
                        if on { TEAL } else { ROSE },
                    )
                }
            }
            Kind::Vehicle => {
                self.car(a, b, 0x2b5862, 2);
                h = 40
            }
            Kind::Checkpoint => {
                h = 24;
                self.rect(a - 5, b - 19, 11, 19, INK);
                self.rect(a - 4, b - 16, 9, 13, 0x38555b);
                self.rect(a - 3, b - 14, 7, 3, TEAL);
                self.rect(a - 6, b - 22, 13, 5, 0x173638);
                self.rect(a - 5, b - 22, 11, 2, 0xc6e1d9);
                self.glow(a, b - 12, 15, 18, TEAL, 59);
                self.glow(a, b + 4, 22, 8, TEAL, 58)
            }
            Kind::Terminal | Kind::Camera | Kind::Trial | Kind::Mirror | Kind::Phone => {
                h = 26;
                self.rect(a - 3, b - 19, 7, 19, INK);
                self.rect(a - 1, b - 19, 2, 18, c);
                self.rect(a - 9, b - 26, 19, 15, INK);
                self.rect(a - 8, b - 25, 17, 12, c);
                self.rect(a - 7, b - 24, 15, 10, 0x0f232c);
                for j in 0..3 {
                    self.rect(a - 5, b - 22 + j * 3, 9 - j * 2, 1, TEAL)
                }
                self.glow(a, b - 19, 14, 12, TEAL, 38)
            }
            Kind::Hide | Kind::Lab => {
                h = 36;
                self.rect(a - 10, b - 36, 21, 36, INK);
                self.rect(a - 9, b - 35, 19, 34, c);
                self.rect(a - 8, b - 32, 17, 29, mix(c, INK, 100));
                for j in 0..3 {
                    self.rect(a - 5, b - 30 + j * 2, 11, 1, INK)
                }
                self.rect(a + 5, b - 19, 2, 6, SUN);
                if k == Kind::Lab {
                    self.sign(a - 4, b - 21, "+", ROSE, 1)
                }
            }
            Kind::Bench => {
                h = 23;
                for j in [-16, 14] {
                    self.rect(a + j, b - 14, 4, 14, 0x4c2e27)
                }
                self.rect(a - 19, b - 18, 39, 8, INK);
                self.rect(a - 18, b - 18, 37, 5, 0xa06039);
                self.rect(a - 18, b - 17, 37, 1, 0xdca05b);
                self.rect(a - 9, b - 23, 13, 7, 0x8f3530);
                self.rect(a + 9, b - 25, 3, 9, 0xaaa696)
            }
            Kind::Npc(_) => h = 44,
            _ => {
                self.rect(a - 12, b - 15, 25, 16, INK);
                self.rect(a - 11, b - 14, 23, 13, mix(c, INK, 83));
                self.rect(a - 11, b - 14, 23, 5, c);
                self.rect(a - 10, b - 14, 21, 1, mix(c, SUN, 111));
                for j in [-8, 6] {
                    self.rect(a + j, b - 14, 2, 13, 0x24232a)
                }
                self.rect(a - 1, b - 9, 3, 4, if on { TEAL } else { SUN });
                if k == Kind::Gate {
                    self.sign(a - 5, b - 11, "+", ROSE, 1)
                }
            }
        }
        if near {
            let y = (b - h - 12).min(if (a - 240).abs() < 19 { 102 } else { H });
            self.rect(a - 7, y - 3, 15, 14, INK);
            self.rect(a - 6, y - 2, 13, 12, SUN);
            self.sign(a - 2, y, "F", INK, 1);
            self.line(a - 2, y + 10, 2, 2, SUN);
            self.line(a, y + 12, 2, -2, SUN)
        } else if !matches!(k, Kind::Door | Kind::Npc(_)) {
            self.rect(a - 1, b - h - 5, 3, 3, INK);
            self.dot(a, b - h - 4, SUN)
        }
    }
    fn paint(&mut self, s: &Session, map: &Art, key: (i32, i32, u8)) {
        let g = &s.g;
        let t = s.elapsed;
        let title = !s.playing;
        let glitch = s.effects && g.story.distortion > 0.;
        let cx = if title {
            419 + (t * 0.21).sin().mul_add(14., 0.) as i32
        } else {
            x(g.x)
        } + if glitch {
            ((t * 18.).sin() * 3.) as i32
        } else {
            0
        };
        let cz = if title {
            -12
        } else {
            z(g.depth.clamp(crate::world::NORTH, 145.))
        };
        let base = if title { 135 - cz } else { 158 - cz };
        let mid = 240 - cx;
        for j in 0..H {
            let origin = 512 - key.0 * 472 - mid + (500 - key.1 * 300 - base + j) * map.w;
            self.p[(j * W) as usize..((j + 1) * W) as usize]
                .copy_from_slice(&map.p[origin as usize..(origin + W) as usize])
        }
        if title {
            self.title_pair(t);
            if s.weather {
                for n in 0..s.cfg.particles as i32 * 3 {
                    let seed = hash(n * 213);
                    let age = (t * 0.84 + (seed % 100) as f32 * 0.01).fract();
                    let a = 205 + seed % 275;
                    let b = 190 + seed / 93 % 63;
                    let r = (age * 10.) as i32;
                    for k in [-1, 1] {
                        for j in 0..4 {
                            self.tint(a + k * (r + j), b, 0xa9d7dd, (100. * (1. - age)) as i32);
                        }
                    }
                }
            }
            let breath = (t * 1.8).sin() * 0.5 + 0.5;
            for j in 0..16 {
                let y = 117 - j;
                let x = 401 + j + ((t * 2. + j as f32 * 0.2).sin() * 3.) as i32;
                for k in -j / 4..=j / 4 {
                    self.tint(x, y + k, 0xc5dfe0, ((16 - j) as f32 * 3. * breath) as i32);
                }
            }
        }
        if !title && g.travel.id == 0 {
            for n in 0..46 {
                let h = hash(n * 311);
                let a = (h - cx + (t * 9.).round() as i32).rem_euclid(W);
                let b = (h / 33 - cz - (t * 14.).round() as i32).rem_euclid(H);
                self.tint(a, b, 0xf5c781, 90)
            }
        }
        for &(px, pz, _) in &g.trails {
            if title {
                break;
            }
            self.oval(mid + x(px), base + z(pz), 4, 2, 0x8f2936, 178)
        }
        use crate::survival::Feature;
        let mut queue = Vec::new();
        if !title && g.travel.id == 0 {
            let row = (-g.depth / crate::world::BLOCK).round() as i32;
            let col = (g.x / crate::world::ALLEY).floor() as i32;
            for lane in (row - 1).max(0)..=(row + 1).min(29) {
                for n in col - 2..=col + 2 {
                    if let Some((u, v, c)) = Self::parking(n, lane) {
                        queue.push((
                            base + z(-crate::world::BLOCK * lane as f32) + v,
                            mid + u,
                            Draw::Car(c, (n + 2 * lane).rem_euclid(3)),
                        ))
                    }
                    if let Some(f) = crate::obstacles::fence(n, lane) {
                        queue.push((
                            base + z(f.z),
                            mid + x(f.x),
                            Draw::Fence(f.kind == crate::obstacles::Material::Mesh),
                        ))
                    }
                }
            }
        }
        if !title {
            for &(area, u, v, _) in &g.life.toxin {
                if area == g.travel.id {
                    let (a, b) = (mid + x(u), base + z(v));
                    if a.abs() < W + 32 && b.abs() < H + 32 {
                        self.oval(a, b, 15, 8, 0x558534, 116);
                        self.oval(a + 3, b, 9, 4, 0xa6dc42, 117);
                    }
                }
            }
            if g.life.hallucinating(g.skills[14]) && t % 9. < 2.2 {
                let a = if t % 18. < 9. { 72 } else { 398 };
                for j in 0..37 {
                    let w = if j < 9 { 5 } else { 8 };
                    for k in -w..=w {
                        self.tint(a + k, 116 + j, INK, 126);
                    }
                }
            }
        }
        let near = g.near();
        if !title {
            for &(l, r, h) in PLATFORMS {
                if g.travel.id != 0 {
                    break;
                }
                let a = mid + x(l);
                if a > -176 && a < W {
                    queue.push((base + 12, a, Draw::Platform(x(r - l), z(h))))
                }
            }
            for o in &g.objects {
                let a = mid + x(o.x);
                if o.kind == Kind::Door && !o.active && !title && a >= 0 && a < W {
                    for row in (1..30).map(|r| -800. * r as f32) {
                        if (row - g.depth).abs() > 620. {
                            continue;
                        }
                        let y = base + z(row);
                        self.rect(a - 4, y - 60, 9, 120, INK);
                        for j in 0..15 {
                            self.rect(a - 3, y - 60 + j * 8, 6, 4, 0xe4984f)
                        }
                        self.rect(a - 29, y - 12, 59, 15, INK);
                        self.sign(a - 24, y - 8, "CLOSED", ROSE, 1)
                    }
                }
                if a < -65
                    || a > W + 65
                    || matches!(o.kind, Kind::Loot | Kind::Lab) && o.items.0.is_empty()
                {
                    continue;
                }
                let b = base + z(o.depth);
                if b < -30 || b > H + 95 {
                    continue;
                }
                if !matches!(o.feature, Feature::Plain) {
                    if !matches!(o.feature, Feature::Corpse) {
                        queue.push((b, a, Draw::Detail(o.feature)));
                    }
                    continue;
                }
                if let Kind::Npc(i) = o.kind {
                    queue.push((
                        b,
                        a,
                        Draw::Human(Person {
                            a,
                            b,
                            id: i + 2,
                            damage: g.life.damage[i],
                            dx: (g.x - o.x).signum(),
                            dz: 0.2,
                            ..Default::default()
                        }),
                    ));
                    continue;
                }
                queue.push((b, a, Draw::Thing(o.kind, o.active, false)))
            }
            for e in &g.enemies {
                let a = mid + x(e.x);
                let b = base + z(e.depth);
                if b < -32 || b > H + 84 || a < -38 || a > W + 38 {
                    continue;
                }
                let down = e.hp <= 0. || e.kind == Species::Ambush && e.state == State::Idle;
                let moving = e.stunned <= 0.
                    && if e.timid() {
                        e.state == State::Search
                    } else {
                        e.hostile && matches!(e.state, State::Chase | State::Search | State::Idle)
                    };
                queue.push((
                    b,
                    a,
                    Draw::Human(Person {
                        a,
                        b,
                        id: 10 + e.kind as usize,
                        beast: e.beast(),
                        infected: e.infected,
                        missing: e.missing,
                        damage: 100. * (1. - e.hp / crate::world::Enemy::new(e.x, e.kind).hp),
                        phase: g.clock * e.speed() * 0.09 + e.home,
                        dx: e.dir,
                        dz: e.step_z.signum() * if e.step_z.abs() > 0.4 { 1. } else { 0. },
                        moving,
                        sneak: e.kind == Species::Crawler,
                        attack: if e.state == State::Attack { 1. } else { 0. },
                        dead: down,
                        fall: if e.falling > 0. {
                            (1. - e.falling / 0.52).max(0.001)
                        } else {
                            0.
                        },
                        wounded: e.stunned > 0.,
                        ..Default::default()
                    }),
                ));
                if !down && e.state == State::Attack {
                    self.glow(a, b, 19, 9, ROSE, 101)
                }
            }
        }
        let hero = if title { (331, 159) } else { (240, 158) };
        if (!g.hidden || s.page == Page::Death) && !title {
            let (a, b) = hero;
            let attack = match g.job {
                Some((Action::Hit(..), _)) => 0.25,
                Some((Action::Wait, v)) => (v * 2.5).min(1.),
                _ => 0.,
            };
            queue.push((
                if g.vault.is_some() { b + 35 } else { b },
                a,
                Draw::Human(Person {
                    a,
                    b,
                    vault: g.vault.map_or(0., |v| v.progress),
                    height: if title { 0 } else { z(g.y) },
                    id: 0,
                    phase: g.stride,
                    fall: if s.page == Page::Death {
                        (s.time / 0.76).clamp(0.001, 1.)
                    } else {
                        0.
                    },
                    dx: if title { 1. } else { g.face },
                    dz: if title { 0.3 } else { g.face_z },
                    moving: g.walking && !title,
                    running: g.running,
                    sneak: g.crouched,
                    attack,
                    weapon: g.equipped,
                    gun: g.equipped.and_then(Item::weapon).is_some_and(|w| w.mag > 0),
                    flash: g.flash > 0.,
                    wounded: g.hurt > 0.,
                    damage: g.body.parts.iter().map(|z| 100. - z.hp).fold(0., f32::max),
                    swing: g.life.swing,
                    reload: matches!(g.job, Some((Action::Reload(_), _))),
                    healing: matches!(g.job, Some((Action::Heal(..), _))),
                    ..Default::default()
                }),
            ))
        }
        if !title && !(g.story.ghost() && matches!(s.page, Page::Scene(_))) {
            let (a, b) = if title {
                (303, 151)
            } else {
                (mid + x(g.story.ryan_x), base + z(g.ryan_z))
            };
            queue.push((
                b,
                a,
                Draw::Human(Person {
                    a,
                    b,
                    id: 1,
                    phase: g.stride + 0.65,
                    damage: g.life.damage[8],
                    dx: if title { -1. } else { g.face },
                    dz: g.face_z,
                    moving: g.walking && !title,
                    running: g.running,
                    ghost: g.story.ghost(),
                    height: if title { 0 } else { z(g.story.ryan_y) },
                    ..Default::default()
                }),
            ))
        }
        queue.sort_by_key(|q| q.0);
        for (b, a, kind) in queue {
            match kind {
                Draw::Fence(mesh) => self.fence_art(a, b, mesh),
                Draw::Car(c, k) => self.car(a, b, c, k),
                Draw::Human(mut p) => {
                    p.no_shadow = !s.cfg.shadows;
                    self.actor(p, t)
                }
                Draw::Detail(feature) => match feature {
                    Feature::Stick => {
                        self.line(a - 7, b, 14, -5, 0xa77442);
                        self.line(a, b - 2, 2, -5, 0xdca460);
                    }
                    Feature::Scrap => {
                        self.rect(a - 4, b - 3, 6, 3, 0x79939b);
                        self.line(a, b, 5, -5, 0xd7bb87);
                    }
                    Feature::Trap => {
                        self.line(a - 10, b, 20, -2, 0x987069);
                        self.rect(a - 10, b - 3, 3, 4, ROSE);
                    }
                    Feature::Barrel => {
                        self.rect(a - 7, b - 15, 14, 16, 0x345a77);
                        self.oval(a, b - 15, 7, 3, 0x88bfc7, 256);
                        self.rect(a - 7, b - 5, 14, 2, INK);
                    }
                    Feature::Tap => {
                        self.rect(a - 2, b - 13, 4, 13, 0x637583);
                        self.rect(a - 2, b - 15, 10, 4, 0xa8bec1);
                        self.dot(a + 6, b - 7, TEAL);
                    }
                    Feature::Garden => {
                        self.rect(a - 13, b - 6, 26, 7, 0x8a5035);
                        for k in -2..=2 {
                            self.line(
                                a + 5 * k,
                                b - 7,
                                2,
                                if g.life.crops.is_some() { -8 } else { -2 },
                                0x89bb55,
                            );
                        }
                    }
                    Feature::Note(_) => {
                        self.rect(a - 4, b - 7, 9, 7, 0xe6c998);
                        self.rect(a - 2, b - 5, 5, 1, INK);
                    }
                    Feature::Trade | Feature::Rescue(_) => {
                        self.rect(a - 1, b - 22, 2, 22, 0x85614e);
                        self.rect(
                            a,
                            b - 22,
                            13,
                            8,
                            if matches!(feature, Feature::Trade) {
                                TEAL
                            } else {
                                SUN
                            },
                        );
                    }
                    _ => {}
                },
                Draw::Thing(k, on, near) => self.object(a, b, k, on, near),
                Draw::Platform(w, h) => {
                    self.rect(a, b - h - 24, w, h + 24, INK);
                    self.rect(a + 1, b - h - 23, w - 2, 23, 0x555863);
                    self.rect(a + 1, b - h, w - 2, h - 1, 0x373640);
                    self.rect(a, b - h, w, 2, 0x979187);
                    for j in (3..w - 5).step_by(8) {
                        self.rect(a + j, b - h + 3, 3, h - 5, 0x282736)
                    }
                }
            }
        }
        if s.page == Page::Play {
            if let Some(i) = near {
                let o = &g.objects[i];
                let a = mid + x(o.x);
                let y = (base + z(o.depth) - 54).min(101 - z(g.y));
                self.rect(a - 7, y - 3, 15, 14, INK);
                self.rect(a - 6, y - 2, 13, 12, SUN);
                self.sign(a - 2, y, "F", INK, 1);
                self.line(a - 2, y + 10, 2, 2, SUN);
                self.line(a, y + 12, 2, -2, SUN)
            }
        }
        if g.aiming && !title {
            let a = 240 + (g.face * 52.) as i32;
            let b = 158 + (g.face_z * 37.) as i32;
            self.line(a - 4, b, 8, 0, SUN);
            self.line(a, b - 4, 0, 8, SUN)
        }
        let road = base + z(crate::world::street(g.depth));
        for i in 0..92 {
            if !title && g.travel.id >= 2 {
                break;
            }
            let seed = hash(i * 939);
            let a = (seed % W - cx).rem_euclid(W);
            let j = road - 18 + seed / 111 % 70;
            let q = (t * 1.9 + seed as f32 * 0.045).sin();
            if q > 0.22 {
                self.rect(
                    a,
                    j,
                    2 + (q * 9.) as i32,
                    1,
                    if i % 4 == 0 { 0x997064 } else { 0x435969 },
                )
            }
        }
        if s.weather && (title || g.travel.id == 0) {
            for i in 0..(28 * s.cfg.particles as i32) {
                let seed = hash(753 + i);
                let a = (seed - (t * 46.) as i32 - cx).rem_euclid(W);
                let j = (seed / 93 + (t * (167. + (seed % 93) as f32)) as i32 - cz).rem_euclid(H);
                let len = 2 + seed % 6;
                for d in 0..len {
                    self.tint(a - d / 4, j + d, 0xb3dbeb, if i < 120 { 37 } else { 68 })
                }
                if i % 6 == 0 {
                    let y = road - 36 + seed % 110;
                    let age = (t * 11.) as i32 % 9;
                    let u = (seed / 45) % W;
                    self.tint(u - age / 3, y, 0x9dc3ca, 90 - age * 10);
                    self.tint(u + age / 3, y, 0x9dc3ca, 90 - age * 10)
                }
            }
        }
        if !title {
            if g.dust > 0. {
                let t = 1. - g.dust / 0.24;
                for k in -6..=6 {
                    self.oval(
                        240 + (k as f32 * (1. + t * 3.)) as i32,
                        158 - (t * (hash(k) % 12) as f32) as i32,
                        2,
                        1,
                        0xa89c87,
                        (130. * (1. - t)) as i32,
                    )
                }
            }
            for f in &g.fragments {
                if f.area != g.travel.id {
                    continue;
                }
                let a = mid + x(f.x);
                let b = base + z(f.z);
                self.oval(a, b, 5, 2, 0x510f21, 190);
                let b = b - z(f.y);
                match f.part {
                    crate::wildlife::Part::Head => self.oval(a, b, 5, 4, 0x957260, 256),
                    _ => {
                        let (s, c) = (f.age.min(0.72) * 16.).sin_cos();
                        for j in 0..4 {
                            self.line(
                                a + j,
                                b,
                                (s * 9.) as i32,
                                (c * 9.) as i32,
                                if f.part == crate::wildlife::Part::Hind {
                                    0x344358
                                } else {
                                    0x876558
                                },
                            )
                        }
                    }
                }
                self.rect(a, b, 4, 3, 0x971528);
                if f.age < 0.38 {
                    for k in 0..15 {
                        let h = hash(k);
                        self.rect(
                            a + ((h % 96 - 48) as f32 * f.age) as i32,
                            b + ((h / 39 % 110 - 55) as f32 * f.age + 140. * f.age * f.age) as i32,
                            2,
                            2,
                            0xaf1828,
                        )
                    }
                }
            }
        }
        let night = if title {
            0.
        } else if g.travel.id == 1 || g.travel.id >= 2 && g.life.day() >= 14 {
            1.
        } else {
            g.life.darkness()
        };
        let hour = g.life.hour();
        let sunset = if !title && g.travel.id == 0 {
            (1. - (hour - 18.).abs() / 2.).max(0.)
        } else {
            0.
        };
        for j in 0..H {
            let v = (j - 133).abs();
            let v = (v - 71).max(0);
            for i in 0..W {
                let h = ((i - 240).abs() - 153).max(0);
                let panic = if title { 0 } else { g.life.panic as i32 };
                let dx = (i - 240) as f32;
                let dy = (j - 137) as f32 * 1.414;
                let d = dx * g.face + dy * g.face_z;
                let side = (dy * g.face - dx * g.face_z).abs();
                let beam = if !title && g.torch && d > 0. && d < 192. {
                    ((7. + d * 0.32 - side) / 9.).clamp(0., 1.) * ((192. - d) / 95.).min(1.)
                } else {
                    0.
                };
                let nearby = (1. - (dx.abs() + dy.abs()) / 53.).max(0.) * 0.5;
                let dark = (night * if s.cfg.light { 222. } else { 154. } * (1. - beam.max(nearby)))
                    as i32;
                if !title {
                    self.tint(i, j, 0x506480, 19);
                    if sunset > 0. {
                        self.tint(i, j, 0xe07a41, (55. * sunset) as i32)
                    }
                    if beam > 0. {
                        self.tint(i, j, 0xffdf98, (49. * beam) as i32)
                    }
                }
                let strength = dark
                    + v * v / 24
                    + h * h / 85
                    + panic * ((i - 240).abs() + (j - 135).abs()) / 310;
                if strength > 0 {
                    self.tint(i, j, 0x050917, strength)
                }
                if g.hurt > 0. && !title {
                    self.tint(i, j, 0xa1262c, (g.hurt * strength as f32) as i32)
                }
            }
        }
        if g.body.blackout > 0. && !title && s.page != Page::Death {
            self.rect(0, 0, W, H, INK)
        }
        if glitch && !title {
            for i in 0..4 {
                let j = (t * 87.) as i32 + i * 63;
                let k = (j % H * W) as usize;
                self.p[k..k + W as usize].rotate_right(6)
            }
        }
    }
}
impl Stage {
    pub fn render(&mut self, s: &Session) -> &[u32] {
        let stage = self;
        let key = if !s.playing {
            (1, 0, 0)
        } else {
            (
                (x(s.g.x) as f32 / 472.).round() as i32,
                (z(s.g.depth) as f32 / 300.).round() as i32,
                s.g.travel.id,
            )
        };
        // Keep the existing background until the viewport approaches its edge.
        let key = if s.playing
            && stage.key.2 == key.2
            && (x(s.g.x) - stage.key.0 * 472).abs() < 260
            && (z(s.g.depth) - stage.key.1 * 300).abs() < 320
        {
            stage.key
        } else {
            key
        };
        let style = (
            s.cfg.shadows,
            s.cfg.light,
            !s.playing || s.g.life.day() < 14,
        );
        if key != stage.key || style != stage.style {
            stage.style = style;
            stage.background = Art::city_map(
                key,
                s.cfg.shadows,
                s.cfg.light && (!s.playing || s.g.life.day() < 14),
            );
            stage.key = key
        }
        stage.frame.paint(&s, &stage.background, key);
        &stage.frame.p
    }
}
