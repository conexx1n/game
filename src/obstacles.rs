use crate::{sim::Game, world::*};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Material {
    Car,
    Wood,
    Mesh,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Barrier {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub h: f32,
    pub kind: Material,
}
impl Barrier {
    fn car(x: f32, z: f32) -> Self {
        Self {
            x,
            z: z - 12.,
            w: 98.,
            h: 36.,
            kind: Material::Car,
        }
    }
    pub fn contains(self, x: f32, z: f32) -> bool {
        (x - self.x).abs() <= self.w && (z - self.z).abs() <= self.h
    }
}
pub fn parking(n: i32, lane: i32) -> Option<(i32, i32, u32)> {
    let (dy, color) = match (n + lane).rem_euclid(5) {
        0 => (35, 0x804039),
        1 => (23, 0x41465a),
        _ => return None,
    };
    let cx = n * 236 + 118;
    if DOORS
        .iter()
        .any(|&gate| (cx - (gate * 0.54).round() as i32).abs() < 100)
        || lane == 0 && (cx - (VEHICLE_X * 0.54).round() as i32).abs() < 130
    {
        return None;
    }
    Some((cx, dy, color))
}
pub fn fence(n: i32, lane: i32) -> Option<Barrier> {
    if !(0..29).contains(&lane) || !(-1..=13).contains(&n) {
        return None;
    }
    let kind = match (n + lane * 2).rem_euclid(4) {
        0 => Material::Mesh,
        1 => Material::Wood,
        _ => return None,
    };
    Some(Barrier {
        x: n as f32 * ALLEY,
        z: -(lane as f32 * BLOCK + 340.),
        w: 74.,
        h: 11.,
        kind,
    })
}
pub fn at(area: u8, x: f32, z: f32) -> Option<Barrier> {
    if area != 0 {
        return None;
    }
    let special = Barrier::car(VEHICLE_X, 108.);
    if special.contains(x, z) {
        return Some(special);
    }
    let lane = (-z / BLOCK).round() as i32;
    if let Some(f) = fence((x / ALLEY).round() as i32, lane) {
        if f.contains(x, z) {
            return Some(f);
        }
    }
    let (cx, dy, _) = parking((x / ALLEY).floor() as i32, lane)?;
    let car = Barrier::car(
        cx as f32 / 0.54,
        -lane as f32 * BLOCK + dy as f32 * std::f32::consts::SQRT_2 / 0.54,
    );
    car.contains(x, z).then_some(car)
}
pub fn clear(area: u8, x: f32, z: f32, u: f32, v: f32) -> bool {
    if area != 0 || (z - v).abs() < 1. {
        return true;
    }
    let first = ((-z.max(v) - 340.) / BLOCK).ceil() as i32;
    let last = ((-z.min(v) - 340.) / BLOCK).floor() as i32;
    for lane in first.max(0)..=last.min(28) {
        let depth = -(lane as f32 * BLOCK + 340.);
        let px = x + (u - x) * (depth - z) / (v - z);
        if let Some(f) = fence((px / ALLEY).round() as i32, lane) {
            if f.kind == Material::Wood && f.contains(px, depth) {
                return false;
            }
        }
    }
    true
}
#[derive(Clone, Copy)]
pub struct Vault {
    start: (f32, f32),
    end: (f32, f32),
    pub progress: f32,
    kind: Material,
}
impl Game {
    pub fn unstuck(&mut self) {
        if let Some(b) = at(self.travel.id, self.x, self.depth) {
            let sign = if self.depth < b.z { -1. } else { 1. };
            for d in [sign, -sign] {
                let z = b.z + d * (b.h + 4.);
                if pavement(self.x, z) && at(0, self.x, z).is_none() {
                    self.depth = z;
                    self.y = 0.;
                    self.vy = 0.;
                    self.grounded = true;
                    break;
                }
            }
        }
    }
    pub fn start_vault(&mut self, dx: f32, dz: f32) -> bool {
        if self.travel.id != 0
            || self.job.is_some()
            || !self.grounded
            || self.body.energy < 13.
            || self.life.grab > 0.
        {
            return false;
        }
        let (dx, dz) = if dx.abs() > dz.abs() {
            (dx.signum(), 0.)
        } else if dz != 0. {
            (0., dz.signum())
        } else {
            return false;
        };
        let Some(b) =
            (1..=28).find_map(|d| at(0, self.x + dx * d as f32, self.depth + dz * d as f32))
        else {
            return false;
        };
        let (u, v) = if dx != 0. {
            (b.x + dx * (b.w + 8.), self.depth)
        } else {
            (self.x, b.z + dz * (b.h + 8.))
        };
        if !(-575. ..=6080.).contains(&u)
            || !passage(self.x, self.depth, u, v)
            || blocked(&self.objects, self.x, u)
            || at(0, u, v).is_some()
        {
            return false;
        }
        for i in 1..=60 {
            let k = i as f32 / 60.;
            if at(
                0,
                self.x + (u - self.x) * k,
                self.depth + (v - self.depth) * k,
            )
            .is_some_and(|o| o != b)
            {
                return false;
            }
        }
        self.vault = Some(Vault {
            start: (self.x, self.depth),
            end: (u, v),
            progress: 0.,
            kind: b.kind,
        });
        self.body.energy -= 13.;
        self.grounded = false;
        self.vy = 0.;
        self.face = dx;
        self.face_z = dz;
        self.sound = if b.kind == Material::Wood { 13 } else { 14 };
        self.noise = Some((self.x, 165.));
        true
    }
    pub fn climb(&mut self, dt: f32) {
        let Some(v) = &mut self.vault else {
            return;
        };
        v.progress = (v.progress + dt / if v.kind == Material::Car { 0.94 } else { 0.77 }).min(1.);
        let p = v.progress;
        let smooth = |a: f32| {
            let k = a.clamp(0., 1.);
            k * k * (3. - 2. * k)
        };
        let f = smooth((p - 0.09) / 0.82);
        self.x = v.start.0 + (v.end.0 - v.start.0) * f;
        self.depth = v.start.1 + (v.end.1 - v.start.1) * f;
        self.y = if v.kind == Material::Car { 108. } else { 84. }
            * smooth(p / 0.36)
            * smooth((1. - p) / 0.34);
        self.crouched = p > 0.82 || p < 0.12;
        if p >= 1. {
            self.story.ryan_x = self.x;
            self.ryan_z = self.depth;
            self.vault = None;
            self.grounded = true;
            self.dust = 0.24;
            self.sound = 1;
            self.noise = Some((self.x, 185.));
        }
    }
}

pub fn path(area: u8, x: f32, z: f32, u: f32, v: f32) -> bool {
    if area != 0 {
        return true;
    }
    let count = ((x - u).hypot(z - v) / 8.).ceil() as i32;
    (1..=count).all(|i| {
        let k = i as f32 / count as f32;
        at(area, x + (u - x) * k, z + (v - z) * k).is_none()
    })
}
impl Game {
    pub fn clear_spawns(&mut self) {
        let (es, os) = if self.travel.id == 0 {
            (&mut self.enemies, &mut self.objects)
        } else if let Some(a) = self.travel.areas.get_mut(&0) {
            (&mut a.enemies, &mut a.objects)
        } else {
            return;
        };
        let move_out = |x: f32, z: &mut f32| {
            if let Some(b) = at(0, x, *z) {
                *z = b.z - b.h - 7.;
            }
        };
        for e in es {
            move_out(e.x, &mut e.depth);
            move_out(e.home, &mut e.home_z);
        }
        for o in os {
            if o.kind != Kind::Vehicle {
                move_out(o.x, &mut o.depth)
            }
        }
    }
}
