use super::*;
use crate::districts::SIGNS;
impl Art {
    pub(super) fn wreckage(&mut self, a: i32, b: i32, n: i32, r: i32) {
        let seed = hash(n * 419 + r * 311);
        let light = [0xf49052, 0x68bbc6, 0xd44742, 0xeec379][(seed % 4) as usize];
        // Broken storefronts and cross-braced windows, clear of the central door.
        for k in [70, 148] {
            if (seed + k) % 3 == 0 {
                continue;
            }
            self.rect(a + k - 1, b - 114, 27, 33, 0x111924);
            for j in 0..11 {
                let h = hash(seed + j);
                self.line(a + k + j * 2, b - 113, h % 4, h % 10, 0x45616b)
            }
            for (y, d) in [(105, 9), (88, -12)] {
                for t in 0..5 {
                    self.line(
                        a + k - 4,
                        b - y + t,
                        34,
                        d,
                        if t == 0 { 0xa07850 } else { 0x624435 },
                    )
                }
                self.dot(a + k, b - y + 3, INK);
                self.dot(a + k + 25, b - y + d + 1, INK)
            }
        }
        if seed % 3 == 0 {
            self.rect(a + 49, b - 152, 136, 19, 0x13212b);
            self.sign(a + 55, b - 146, "EVACUATE", ROSE, 1);
            self.sign(a + 124, b - 146, "ZONE", SUN, 1);
            for k in 0..8 {
                self.line(a + 50 + k * 17, b - 137, 6, 3, 0xa9703a)
            }
        }
        for j in 0..29 {
            let h = hash(seed + j * 3);
            let u = a + 51 + h % 134;
            let v = b - 27 + h / 23 % 76;
            self.rect(u, v, h % 5 + 1, 2, INK);
            self.rect(
                u,
                v - 1,
                h % 4 + 1,
                1,
                if j % 4 == 0 { 0x998d77 } else { 0x4d494c },
            );
        }
        if seed % 4 == 2 {
            self.oval(a + 75, b + 26, 17, 5, 0x59232a, 155);
            for j in 0..15 {
                self.dot(a + 75 + j * 2, b + 26 - j / 2, 0x722f31)
            }
        }
        let center = n * 236 + 113;
        if seed % 3 == 1
            && Self::parking(n, r).is_none()
            && (r != 0 || (center - x(crate::world::VEHICLE_X)).abs() > 110)
            && crate::world::DOORS
                .iter()
                .all(|&gate| (center - x(gate)).abs() > 80)
        {
            for j in 0..2 {
                let u = a + 75 + 75 * j;
                self.rect(u - 1, b + 26, 3, 17, INK);
                self.rect(u - 4, b + 42, 10, 2, INK)
            }
            self.rect(a + 75, b + 27, 76, 6, 0xb37738);
            for k in 0..9 {
                for t in 0..3 {
                    self.line(a + 76 + k * 8 + t, b + 27, 4, 5, INK)
                }
            }
        }
        self.glow(a + 115, b - 65, 42, 21, light, 54);
        if r > 0 {
            let s = SIGNS[r as usize];
            self.rect(a + 48, b - 152, 140, 22, 0x101825);
            self.sign(a + 118 - s.len() as i32 * 6, b - 148, s, light, 2)
        }
    }
    pub(super) fn tunnels(&mut self, ox: i32, oy: i32) {
        for j in 0..self.h {
            let v = j - oy;
            let r = (-(v as f32) / 305.47).round().clamp(0., 29.) as i32;
            let dy = v - z(-800. * r as f32);
            let color = [0x244344, 0x293c4e, 0x3d3b38, 0x273e36][r as usize % 4];
            for i in 0..self.w {
                let u = i - ox;
                let dx = (u + 118).rem_euclid(236) - 118;
                let h = hash(u + v * 997);
                let inside = dy.abs() < 57 || dx.abs() < 39 && v <= 0 && v >= z(-23200.);
                let mut c = if inside {
                    if dy.abs() < 16 || dx.abs() < 10 {
                        mix(color, 0x69b9ab, h % 47)
                    } else if (u % 12 == 0 || v % 8 == 0) && h % 5 != 1 {
                        0x14252b
                    } else {
                        mix(0x455051, INK, h % 98)
                    }
                } else {
                    mix(INK, 0x313646, h % 52)
                };
                if inside && (dy.abs() == 17 && dx.abs() > 12 || dx.abs() == 11 && dy.abs() > 18) {
                    c = 0x748078
                }
                if !inside && dy < -55 && dy > -106 {
                    c = if v % 6 == 0 || (u + v / 6 % 2 * 9) % 18 == 0 {
                        0x16232a
                    } else {
                        mix(color, INK, h % 86)
                    }
                }
                self.dot(i, j, c)
            }
        }
        for r in 0..30 {
            let b = oy + z(-800. * r as f32);
            if b < -75 || b > self.h + 310 {
                continue;
            }
            for n in -2..16 {
                let a = ox + n * 236;
                if a < -260 || a > self.w + 80 {
                    continue;
                }
                let lamp = if (n + r) % 3 == 0 { 0xf6a034 } else { TEAL };
                for k in [0, 13] {
                    self.rect(a + 39, b - 93 + k, 159, 10, INK);
                    self.rect(a + 39, b - 92 + k, 159, 6, 0x704d39);
                    self.rect(a + 39, b - 91 + k, 159, 2, 0xa66e4c);
                    for i in 0..5 {
                        self.rect(a + 44 + i * 34, b - 94 + k, 3, 12, 0x303839)
                    }
                }
                self.rect(a + 80, b - 67, 70, 12, INK);
                self.sign(
                    a + 85,
                    b - 65,
                    ["VALVE", "DRAIN", "PUMP", "FILTER"][r as usize % 4],
                    lamp,
                    1,
                );
                self.rect(a + 124, b - 64, 20, 3, lamp);
                self.glow(a + 135, b - 58, 61, 58, lamp, 110);
                if r < 29 {
                    for d in [-1, 1] {
                        self.rect(a + 42 * d, b - 247, 4, 190, 0x5c483d);
                        self.rect(a + 41 * d, b - 247, 1, 190, 0x946446);
                        for k in 0..8 {
                            self.rect(a + 42 * d - 1, b - 240 + k * 24, 6, 4, INK)
                        }
                    }
                    self.glow(a, b - 144, 40, 62, lamp, 62)
                }
                for k in 0..26 {
                    let s = hash(n * 175 + r * 85 + k);
                    self.rect(a + s % 233, b - 12 + s / 32 % 25, s % 13 + 1, 1, 0x46716a)
                }
            }
        }
    }
    pub(super) fn shop(&mut self, ox: i32, oy: i32, id: u8) {
        let k = (id - 2) as usize % 5;
        let hue = [0x804442, 0x377575, 0x735538, 0x374964, 0x536141][k];
        self.rect(ox - 125, oy - 118, 250, 182, 0x11141f);
        self.rect(ox - 118, oy - 112, 236, 165, hue);
        for y in 0..14 {
            for j in 0..19 {
                self.rect(
                    ox - 114 + j * 12,
                    oy - 55 + y * 8,
                    11,
                    7,
                    mix(hue, 0x252936, hash(y * 78 + j) % 128 + 60),
                )
            }
        }
        self.rect(ox - 41, oy - 105, 82, 19, INK);
        self.sign(
            ox - 36,
            oy - 99,
            ["DINER", "PHARMACY", "REPAIR", "POLICE", "GROCERY"][k],
            SUN,
            1,
        );
        for x in [-107, 51] {
            self.rect(ox + x, oy - 102, 57, 46, INK);
            for y in 0..3 {
                for j in 0..9 {
                    let s = hash(j + y * 737 + x + id as i32);
                    self.rect(
                        ox + x + j * 6 + 2,
                        oy - 95 + y * 13,
                        4,
                        8,
                        mix(hue, SUN, s % 160),
                    )
                }
                self.rect(ox + x, oy - 87 + y * 13, 57, 2, 0x895c40)
            }
        }
        for x in [-81, 76] {
            self.rect(ox + x, oy - 113, 19, 3, SUN);
            self.glow(ox + x, oy - 88, 52, 63, SUN, 85)
        }
        self.rect(ox - 21, oy + 42, 42, 15, INK);
        self.sign(ox - 12, oy + 46, "EXIT", TEAL, 1);
    }
    pub(super) fn title_pair(&mut self, t: f32) {
        // Headlights sweep behind the pair; broken ripples catch the light.
        let sweep = ((t * 31.) % 650.) as i32 - 90;
        self.glow(sweep, 124, 97, 43, 0x9ddae0, 74);
        self.glow(
            361,
            153,
            101,
            87,
            0xed8948,
            66 + (t * 2.1).sin().mul_add(12., 0.) as i32,
        );
        for n in 0..32 {
            let seed = hash(91 * n);
            let y = 191 + seed % 64;
            let x = sweep + (seed / 89) % 55 - 27 + ((t * 2. + n as f32).sin() * 7.) as i32;
            for k in 0..3 + seed % 17 {
                self.tint(x + k, y, 0xb0dfdf, 72);
            }
        }
        for (id, a, b, d) in [(1, 298, 192, -0.65), (0, 381, 209, 0.65)] {
            let breath = t * 1.65 + id as f32 * 2.4;
            let a = a + (breath.sin() * 1.8).round() as i32;
            let mut layer = Art::new(68, 66);
            layer.p.fill(0xff000000);
            layer.actor(
                Person {
                    a: 34,
                    b: 48,
                    id,
                    dx: d,
                    dz: 0.4,
                    ..Default::default()
                },
                t,
            );
            self.oval(a, b, 45, 9, INK, 195);
            for y in 0..49 {
                for u in 0..68 {
                    let c = layer.get(u, y);
                    if c == 0xff000000 {
                        continue;
                    }
                    self.rect(a + (u - 34) * 3, b + (y - 48) * 3, 3, 3, c);
                    if y >= 34 {
                        let q = (t * 3. + y as f32).sin() * 2.;
                        for j in 0..3 {
                            self.tint(a + (u - 34) * 3 + j + q as i32, b + 4 + (48 - y) * 2, c, 65)
                        }
                    }
                }
            }
        }
    }
}
