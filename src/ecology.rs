use crate::{
    items::Item::*,
    sim::Game,
    survival::Feature,
    world::{Species::*, *},
};
// Intersections form a regular graph. Head for a sidewalk, then the nearest connecting alley.
pub fn waypoint(x: f32, z: f32, u: f32, v: f32) -> (f32, f32) {
    if passage(x, z, u, v) {
        return (u, v);
    }
    let lane = street(z);
    let end = street(v);
    let a = (x / ALLEY).round() * ALLEY;
    let b = (u / ALLEY).round() * ALLEY;
    if (z - lane).abs() > 145. {
        return (
            a,
            if (v - z).abs() < 1. {
                lane
            } else {
                lane + if (v - z) * (lane - z) < 0. {
                    (v - z).signum() * BLOCK
                } else {
                    0.
                }
            },
        );
    }
    if (v - end).abs() > 145. && (lane - v).abs() < BLOCK {
        return (b, lane);
    }
    if (x - a).abs() > 5. {
        (a, lane)
    } else {
        (a, end)
    }
}
impl Enemy {
    pub fn corpse(&mut self) -> Object {
        if self.beast().is_none() && !self.crawling() {
            self.falling = 0.52;
        }
        let mut o =
            Object::new(self.x, Kind::Loot, &format!("Обыск • {}", self.name())).at(self.depth);
        o.feature = Feature::Corpse;
        o.items = std::mem::take(&mut self.haul);
        if self.human() || self.kind == Soldier {
            o.items.put(Round, 5)
        } else if self.infected {
            o.items.put(Mutagen, 1)
        } else if self.beast().is_some() {
            o.items.put(Bone, 1);
            if self.kind != Rat {
                o.items.put(Hide, 1);
                o.items.put(Meat, 2)
            }
        } else {
            o.items.put(Cloth, 1)
        }
        o
    }
    fn faction(&self) -> u8 {
        match self.kind {
            Looter | Hunter => 1,
            Guard | Survivor => 2,
            _ if self.beast().is_some() && !self.infected => 3,
            _ => 0,
        }
    }
}
fn patrol(
    area: u8,
    es: &mut [Enemy],
    os: &mut Vec<Object>,
    x: f32,
    z: f32,
    dt: f32,
    protected: Option<usize>,
) -> Option<(f32, f32)> {
    let mut shot = None;
    for i in 0..es.len() {
        let e = &es[i];
        if e.hp <= 0. || !e.human() || e.stunned > 0. || (e.x - x).hypot(e.depth - z) > 930. {
            continue;
        }
        let (a, b, team) = (e.x, e.depth, e.faction());
        let target = es
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.hp > 0.
                    && t.faction() != team
                    && t.faction() != 3
                    && t.kind != Hospital
                    && (a - t.x).hypot(b - t.depth) < 265.
                    && passage(a, b, t.x, t.depth)
                    && crate::obstacles::clear(area, a, b, t.x, t.depth)
                    && !blocked(os, a, t.x)
            })
            .min_by_key(|(_, t)| ((a - t.x).hypot(b - t.depth) * 10.) as i32)
            .map(|(j, _)| j);
        es[i].tactic -= dt;
        if let Some(j) = target {
            if es[i].tactic <= 0. {
                es[i].dir = (es[j].x - a).signum();
                es[i].tactic = 1.35;
                es[j].hp -= if es[j].kind == Frozen { 6. } else { 24. };
                shot = Some((a, b));
                if es[j].hp <= 0. {
                    os.push(es[j].corpse());
                } else if (es[j].x - a).hypot(es[j].depth - b) < 52. {
                    es[i].hp -= 18.;
                    if es[i].hp <= 0. {
                        os.push(es[i].corpse());
                    }
                }
            }
            continue;
        }
        if team != 1 {
            continue;
        }
        let carrying = !es[i].haul.0.is_empty();
        let next = os
            .iter()
            .enumerate()
            .filter(|(j, o)| {
                Some(*j) != protected
                    && if carrying {
                        matches!(o.kind, Kind::Portal(_) | Kind::Door)
                    } else {
                        o.kind == Kind::Loot
                            && !o.items.0.is_empty()
                            && !matches!(o.feature, Feature::Scrap | Feature::Stick)
                    }
            })
            .filter(|(_, o)| (o.x - a).hypot(o.depth - b) < 530. && !blocked(os, a, o.x))
            .min_by_key(|(_, o)| (o.x - a).hypot(o.depth - b) as i32)
            .map(|(j, _)| j);
        if let Some(j) = next {
            let (tx, tz) = (os[j].x, os[j].depth);
            if (tx - a).hypot(tz - b) < 36. {
                if !carrying {
                    let item = os[j].items.0[0].0;
                    os[j].items.transfer(&mut es[i].haul, item, 10);
                } else if !os.iter().any(|o| {
                    o.feature == Feature::Trap
                        && (o.x - tx).abs() < 60.
                        && (o.depth - tz).abs() < 60.
                }) {
                    let mut trap =
                        Object::new(tx - 18., Kind::Switch, "Ловушка • обезвредить").at(tz + 16.);
                    trap.feature = Feature::Trap;
                    os.push(trap);
                }
            } else {
                let (u, v) = waypoint(a, b, tx, tz);
                let q = (dt * 104. / (u - a).hypot(v - b).max(0.001)).min(1.);
                let (nx, nz) = (a + (u - a) * q, b + (v - b) * q);
                if pavement(nx, nz)
                    && crate::obstacles::path(area, a, b, nx, nz)
                    && !blocked(os, a, nx)
                {
                    es[i].x = nx;
                    es[i].depth = nz;
                    es[i].target = tx;
                    es[i].target_z = tz;
                    es[i].change(State::Search);
                }
            }
        }
    }
    shot
}
impl Game {
    pub fn factions(&mut self, dt: f32, protected: Option<usize>) {
        self.life.patrol += dt;
        if self.life.patrol < 0.2 {
            return;
        }
        let delta = std::mem::take(&mut self.life.patrol);
        if self.travel.id >= 2 {
            if let Some(a) = self.travel.areas.get_mut(&0) {
                let (x, z) = self.travel.entrance;
                if patrol(0, &mut a.enemies, &mut a.objects, x, z, delta, None).is_some() {
                    self.sound = 2;
                }
            }
        }
        if let Some((x, z)) = patrol(
            self.travel.id,
            &mut self.enemies,
            &mut self.objects,
            self.x,
            self.depth,
            delta,
            protected,
        ) {
            self.noise = Some((x, 640.));
            self.noise_depth = Some(z);
            self.sound = 2;
        }
        if protected.is_some() {
            return;
        }
        if let Some(n) = self
            .objects
            .iter()
            .position(|o| o.feature == Feature::Trap && self.distance(o) < 15. && !self.crouched)
        {
            self.objects.remove(n);
            self.body.hurt(5, 24., false, 1);
            self.life.grab = 2.;
            self.tell("Ловушка! К проходам подходи крадучись");
        }
        self.life.pulse -= delta;
        if self.life.pulse <= 0. {
            self.life.pulse = 1.5;
            for e in &self.enemies {
                if e.hp > 0. && e.kind == Toxic && (e.x - self.x).hypot(e.depth - self.depth) < 780.
                {
                    self.life
                        .toxin
                        .push((self.travel.id, e.x, e.depth, self.life.time + 10.));
                }
            }
        }
    }
    pub fn civilians(&mut self, dt: f32) {
        let l = &mut self.life;
        if !self.story.ghost()
            && self.enemies.iter().any(|e| {
                e.hostile
                    && e.hp > 0.
                    && (e.x - self.story.ryan_x).hypot(e.depth - self.ryan_z) < 44.
            })
        {
            l.damage[8] = (l.damage[8] + dt * 12.).min(100.);
        }
        for j in 0..self.objects.len() {
            let o = &self.objects[j];
            let Kind::Npc(i) = o.kind else {
                continue;
            };
            if i >= 8 {
                continue;
            }
            let (a, b) = (o.x, o.depth);
            if let Some((x, r)) = self.noise {
                let z = self.noise_depth.unwrap_or(self.depth);
                if (a - x).hypot(b - z) < r {
                    l.investigate[i] = Some((x, z, 8.));
                }
            }
            if self
                .enemies
                .iter()
                .any(|e| e.hp > 0. && e.hostile && (e.x - a).hypot(e.depth - b) < 40.)
            {
                l.damage[i] = (l.damage[i] + dt * 14.).min(100.);
            }
            if let Some((x, z, t)) = l.investigate[i] {
                if t <= 0. {
                    l.investigate[i] = None;
                    continue;
                }
                l.investigate[i] = Some((x, z, t - dt));
                let (u, v) = waypoint(a, b, x, z);
                let scale = (dt * 61. / (u - a).hypot(v - b).max(1.)).min(1.);
                let (nx, nz) = (a + (u - a) * scale, b + (v - b) * scale);
                if pavement(nx, nz)
                    && crate::obstacles::at(self.travel.id, nx, nz).is_none()
                    && !blocked(&self.objects, a, nx)
                {
                    self.objects[j].x = nx;
                    self.objects[j].depth = nz;
                }
            }
        }
    }
}
