use super::*;
const HEAD: [&str; 15] = [
    ".....oooooo.....",
    "...oohhhhhhoo...",
    "..ohhhllllhhho..",
    ".ohhlllhhhhhhho.",
    ".ohllhhhhhhdhho.",
    "ohhhhhhhhdhddhho",
    "ohhhdhhdssdddhdo",
    ".ohdshssspwwsdbo",
    ".oddshpwwppppso.",
    ".osdbppbppppbpo.",
    ".ospdppoppwpopo.",
    "..oddspwwppsppo.",
    "...odssppbbpso..",
    "....oodsspsso...",
    "......oooooo....",
];
const COAT: [&str; 17] = [
    "....oooooooo....",
    "..ooaallllaaoo..",
    ".oaalahhhhalaao.",
    "oalhhaaaaaahhlao",
    "olhhhdllldahhhlo",
    "oahhhdahhdahhhao",
    "oahhhdahhdahhhao",
    "oahhhdahhdahhhao",
    ".ohhhdahhdahhho.",
    ".ohhhdaahdahhho.",
    ".ohdddaahddddho.",
    ".ohahhadhdhhaho.",
    ".ohhhhahhdhhhho.",
    ".odhhhaahdhhhdo.",
    ".oddddadddddddo.",
    ".oaaahhhahhaaao.",
    "..oooooooooooo..",
];
#[derive(Default)]
pub(super) struct Person {
    pub beast: Option<crate::wildlife::Beast>,
    pub infected: bool,
    pub missing: u8,
    pub vault: f32,
    pub a: i32,
    pub b: i32,
    pub height: i32,
    pub id: usize,
    pub phase: f32,
    pub dx: f32,
    pub dz: f32,
    pub moving: bool,
    pub running: bool,
    pub sneak: bool,
    pub attack: f32,
    pub gun: bool,
    pub weapon: Option<Item>,
    pub wounded: bool,
    pub damage: f32,
    pub swing: u8,
    pub reload: bool,
    pub no_shadow: bool,
    pub ghost: bool,
    pub dead: bool,
    pub fall: f32,
    pub flash: bool,
    pub healing: bool,
}
impl Art {
    fn patch(&mut self, a: i32, b: i32, f: i32, pat: &[&str], palette: [u32; 10]) {
        for (j, row) in pat.iter().enumerate() {
            for (i, v) in row.bytes().enumerate() {
                let idx = match v {
                    b'o' => 0,
                    b'd' => 1,
                    b'h' => 2,
                    b'l' => 3,
                    b'a' => 4,
                    b'b' => 5,
                    b's' => 6,
                    b'p' => 7,
                    b'w' => 8,
                    b'x' => 9,
                    _ => continue,
                };
                self.dot(a + f * (i as i32 - 8), b + j as i32, palette[idx])
            }
        }
    }
    pub(super) fn actor(&mut self, p: Person, t: f32) {
        let a = p.a;
        let b = p.b - p.height;
        let id = p.id;
        if p.fall > 0. {
            let q = p.fall.min(1.);
            let k = q * q * (3. - 2. * q);
            let side = if p.dx < 0. { 1. } else { -1. };
            let (sin, cos) = (side * k * std::f32::consts::FRAC_PI_2).sin_cos();
            let mut sprite = Art::new(100, 64);
            sprite.p.fill(0xff000000);
            let mut pose = p;
            pose.a = 50;
            pose.b = 52;
            pose.height = 0;
            pose.fall = 0.;
            pose.dead = false;
            pose.no_shadow = true;
            pose.moving = false;
            pose.sneak = true;
            pose.flash = false;
            pose.wounded = false;
            self.oval(
                a + (side * 16. * k) as i32,
                b,
                13 + (k * 11.) as i32,
                5,
                INK,
                155,
            );
            sprite.actor(pose, 0.);
            for y in -54..=10 {
                for x in -54..=54 {
                    let v = y as f32 + 7. * k;
                    let u = (x as f32 * cos + v * sin).round() as i32 + 50;
                    let j = ((-x as f32 * sin + v * cos) / (1. - 0.31 * k)).round() as i32 + 52;
                    if (0..100).contains(&u) && (0..64).contains(&j) {
                        let color = sprite.get(u, j);
                        if color != 0xff000000 {
                            self.dot(a + x, b + y, color);
                        }
                    }
                }
            }
            return;
        }
        let zombie = matches!(id,10..=19|24..=26);
        let f = if p.dx < -0.15 { -1 } else { 1 };
        let back = p.dz < -0.5;
        let side = p.dx.abs() > 0.5;
        let step = if p.moving { p.phase.sin() } else { 0. };
        let cycle = if p.moving { p.phase.cos() } else { 0. };
        let bob = if p.moving {
            (cycle.abs() * 2.6) as i32
        } else {
            ((t * 2.7 + id as f32 * 0.58).sin() + 1.) as i32
        };
        use crate::wildlife::Beast::*;
        if let Some(kind) = p.beast {
            if kind != Deer || p.infected || p.missing != 0 || p.dead {
                let (w, h, leg, color) = match kind {
                    Dog => (12, 6, 8, 0x97634a),
                    Wolf => (16, 7, 10, 0x73787b),
                    Boar => (15, 10, 5, 0x533e39),
                    Rat => (6, 3, 2, 0x70605a),
                    Deer => (14, 7, 12, 0xaa7048),
                };
                let fur = if p.infected { 0x667361 } else { color };
                let leg = if p.dead {
                    0
                } else if p.missing & 2 != 0 {
                    2
                } else {
                    leg
                };
                let y = b - leg - h
                    + if p.dead {
                        h / 2
                    } else {
                        (cycle.abs() * 2.) as i32
                    };
                self.oval(a, b, w + 4, 3, INK, 150);
                for k in [-1, 1] {
                    for side in [-1, 1] {
                        let hip = a + f * (k * (w - 4) + side);
                        if p.missing & (if k > 0 { 1 } else { 2 }) != 0 && side == 1 {
                            self.rect(hip - 2, y + h - 2, 4, 4, 0x912333);
                            continue;
                        }
                        let dx = if p.dead {
                            -5 * f
                        } else {
                            (step * (k * side * leg) as f32 * 0.55) as i32
                        };
                        let dy = (b - y - h / 2) - (cycle * (side * k) as f32 * 3.).max(0.) as i32;
                        for j in 0..if kind == Rat { 1 } else { 3 } {
                            self.line(
                                hip + j,
                                y + h / 2,
                                dx,
                                dy,
                                mix(fur, INK, if side == 1 { 30 } else { 110 }),
                            )
                        }
                        self.rect(hip + dx, b - 2, 3, 2, INK)
                    }
                }
                self.oval(a, y, w + 1, h + 1, INK, 256);
                self.oval(a, y, w, h, fur, 256);
                self.oval(a, y + h / 2, w - 2, h / 3, mix(fur, INK, 70), 256);
                for j in 0..w {
                    let u = a - w + 2 * j;
                    self.line(u, y - h + 2, -2 * f, -hash(j) % 4, mix(fur, INK, 42));
                }
                let tail = if kind == Rat { 12 } else { 7 };
                self.line(
                    a - w * f,
                    y,
                    -tail * f,
                    if kind == Dog { -5 } else { 4 },
                    fur,
                );
                if kind == Wolf {
                    self.line(a - w * f, y - 1, -tail * f, 4, fur)
                }
                let x = a + (w + 2) * f;
                let v = y - if p.dead {
                    0
                } else if kind == Deer {
                    13
                } else {
                    h / 2
                };
                if p.missing & 4 == 0 {
                    for j in -2..=2 {
                        self.line(a + (w - 4) * f + j, y, x - a - (w - 4) * f, v - y, fur)
                    }
                    self.oval(x, v, h.min(6), h.min(5), fur, 256);
                    self.rect(x + f * h.min(6) - 2, v, 5, 3, fur);
                    self.rect(x + f * (h.min(6) + 2) - 1, v, 2, 2, INK);
                    if !p.dead {
                        self.line(x - 2 * f, v - 2, -f, -h.min(6), fur);
                        self.rect(
                            x + f - 1,
                            v - 2,
                            2,
                            2,
                            if p.infected { 0xe6ff6b } else { INK },
                        );
                        if kind == Boar {
                            self.line(x + 4 * f, v + 4, 4 * f, -4, 0xe9d7ae)
                        }
                        if kind == Deer {
                            for k in [-1, 1] {
                                self.line(x, v - 3, k * 4, -8, 0xbaa78a);
                                self.line(x + k * 2, v - 7, k * 5, -2, 0xbaa78a)
                            }
                        }
                    }
                } else {
                    self.rect(a + w * f - 2, y - 3, 4, 6, 0x842232)
                }
                if p.infected || p.damage > 0. {
                    for j in 0..4 {
                        self.line(
                            a - w / 2 + 3 * j,
                            y - h / 2,
                            -2,
                            h / 2,
                            if j % 2 == 0 { 0x852733 } else { 0x411c27 },
                        )
                    }
                }
                return;
            }
        }
        if p.dead {
            self.oval(a, p.b, 21, 5, INK, 180);
            if p.missing & 4 == 0 {
                self.oval(a + 12, p.b - 2, 7, 5, 0x795447, 256);
            } else {
                self.oval(a + 11, p.b, 6, 3, 0x751929, 210);
            }
            self.rect(a - 17, p.b - 4, 27, 6, 0x422c35);
            return;
        }
        if id == 13 || p.missing & 2 != 0 {
            let reach = (step * 5.) as i32;
            self.oval(a, b, 17, 4, INK, 145);
            self.oval(a, b - 5, 12, 6, 0x683e38, 256);
            if p.missing & 4 != 0 {
                return;
            }
            self.oval(a + 10 * f, b - 10, 6, 6, 0x92a381, 256);
            self.dot(a + 13 * f, b - 11, ROSE);
            for s in [-1, 1] {
                if id == 24 || p.missing & 1 != 0 && s == 1 {
                    continue;
                }
                let arm = 12 + s * reach + (p.attack * 6.) as i32;
                self.line(a + 5 * f, b - 8 + s * 2, arm * f, 6, 0xa48264);
                self.rect(a + (5 + arm) * f - 1, b - 3 + s * 2, 4, 3, 0x85413a);
            }
            if p.damage > 0. {
                self.rect(a - 4, b - 9, 6, 3, 0x962f38);
            }
            return;
        }
        if id == 10 + crate::world::Species::Deer as usize {
            if !p.no_shadow {
                self.oval(a, b + 1, 19, 4, INK, 140);
            }
            let ground = b;
            let b = b - if p.moving {
                (cycle.abs() * 3.) as i32
            } else {
                0
            };
            for k in [-1, 1] {
                for s in [-1, 1] {
                    let beat = (k * s) as f32;
                    let hip = a + f * (s * 8 + k * 2);
                    let foot = hip + f * (step * beat * 7.) as i32;
                    let y = ground - (cycle * beat * 5.).max(0.) as i32 - (1 - k);
                    let knee = (hip + foot) / 2 + f * s * 2;
                    let shade = if k < 0 { 0x593e35 } else { 0xb87e52 };
                    for i in 0..2 {
                        self.line(hip + i, b - 14, knee - hip, 7, shade);
                        self.line(knee + i, b - 7, foot - knee, y - b + 7, shade);
                    }
                    self.rect(foot - 1, y, 4, 2, INK);
                }
            }
            self.line(a - 12 * f, b - 16, -4 * f, -4, 0xe6cda1);
            self.oval(a, b - 15, 14, 7, 0x9c6243, 256);
            self.oval(a, b - 12, 9, 3, 0xdeb681, 256);
            for j in 0..6 {
                self.line(a + 8 * f + j - 3, b - 16, 6 * f, -12, 0xa36b46);
            }
            self.oval(a + 16 * f, b - 28, 6, 4, 0xc79060, 256);
            self.dot(a + 18 * f, b - 29, INK);
            self.rect(a + 21 * f - 1, b - 28, 3, 2, INK);
            self.line(a + 13 * f, b - 30, -5 * f, -3, 0xcd9666);
            if p.damage > 0. {
                self.line(a + 3 * f, b - 18, 2 * f, 5, 0x702d2b);
            }
            for s in [-1, 1] {
                self.line(a + 14 * f, b - 31, 4 * s, -7, 0xd3bd9b);
                self.line(a + 14 * f + 2 * s, b - 35, 0, -4, 0xd3bd9b);
            }
            return;
        }
        if id == 26 {
            self.glow(a, b - 20, 29, 32, 0x83f044, 110);
        }
        if !p.ghost && !p.no_shadow {
            self.oval(a, p.b, 13, 4, INK, 161);
            let sun = (a + 197).rem_euclid(127) - 63;
            for j in 0..24 {
                let d = sun * j / 72;
                let w = if j < 9 {
                    3
                } else if j < 18 {
                    7
                } else {
                    5
                };
                for k in -w..=w {
                    self.tint(a + d + k, p.b + j / 2, 0x050816, 143 - j * 3)
                }
            }
        }
        let jacket = match id {
            0 => 0x258e8d,
            1 => 0xc35634,
            2 => 0x987698,
            3 => 0xc3cdbe,
            4 => 0x53546a,
            5 => 0x83943f,
            6 => 0x863837,
            7 => 0x445266,
            8 => 0x95624c,
            10 => 0x60716a,
            11 => 0xad4341,
            12 => 0x484459,
            13 => 0x634134,
            15 => 0x514461,
            17 => 0x393246,
            18 => 0x839f9a,
            20 => 0x6b4946,
            21 => 0x416078,
            22 => 0x79613c,
            23 => 0x817565,
            14 | 19 => 0xb97b2b,
            16 => 0x4d684d,
            _ => 0x76505a,
        };
        let jacket = if p.wounded { 0xdb5845 } else { jacket };
        let seam = mix(jacket, INK, 105);
        let edge = mix(jacket, 0xfff1ba, 110);
        let hair = match id {
            0 => 0x392838,
            1 => 0x7f3f26,
            2 | 5 => 0x995231,
            3 | 4 => 0x565160,
            _ => 0x292331,
        };
        let skin = if zombie {
            [0x869b7e, 0xb39d85, 0x78908b][id % 3]
        } else {
            match id {
                4 | 7 | 21 => 0x995948,
                2 | 6 | 22 => 0xc78056,
                _ => 0xe0996d,
            }
        };
        let shade = mix(skin, 0x481f31, 90);
        let lit = mix(skin, 0xffedb2, 138);
        let hip = b - 13 + bob + if p.sneak { 5 } else { 0 };
        let lean = if p.sneak || zombie {
            3 * f
        } else if p.running {
            2 * f
        } else {
            0
        };
        let chest = a + lean;
        let shoulder = hip - 11;
        let arc = (p.vault * std::f32::consts::PI).sin();
        let lift = if p.height > 0 { 4 } else { 0 };
        for s in [-1, 1] {
            let k = s as f32;
            let stride = (step * k * if p.running { 7. } else { 5. }) as i32;
            let foot =
                a + (arc * (s * 8) as f32) as i32 + s * 3 + if side { stride * f } else { 0 };
            let y = b - (arc * (6 + s * 3) as f32) as i32 - (cycle * k * 4.).max(0.) as i32 - lift
                + if side { 0 } else { stride / 2 };
            let knee = (a + s * 3 + foot) / 2 + if p.sneak { f * 3 } else { 0 };
            let mid = (hip + y) / 2;
            for r in -3i32..=3 {
                let c = if r.abs() == 3 {
                    INK
                } else if r == -2 {
                    0x52667a
                } else if s < 0 {
                    0x23334a
                } else {
                    0x324761
                };
                self.line(a + 3 * s + r, hip - 1, knee - a - 3 * s, mid - hip + 1, c);
                self.line(knee + r, mid, foot - knee, y - mid - 2, c)
            }
            self.rect(knee - 2, mid, 5, 2, 0x172637);
            self.rect(foot - 3, y - 4, 7, 5, INK);
            self.rect(foot - 2, y - 4, 5, 2, 0x795449);
            self.rect(foot - 3 + f, y - 2, 7, 2, 0x352733);
            self.rect(foot - 3 + f, y, 7, 1, 0xb29871)
        }
        if side && !zombie {
            self.rect(chest - 10 * f - 3, shoulder - 3, 7, 15, INK);
            self.rect(chest - 10 * f - 2, shoulder - 2, 5, 11, 0x784b33);
            self.rect(chest - 10 * f - 2, shoulder, 5, 2, 0xbc8f53)
        }
        self.patch(
            chest,
            hip - 16,
            f,
            &COAT,
            [INK, seam, jacket, edge, 0x172331, 0, 0, 0, 0, 0],
        );
        if back && !zombie {
            self.rect(chest - 6, shoulder - 2, 13, 14, INK);
            self.rect(chest - 5, shoulder - 1, 11, 12, 0x81573d);
            self.rect(chest - 5, shoulder - 1, 11, 3, 0xc08b4c);
            self.rect(chest - 4, shoulder + 5, 9, 5, 0x452e2d);
            self.rect(chest - 3, shoulder + 5, 7, 1, 0xe3a85a)
        } else {
            self.rect(chest + 3 * f, shoulder + 2, 3, 2, 0xfed47c);
            self.rect(chest - 2 * f, shoulder, 1, 9, edge)
        }
        for s in [-1, 1] {
            if id == 24 || p.missing & 1 != 0 && s == 1 {
                self.rect(chest + s * 7 - 1, shoulder, 3, 4, 0x822c37);
                continue;
            }
            let swing = if side {
                (-step * s as f32 * 5.) as i32
            } else {
                0
            };
            let weapon = s == f && p.weapon.is_some();
            let reach = if weapon {
                if p.gun {
                    9
                } else {
                    (p.attack * 12.) as i32
                }
            } else if zombie {
                5
            } else {
                0
            };
            let hx = chest + s * 8 + swing + f * reach;
            let hy = if p.vault > 0. {
                shoulder - 6 + (p.vault * 22.) as i32
            } else if p.healing {
                shoulder + 4
            } else if weapon {
                shoulder + 2 - (p.attack * 3.) as i32
            } else if zombie {
                shoulder + 4
            } else {
                hip - 1 - (step * s as f32 * 3.) as i32
            };
            let sx = chest + s * 7;
            for r in -3i32..=3 {
                let c = if r.abs() == 3 {
                    INK
                } else if r == -2 {
                    edge
                } else if r > 0 {
                    seam
                } else {
                    jacket
                };
                self.line(sx + r, shoulder, hx - sx, hy - shoulder, c)
            }
            self.rect(hx - 2, hy - 1, 5, 5, INK);
            self.rect(hx - 1, hy, 3, 3, skin);
            if weapon {
                if p.gun {
                    self.rect(hx - 2, hy - 4, 5, 6, INK);
                    let len = match p.weapon {
                        Some(Item::Rifle) => 26,
                        Some(Item::Shotgun) => 20,
                        Some(Item::Pocket) => 6,
                        Some(Item::Compact) => 8,
                        _ => 10,
                    };
                    let dx = (p.dx * len as f32) as i32;
                    let dy = (p.dz * len as f32 * 0.71) as i32
                        + if p.flash {
                            -4
                        } else if p.reload {
                            7
                        } else {
                            0
                        };
                    self.rect(hx - 2, hy - 1, 4, 6, 0x50342f);
                    self.line(hx, hy - 5, dx, dy, 0x334153);
                    self.line(hx, hy - 2, dx * 2 / 3, dy * 2 / 3, 0x546077);
                    self.rect(hx + dx - f, hy - 6 + dy, 2, 4, INK);
                    self.rect(
                        hx + 2 * f - 1,
                        hy - 5,
                        3,
                        3,
                        if p.weapon == Some(Item::Revolver) {
                            0xd3ac71
                        } else {
                            0x818b99
                        },
                    );
                    if p.reload {
                        self.rect(
                            hx - 2,
                            hy + 4 + (t * 9.).sin().abs().mul_add(5., 0.) as i32,
                            4,
                            6,
                            0x667687,
                        );
                    }
                    if len > 10 {
                        for j in 0..4 {
                            self.line(
                                hx - 10 * f,
                                hy - 1 + j,
                                17 * f,
                                -3,
                                if j == 0 { 0xd49a59 } else { 0x834126 },
                            )
                        }
                    }
                    self.line(hx, hy - 4, dx, dy, 0xacb3ae);
                    self.line(hx, hy - 3, dx, dy, INK);
                    if len == 20 {
                        self.line(hx, hy - 2, dx, dy, 0x566678)
                    }
                    if p.flash {
                        self.glow(hx + dx, hy - 4 + dy, 21, 22, 0xff9b32, 203);
                        self.line(hx + dx, hy - 4 + dy, dx / 2, dy / 2, 0xfffcd8)
                    }
                } else {
                    let knife = p.weapon == Some(Item::Knife);
                    let arc = if knife {
                        match p.swing {
                            1 => -1.4 + p.attack * 2.,
                            2 => 1.2 - p.attack * 2.3,
                            _ => -0.9 + p.attack,
                        }
                    } else {
                        -1.3 + p.attack * 1.8
                    };
                    let len = if knife { 10. } else { 19. };
                    let (dx, dy) = (f * (len * arc.cos()) as i32, (len * arc.sin()) as i32);
                    let wood = matches!(p.weapon, Some(Item::Bat | Item::Hammer));
                    self.line(hx, hy, dx, dy, if wood { 0xce9259 } else { 0xc8d6d4 });
                    self.line(
                        hx + 1,
                        hy + 1,
                        dx,
                        dy,
                        if wood { 0x77402c } else { 0x687689 },
                    );
                    if p.weapon == Some(Item::Hammer) {
                        self.rect(hx + dx - 4, hy + dy - 1, 9, 5, 0x83909c);
                    }
                    if p.weapon == Some(Item::Bat) {
                        self.line(hx + dx / 2, hy + dy / 2 - 1, dx / 2, dy / 2, 0xe9b572);
                    }
                }
            }
        }
        if p.missing & 4 != 0 {
            self.rect(chest - 3, shoulder - 4, 6, 4, 0x902337);
            return;
        }
        let head = chest + if side { f * 2 } else { 0 };
        let top = hip - 29 + if zombie { 3 } else { 0 };
        self.patch(
            head,
            top,
            f,
            &HEAD,
            [
                INK,
                mix(hair, INK, 96),
                hair,
                mix(hair, 0xffbd79, 45),
                0x68422f,
                0x512937,
                shade,
                skin,
                lit,
                0,
            ],
        );
        if back {
            self.rect(head - 6, top + 6, 13, 6, hair);
            self.rect(head - 5, top + 11, 11, 2, mix(hair, INK, 78));
            self.rect(head - 4, top + 13, 9, 2, seam)
        } else if side {
            self.rect(head - 4 * f - 2, top + 6, 5, 5, hair);
            self.rect(head + 7 * f, top + 10, 2, 2, lit);
            self.rect(head + 4 * f, top + 9, 2, 2, INK);
            self.dot(head + 5 * f, top + 9, if zombie { ROSE } else { SUN })
        }
        if id == 1 || id == 7 {
            self.rect(head - 7, top + 2, 15, 5, 0x672127);
            self.rect(head - 6, top + 2, 12, 3, 0xbc3e31);
            self.rect(head - 4, top + 2, 7, 1, 0xf27043);
            self.rect(head - 7 + f * 3, top + 6, 15, 2, 0x441726)
        }
        if id == 2 || id == 5 {
            self.rect(head - 8 * f - 2, top + 5, 4, 13, hair);
            self.rect(head - 8 * f - 1, top + 6, 1, 10, 0xba7748)
        }
        // Clothing, equipment and alternating silhouettes.
        if !back && !zombie && (t * 1.4 + id as f32 * 1.7) % 6. < 0.13 {
            self.rect(head - 3, top + 10, 9, 1, shade)
        }
        if matches!(id, 4 | 8 | 20 | 22) {
            self.rect(head - 5, top + 12, 11, 2, hair);
            self.rect(head - 3, top + 14, 7, 1, hair)
        }
        if matches!(id, 3 | 18) {
            self.rect(chest + 2, shoulder + 3, 5, 5, 0xece0c8);
            self.rect(chest + 4, shoulder + 3, 1, 5, ROSE);
            self.rect(chest + 2, shoulder + 5, 5, 1, ROSE);
            if !back {
                self.rect(head - 5, top + 11, 12, 3, 0x95c3b8)
            }
        }
        if matches!(id, 14 | 16 | 19 | 21) {
            let hat = if id == 19 { 0xd39730 } else { 0x445859 };
            self.rect(head - 8, top + 2, 17, 5, INK);
            self.rect(head - 6, top, 13, 6, hat);
            self.rect(head - 8, top + 5, 17, 2, hat);
            self.rect(head - 5, top + 1, 9, 1, edge);
            self.rect(chest - 6, hip - 6, 13, 2, SUN);
            self.rect(chest - 6, hip - 3, 13, 2, INK)
        }
        if id == 1 || id == 6 || id == 22 {
            self.line(chest - 5 * f, shoulder - 1, 10 * f, 11, INK);
            self.line(chest - 4 * f, shoulder - 1, 10 * f, 11, 0xc49d69);
            self.rect(chest + 3 * f - 2, hip - 5, 6, 5, 0x412936);
            self.rect(chest + 3 * f - 1, hip - 5, 4, 2, 0xb78148)
        }
        if id == 0 || id == 1 {
            self.rect(chest - 6, hip - 1, 13, 2, INK);
            self.rect(chest - 1, hip - 1, 3, 2, 0xbe9862);
            if back {
                self.rect(chest - 3, shoulder + 1, 7, 2, edge);
                self.rect(chest + 2, shoulder + 4, 2, 5, 0xc59762)
            }
        }
        if id == 0 {
            for j in 0..9 {
                let d = (j as f32 * (if p.running { 1.7 } else { 0.9 })) as i32;
                let y = hip - 16 + j / 2 + (t * 6. + j as f32 * 0.5).sin().round() as i32;
                self.rect(chest - (6 + d) * f, y, 2, 3, 0xaa4323);
                self.dot(chest - (6 + d) * f, y, SUN)
            }
            self.rect(chest - 6, hip - 16, 12, 2, 0xe89335);
            self.rect(chest - 5, hip - 15, 9, 2, 0x9d4928);
            self.rect(chest - 6 * f, hip - 14, 2, 5, 0xffbe52)
        }
        if id == 25 {
            for k in -2..=2 {
                let x = chest + k * 3;
                self.rect(x, shoulder, 3, 8, 0x649dc2);
                self.line(x, shoulder + 7, 2, -10 + k, 0xc0ecff);
            }
        }
        if id == 26 {
            for k in 0..4 {
                self.rect(chest - 5 + k * 3, shoulder + k % 2 * 4, 2, 3, 0xc1f741);
            }
        }
        if p.damage > 0. {
            self.line(head + f, top + 9, 3 * f, 3, 0x922936);
            self.rect(chest - 4, shoulder + 3, 3, 2, 0x782738);
        }
        if p.damage > 25. {
            self.line(chest - 5, hip - 3, 7, -4, INK);
            self.line(chest - 5, hip - 2, 5, -3, 0xbc5943);
            self.rect(head + f * 3, top + 11, 2, 4, 0x812734);
        }
        if p.damage > 60. {
            self.rect(chest + 2, shoulder + 2, 4, 7, 0x671c2f);
            self.line(chest + 3, shoulder + 7, 1, 4, ROSE);
        }
        if zombie {
            self.rect(head + f * 3, top + 12, 3, 3, 0x80333b);
            self.rect(chest - 3, hip - 8, 3, 5, 0x642432);
            self.dot(head + f * 4, top + 10, ROSE)
        }
    }
}
