//! Low-resolution orthographic stage. The world plane and vertical axis project at 45 degrees.
use crate::{
    controls::{Page, Session},
    items::Item,
    sim::Action,
    world::{Kind, Species, State, PLATFORMS},
};
#[path = "actors.rs"]
mod actors;
use actors::Person;
#[path = "scenery.rs"]
mod scenery;
#[path = "stage.rs"]
mod stage;
pub(crate) use stage::Stage;
const W: i32 = 480;
const H: i32 = 270;
const INK: u32 = 0x0a101e;
const SUN: u32 = 0xffdc8d;
const TEAL: u32 = 0x6af1dd;
const ROSE: u32 = 0xff5b56;
fn x(v: f32) -> i32 {
    (v * 0.54).round() as i32
}
fn z(v: f32) -> i32 {
    (v * 0.54 * std::f32::consts::FRAC_1_SQRT_2).round() as i32
}
fn mix(a: u32, b: u32, k: i32) -> u32 {
    let k = k.clamp(0, 256) as u32;
    let l = 256 - k;
    ((((a & 0xff00ff) * l + (b & 0xff00ff) * k) >> 8) & 0xff00ff)
        | ((((a & 0xff00) * l + (b & 0xff00) * k) >> 8) & 0xff00)
}
fn hash(i: i32) -> i32 {
    let n = (i as u32).wrapping_mul(2654435761);
    ((n ^ (n >> 15)).wrapping_mul(2246822519) >> 10) as i32
}
#[test]
fn parking_clearance() {
    let mut parked = 0;
    for lane in 0..30 {
        for n in -3..17 {
            if let Some((cx, dy, _)) = Art::parking(n, lane) {
                parked += 1;
                assert!(dy - 39 >= -20 && dy + 19 < 56);
                assert!(crate::world::DOORS
                    .iter()
                    .all(|&gate| (cx - x(gate)).abs() > 63 + 29));
                assert!(lane != 0 || (cx - x(crate::world::VEHICLE_X)).abs() > 126);
            }
        }
    }
    assert!(parked > 0);
}
struct Art {
    w: i32,
    h: i32,
    p: Vec<u32>,
    powered: bool,
}
impl Art {
    fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            powered: true,
            p: vec![INK; (w * h) as usize],
        }
    }
    fn dot(&mut self, a: i32, b: i32, c: u32) {
        if a >= 0 && b >= 0 && a < self.w && b < self.h {
            self.p[(a + b * self.w) as usize] = c
        }
    }
    fn get(&self, a: i32, b: i32) -> u32 {
        if a >= 0 && b >= 0 && a < self.w && b < self.h {
            self.p[(a + b * self.w) as usize]
        } else {
            INK
        }
    }
    fn tint(&mut self, a: i32, b: i32, c: u32, k: i32) {
        self.dot(a, b, mix(self.get(a, b), c, k))
    }
    fn rect(&mut self, a: i32, b: i32, w: i32, h: i32, c: u32) {
        let l = a.max(0);
        let r = (a + w).min(self.w);
        if r <= l {
            return;
        }
        for j in b.max(0)..(b + h).min(self.h) {
            self.p[(l + j * self.w) as usize..(r + j * self.w) as usize].fill(c)
        }
    }
    fn line(&mut self, a: i32, b: i32, dx: i32, dy: i32, c: u32) {
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.dot(a + dx * i / n, b + dy * i / n, c)
        }
    }
    fn oval(&mut self, a: i32, b: i32, w: i32, h: i32, c: u32, k: i32) {
        for j in -h..=h {
            let d = (w as f32 * (1. - (j as f32 / (h as f32 + 0.3)).powi(2)).sqrt()) as i32;
            for i in -d..=d {
                self.tint(a + i, b + j, c, k)
            }
        }
    }
    fn glow(&mut self, a: i32, b: i32, w: i32, h: i32, c: u32, k: i32) {
        if !self.powered {
            return;
        }
        for j in -h..=h {
            for i in -w..=w {
                let radius = 256 - i * i * 256 / (w * w) - j * j * 256 / (h * h);
                if radius > 0 {
                    self.tint(a + i, b + j, c, radius * radius * k / 65536)
                }
            }
        }
    }
    fn sign(&mut self, a: i32, b: i32, s: &str, c: u32, scale: i32) {
        for (n, l) in s.chars().enumerate() {
            let bits = match l {
                'A' => [14, 17, 17, 31, 17, 17, 17],
                'B' => [30, 17, 17, 30, 17, 17, 30],
                'C' => [15, 16, 16, 16, 16, 16, 15],
                'D' => [30, 17, 17, 17, 17, 17, 30],
                'E' => [31, 16, 16, 30, 16, 16, 31],
                'F' => [31, 16, 16, 30, 16, 16, 16],
                'G' => [15, 16, 16, 23, 17, 17, 15],
                'H' => [17, 17, 17, 31, 17, 17, 17],
                'I' => [14, 4, 4, 4, 4, 4, 14],
                'J' => [7, 2, 2, 2, 2, 18, 12],
                'K' => [17, 18, 20, 24, 20, 18, 17],
                'L' => [16, 16, 16, 16, 16, 16, 31],
                'M' => [17, 27, 21, 21, 17, 17, 17],
                'N' => [17, 25, 25, 21, 19, 19, 17],
                'O' => [14, 17, 17, 17, 17, 17, 14],
                'Q' => [14, 17, 17, 17, 21, 18, 13],
                'P' => [30, 17, 17, 30, 16, 16, 16],
                'R' => [30, 17, 17, 30, 20, 18, 17],
                'S' => [15, 16, 16, 14, 1, 1, 30],
                'T' => [31, 4, 4, 4, 4, 4, 4],
                'U' => [17, 17, 17, 17, 17, 17, 14],
                'V' => [17, 17, 17, 17, 17, 10, 4],
                'W' => [17, 17, 17, 21, 21, 27, 17],
                'X' => [17, 17, 10, 4, 10, 17, 17],
                'Y' => [17, 17, 10, 4, 4, 4, 4],
                'Z' => [31, 1, 2, 4, 8, 16, 31],
                '2' => [14, 17, 1, 2, 4, 8, 31],
                '4' => [2, 6, 10, 18, 31, 2, 2],
                '+' => [0, 4, 4, 31, 4, 4, 0],
                _ => [0; 7],
            };
            for (j, r) in bits.iter().enumerate() {
                for i in 0..5 {
                    if r & (16 >> i) != 0 {
                        self.rect(
                            a + (n as i32 * 6 + i) * scale,
                            b + j as i32 * scale,
                            scale,
                            scale,
                            c,
                        )
                    }
                }
            }
        }
    }
    fn tree(&mut self, a: i32, b: i32, seed: i32) {
        self.oval(a + 6, b, 20, 5, INK, 165);
        self.rect(a - 3, b - 51, 7, 51, 0x101b24);
        self.rect(a - 2, b - 45, 2, 41, 0x44403c);
        for i in 0..14 {
            let d = hash(seed + i) % 65 - 32;
            self.line(a, b - 20 - i, d, -32, 0x111824);
            self.line(a + 1, b - 19 - i, d, -32, 0x111824)
        }
        for i in 0..95 {
            let j = hash(i + seed);
            let dx = j % 69 - 34;
            let dy = (j / 100) % 42 - 24 + dx.abs() / 3;
            let c = [0x11242a, 0x163039, 0x244339, 0x2f5343, 0x476348, 0x836335]
                [((i / 24) + (j % 3)).min(5) as usize];
            let y = b - 61 + dy;
            self.oval(a + dx, y, 9, 6, c, 256);
            for k in 0..12 {
                let f = hash(j + k);
                self.rect(
                    a + dx + f % 23 - 11,
                    y - 6 + f / 27 % 9,
                    2 + f % 3,
                    1 + f % 2,
                    mix(c, SUN, if f % 5 == 0 { 70 } else { 19 }),
                )
            }
        }
    }
    fn building(&mut self, a: i32, b: i32, n: i32) {
        let tone = [0x54323a, 0x1f3c44, 0x363747, 0x49343c][n.rem_euclid(4) as usize];
        let neon = match n.rem_euclid(4) {
            0 => ROSE,
            1 => TEAL,
            2 => SUN,
            _ => 0xff8060,
        };
        self.rect(a, b - 238, 234, 238, tone);
        for r in 0..58 {
            for k in 0..24 {
                let v = hash(n * 10000 + r * 97 + k);
                let c = mix(tone, if v % 4 == 0 { 0x78706c } else { INK }, 18 + v % 74);
                self.rect(a + k * 10 - (r % 2) * 5, b - r * 4 - 4, 9, 3, c)
            }
        }
        self.rect(a, b - 238, 234, 26, INK);
        for j in 0..18 {
            self.rect(
                a + 3 + (17 - j) / 2,
                b - 235 + j,
                219,
                1,
                if j % 6 == 0 { 0x445266 } else { 0x313e50 },
            );
        }
        self.rect(a + 3, b - 217, 224, 2, 0x899397);
        self.rect(a, b - 215, 3, 215, INK);
        self.rect(a + 3, b - 215, 2, 210, 0x817370);
        self.rect(a + 225, b - 215, 9, 215, 0x111928);
        for k in 0..3 {
            let u = a + 24 + k * 69;
            self.rect(u, b - 231, 26, 13, INK);
            self.rect(u + 1, b - 230, 23, 8, 0x6e7a83);
            for j in 0..5 {
                self.rect(u + 3 + j * 4, b - 229, 2, 6, 0x243142);
            }
        }
        for k in 0..5 {
            let u = a + 11 + k * 44;
            for l in 0..2 {
                let v = b - 141 - l * 63;
                let fire = hash(n * 7 + k + l * 73) % 3 == 0;
                self.rect(u - 4, v - 5, 33, 49, 0x111825);
                self.rect(u - 2, v - 3, 29, 43, 0x48505a);
                self.rect(u, v, 25, 38, 0x091321);
                for j in 0..11 {
                    self.rect(u, v + j * 3, 25, 1, 0x172331)
                }
                self.rect(u + 11, v, 3, 39, INK);
                self.rect(u, v + 17, 25, 3, INK);
                self.rect(u - 5, v + 39, 35, 3, 0x687079);
                self.rect(u - 5, v + 42, 35, 3, 0x101923);
                if fire {
                    for i in 0..30 {
                        let h = hash(n * 31 + k * 23 + i) % 26;
                        self.rect(u + i - 3, v - h, 1, h + 5, 0x191d24);
                        self.rect(u + i - 3, v + 2, 1, h, INK)
                    }
                } else {
                    self.line(u + 3, v + 4, 7, 12, 0x536070);
                    self.line(u + 10, v + 16, -6, 13, 0x536070);
                    self.line(u + 10, v + 16, 9, -5, 0x536070);
                    if (n + k + l) % 2 == 0 {
                        for j in 0..5 {
                            self.line(u - 3, v + 17 + j, 32, -9, 0x654e45)
                        }
                    }
                }
            }
        }
        self.rect(a, b - 91, 234, 8, 0x0c1422);
        self.rect(a, b - 92, 234, 2, 0x626172);
        self.rect(a + 4, b - 83, 226, 75, 0x17212a);
        self.rect(a, b - 8, 234, 8, 0x101b29);
        for k in 0..7 {
            let u = a + 8 + k * 31;
            let v = b - 50;
            self.rect(u - 2, v - 2, 31, 44, 0x060f1a);
            self.rect(u, v, 27, 38, 0x0b1420);
            if k != 3 && (n + k) % 3 != 0 {
                for t in 0..3 {
                    for j in 0..5 {
                        self.line(
                            u - 2,
                            v + t * 12 + j,
                            31,
                            6 - t * 5,
                            if j == 0 { 0x977961 } else { 0x544139 },
                        )
                    }
                    self.dot(u + 2, v + t * 12 + 2, INK)
                }
            }
            for j in 0..4 {
                self.line(u + 1 + j, v + 16, -1 + j * 2 + 11, -15, 0x243442)
            }
            self.rect(u, v + 9, 27, 2, 0x18202b);
            self.rect(u + 12, v, 2, 38, 0x16232d);
            if k == 3 {
                self.rect(u, v, 27, 50, 0x0a1522);
                self.rect(u + 2, v + 2, 23, 33, 0x27404a);
                self.rect(u + 3, v + 5, 20, 11, 0x091a22);
                self.sign(u + 4, v + 7, "24", TEAL, 1);
                self.rect(u + 20, v + 24, 2, 7, SUN);
                self.rect(u - 4, b - 4, 35, 3, 0x5b5861);
                self.rect(u - 6, b - 1, 39, 2, 0x878075)
            }
        }
        self.rect(a + 1, b - 85, 232, 26, INK);
        self.rect(a + 3, b - 83, 228, 22, 0x1e2736);
        self.rect(a + 5, b - 82, 224, 1, neon);
        self.rect(a + 5, b - 63, 224, 1, neon);
        let title = match n {
            0 => "MOON DINER",
            1 => "PAWN SHOP",
            -1 => "RECORDS",
            4 | 5 => "+ MEDICAL",
            6 | 7 => "RIVER PORT",
            9.. => "HELIX",
            _ => "MARKET",
        };
        let l = a + 117 - title.len() as i32 * 6;
        let neon = mix(neon, 0x677072, 184);
        self.sign(l + 1, b - 78, title, 0x771d2b, 2);
        self.sign(l, b - 79, title, neon, 2);
        self.sign(l, b - 79, title, mix(neon, 0xfffee3, 117), 2);
        for k in 0..29 {
            let u = a + 2 + k * 8;
            let c = if k % 2 == 0 {
                mix(neon, INK, 93)
            } else {
                0x343140
            };
            self.rect(u, b - 59, 8, 9, c);
            self.rect(u, b - 51, 8, 3, mix(c, INK, 100));
            self.rect(u, b - 58, 8, 1, mix(c, 0xffffff, 40))
        }
        for u in [a + 1, a + 228] {
            self.rect(u, b - 186, 6, 186, INK);
            self.rect(u + 1, b - 186, 2, 186, 0x475560);
            for k in 0..8 {
                self.rect(u - 1, b - 15 - k * 19, 8, 2, 0x15212c)
            }
        }
        for k in 0..56 {
            let h = hash(n * 891 + k);
            let x = a + 4 + h % 223;
            let y = b - 8 - h / 53 % 205;
            self.rect(x, y, 2 + h / 7 % 6, 2, 0x353237);
            if k % 5 == 0 {
                self.line(x, y, -4, 8, INK);
                self.line(x - 4, y + 8, 6, 4, INK);
                self.line(x + 2, y + 12, -3, 11, INK);
            }
            self.rect(x, b + h / 17 % 10, 2 + h % 6, 2, 0x614840)
        }
        for j in 0..17 {
            let w = hash(n + j) % 9;
            self.rect(a + j, b - 113 + w, 1, 92 - w * 4, 0x1d2027)
        }
    }
    fn parking(n: i32, lane: i32) -> Option<(i32, i32, u32)> {
        crate::obstacles::parking(n, lane)
    }
    fn fence_art(&mut self, a: i32, b: i32, mesh: bool) {
        self.oval(a, b, 43, 4, INK, 139);
        if mesh {
            for u in -39i32..40 {
                for v in 1..30 {
                    if (u + v) % 8 == 0 || (u - v) % 8 == 0 {
                        self.dot(
                            a + u,
                            b - v,
                            if (u + v) % 8 == 0 { 0x77838a } else { 0x455666 },
                        )
                    }
                }
            }
            self.rect(a - 40, b - 30, 80, 2, 0x829099);
            self.rect(a - 40, b - 3, 80, 2, 0x40383a);
        } else {
            self.rect(a - 40, b - 25, 80, 23, INK);
            for k in 0..10 {
                let h = 24 + hash(k) % 8;
                let u = a - 40 + k * 8;
                for i in 0..7 {
                    self.line(
                        u + i,
                        b,
                        hash(k) % 5 - 2,
                        -h,
                        if i == 0 {
                            0x896b54
                        } else if k % 2 == 0 {
                            0x574439
                        } else {
                            0x443836
                        },
                    )
                }
                self.dot(u + 3, b - 6, INK);
                if k % 3 == 0 {
                    self.rect(u + 2, b - 19, 3, 7, INK)
                }
            }
            self.rect(a - 40, b - 7, 80, 3, 0x33272a);
            for i in 0..2 {
                self.line(a - 13, b - 10 + i, 18, -11, 0xa74937);
                self.line(a - 11, b - 22 + i, 16, 14, 0xa74937)
            }
        }
        for u in [-40, 0, 39] {
            self.rect(a + u - 1, b - 33, 3, 34, 0x28272b);
            self.rect(a + u, b - 32, 1, 30, 0x716359)
        }
    }
    fn car(&mut self, a: i32, b: i32, paint: u32, variant: i32) {
        let burnt = variant == 0;
        let c = if burnt {
            0x352e31
        } else {
            mix(paint, 0x60402f, 48)
        };
        self.oval(a, b + 5, 56, 14, INK, 190);
        self.rect(a - 48, b - 24, 96, 29, INK);
        self.rect(a - 46, b - 28, 92, 29, c);
        self.rect(a - 31, b - 39, 56, 14, INK);
        self.rect(a - 29, b - 37, 52, 10, mix(c, 0xbadce2, 83));
        self.rect(a - 27, b - 36, 48, 7, c);
        for i in 0..13 {
            self.rect(a - 31 - i / 2, b - 29 + i, 58 + i, 1, 0x142937);
            self.rect(a - 29 - i / 2, b - 29 + i, 3, 1, 0x739096);
            self.rect(a + 19 + i / 2, b - 29 + i, 2, 1, 0x567683)
        }
        self.rect(a - 45, b - 14, 90, 3, 0x101826);
        self.rect(a - 43, b - 10, 86, 2, mix(c, 0xb0ced3, 66));
        for u in [-33, 31] {
            self.oval(a + u, b, 9, 8, INK, 256);
            self.oval(a + u, b, 5, 5, 0x4c5a66, 256);
            self.oval(a + u, b, 3, 3, 0x1e2531, 256)
        }
        // Dead lights, torn grille, buckled hood and a hanging bumper.
        self.rect(a + 35, b - 16, 13, 9, INK);
        self.rect(a - 47, b - 13, 7, 5, if burnt { INK } else { 0x612831 });
        for j in 0..4 {
            self.line(a + 36, b - 15 + j * 2, 7 + j, -2, 0x554a45);
        }
        self.line(a + 33, b - 6, 17, 7, 0x817770);
        self.line(a + 34, b - 5, 16, 7, 0x383640);
        for k in 0..5 {
            self.line(
                a + 25,
                b - 26 + k,
                12,
                -5,
                if k == 0 { 0x92847a } else { c },
            );
            self.line(a + 37, b - 31 + k, 9, 6, c);
        }
        self.rect(a + 34, b - 25, 11, 5, INK);
        for k in 0..3 {
            self.rect(a + 35 + k * 3, b - 24, 2, 3, 0x5c5046);
        }
        self.rect(a - 47, b - 6, 10, 2, 0x526376);
        self.rect(a - 2, b - 28, 3, 13, INK);
        self.rect(a - 1, b - 14, 1, 15, INK);
        self.rect(a - 11, b - 10, 6, 1, 0x96a4a4);
        let glass = if burnt { 0x090d13 } else { 0x849da1 };
        self.rect(a + 1, b - 28, 19, 11, INK);
        for j in 0..9 {
            self.rect(a + 1 + j * 2, b - 18 - j % 3, 2, 2 + j % 3, glass);
        }
        for (dx, dy) in [(-10, -5), (-6, 6), (8, 3), (3, -6)] {
            self.line(a - 17, b - 23, dx, dy, glass);
        }
        self.line(a - 21, b - 7, 12, 4, INK);
        self.line(a - 9, b - 3, 7, -3, 0x966040);
        for j in 0..32 {
            let h = hash(variant * 61 + j * 37);
            let x = a + h % 85 - 42;
            self.rect(
                x,
                b - 12 + h / 91 % 14,
                1 + h % 4,
                1 + h % 3,
                if h % 3 == 0 { 0x75412e } else { 0x272329 },
            );
            if j < 14 {
                self.rect(
                    a + h % 95 - 47,
                    b + 9 + h / 71 % 7,
                    1 + h % 3,
                    1,
                    if burnt { 0x242327 } else { 0x6a8186 },
                );
            }
        }
        if burnt {
            self.rect(a - 28, b - 36, 50, 6, INK);
            self.rect(a - 29, b - 28, 26, 11, 0x090b10);
            for j in 0..40 {
                let h = hash(225 + j * 43);
                self.rect(
                    a - 44 + h % 83,
                    b - 15,
                    3,
                    2 + h % 14,
                    if j % 5 == 0 { 0x543124 } else { 0x15151a },
                );
            }
            for u in [-33, 31] {
                self.oval(a + u, b, 8, 6, 0x211e21, 256);
                self.oval(a + u, b, 5, 4, 0x655349, 256);
                self.oval(a + u, b, 3, 3, INK, 256);
            }
        } else if variant == 2 {
            self.rect(a - 41, b - 4, 17, 12, INK);
            self.oval(a - 33, b, 4, 4, 0x6c5142, 256);
            self.oval(a - 33, b + 9, 11, 3, 0x13151b, 256);
        }
        if variant == 1 {
            for j in 0..4 {
                self.line(
                    a + 22,
                    b - 14 + j,
                    25,
                    -15,
                    if j == 0 { 0x945e44 } else { INK },
                );
            }
            self.line(a + 33, b - 16, 3, -6, 0x83695d);
            self.oval(a + 31, b + 5, 10, 2, INK, 230);
        }
        if burnt {
            for k in 0..38 {
                let h = hash(k);
                self.rect(a + h % 106 - 53, b + 5 + h / 43 % 9, 2, 1, 0x474244)
            }
        }
    }
    fn city_map(key: (i32, i32, u8), shadows: bool, powered: bool) -> Self {
        let (gx, gy, id) = key;
        let ox = 512 - gx * 472;
        let oy = 500 - gy * 300;
        let mut f = Self::new(1024, 1000);
        f.powered = powered;
        if id == 1 {
            f.tunnels(ox, oy);
            return f;
        }
        if id >= 2 {
            f.shop(ox, oy, id);
            return f;
        }
        let cols = (gx * 2 - 4)..(gx * 2 + 4);
        f.rect(0, 0, f.w, f.h, 0x243241);
        for lane in 0..30 {
            let b = oy + z(-crate::world::BLOCK * lane as f32);
            if b < -250 || b > f.h + 310 {
                continue;
            }
            for j in cols.clone() {
                let a = j * 236 + ox;
                f.building(a, b - 68, j + lane * 3);
            }
            for j in -67..(if lane == 0 { 245 } else { 78 }) {
                let row = j + b;
                let sidewalk = j < -24 || j > 55;
                for i in 0..f.w {
                    let i0 = i - ox + 564;
                    let seed = hash(i0 / 3 + (row - oy) * 12317);
                    let d = hash(i0 / 21 + (row - oy) / 9 * 931);
                    let mut c = if sidewalk { 0x354050 } else { 0x192636 };
                    c = mix(
                        c,
                        if seed % 6 == 0 { 0x8f9390 } else { INK },
                        seed % 33 + d % 31,
                    );
                    if sidewalk && ((i0 + (j / 13 % 2) * 12) % 26 == 0 || j % 13 == 0) {
                        c = 0x1c293a
                    }
                    if j == -25 || j == 56 {
                        c = 0x818383
                    }
                    if (-24..-20).contains(&j) {
                        c = INK
                    }
                    if (j == 15 || j == 18) && i0 % 56 < 32 {
                        c = 0xa07b4d
                    }
                    if (i0 + 59).rem_euclid(383) < 31
                        && (-16..54).contains(&j)
                        && j.rem_euclid(11) < 5
                    {
                        c = mix(c, 0xa7b4ad, 125 + seed % 83)
                    }
                    let depth = j + 67;
                    let local = (i - ox - depth * 2 / 3).rem_euclid(236);
                    if shadows && depth < 35 && local < 222 && (depth < 27 || local % 69 < 26) {
                        c = mix(c, INK, 150 - depth * 2);
                    }
                    f.dot(i, row, c)
                }
            }
            for j in 0..2100 {
                let h = hash(j + 379);
                let a = h % 4610 + ox - 564;
                let v = b - 52 + h / 514 % 105;
                f.rect(
                    a,
                    v,
                    1 + h % 7,
                    1,
                    if j % 3 == 0 { 0x536274 } else { 0x101a27 },
                )
            }
            for n in cols.clone() {
                let a = ox + n * 236;
                f.wreckage(a, b, n, lane);
                for k in 0..7 {
                    let h = hash(n * 59 + lane * 83 + k);
                    let u = a + h % 215;
                    let v = b - 22 + h / 33 % 68;
                    f.line(u, v, 8, 4, INK);
                    f.line(u + 8, v + 4, 11, -3, INK);
                    f.line(u + 8, v + 4, 2, 5, INK);
                    for i in -2..=2 {
                        f.line(u + 7, v + 4, i, -2 - h % 4, 0x49583c)
                    }
                }
                f.oval(a + 84, b + 27, 22, 3, 0x435362, 95);
                f.line(a + 75, b + 27, 12, 0, 0x566676);
                if (lane + n) % 3 == 0 {
                    let u = a + 62;
                    f.rect(u, b - 60, 25, 18, 0x253b39);
                    f.rect(u - 2, b - 61, 29, 4, 0x53655b);
                    f.rect(u + 28, b - 59, 13, 17, 0x784335);
                    for j in [0, 6, 14] {
                        f.rect(u + 28, b - 59 + j, 13, 2, 0x3f3230)
                    }
                }
                let p = a + 184;
                f.rect(p - 2, b - 155, 4, 122, INK);
                f.rect(p - 1, b - 152, 1, 113, 0x718188);
                f.rect(p - 5, b - 46, 10, 13, 0x15202b);
                f.line(p, b - 144, -16, -11, INK);
                f.rect(p - 31, b - 156, 17, 5, INK);
                f.rect(p - 30, b - 152, 15, 2, SUN);
                f.glow(p - 22, b - 151, 30, 26, 0xffac59, 120);
                if powered {
                    f.glow(p - 17, b - 38, 74, 47, 0x9bb4be, 49);
                }
                for k in 0..236 {
                    let line = (k * (236 - k)) / 700;
                    for r in [0, 5, 19] {
                        f.dot(p + k, b - 148 + line + r, INK)
                    }
                }
                for k in 0..4 {
                    let y = b - 14 + k * 20;
                    f.rect(a + 68, y, 16, 4, 0x091622);
                    for i in 0..6 {
                        f.rect(a + 69 + i * 2, y, 1, 3, 0x4d5a61)
                    }
                }
                if lane != 0 {
                    continue;
                }
                for k in 0..190 {
                    let seed = hash(n * 3341 + k);
                    let u = a + seed % 236;
                    let y = b + 72 + seed / 315 % 102;
                    f.rect(u, y, 4, 2, 0x121e2b);
                    f.line(u, y, seed % 9 - 4, -seed.rem_euclid(7), 0x314e46)
                }
                if n % 2 == 0 {
                    f.tree(a + 205, b + 126, n + 611)
                } else {
                    f.tree(a + 69, b + 147, n + 471)
                }
            }
        }
        for lane in 0..29 {
            let b = oy + z(-crate::world::BLOCK * lane as f32);
            let north = oy + z(-crate::world::BLOCK * (lane + 1) as f32);
            if b < 0 || north > f.h {
                continue;
            }
            for n in cols.clone() {
                let a = ox + n * 236;
                let light = if (n + lane) % 2 == 0 { TEAL } else { SUN };
                for y in north + 47..b - 26 {
                    let wall = y > north + 55 && y < b - 55;
                    for i in -46i32..=46 {
                        let h = hash((y - oy) * 917 + i + n * 82);
                        let mut col = mix(0x172132, 0x526172, h % 48);
                        if i.abs() > 37 {
                            col = if wall { 0x0b1220 } else { 0x364557 }
                        }
                        if i.abs() == 38 {
                            col = 0x677783
                        }
                        if i.abs() == 32 && (y - oy).rem_euclid(19) < 11 {
                            col = 0x796343
                        }
                        if i.abs() > 39 && wall && (y - oy).rem_euclid(7) == 0 {
                            col = 0x374055
                        }
                        if h % 187 == 0 {
                            col = 0x647389
                        }
                        f.dot(a + i, y, col)
                    }
                }
                for side in [-1, 1] {
                    let p = a + side * 42;
                    f.rect(p - 1, north + 64, 3, 177, 0x475568);
                    for k in 0..5 {
                        f.rect(p - 3, north + 71 + k * 38, 7, 3, INK)
                    }
                }
                for k in 0..2 {
                    let y = north + 83 + k * 105;
                    let u = a + if k == 0 { 30 } else { -30 };
                    f.rect(u - 5, y - 3, 11, 7, INK);
                    f.rect(u - 4, y, 9, 2, light);
                    f.glow(u, y, 34, 32, light, 27);
                    for j in 0..32 {
                        let r = hash(j + n * 717);
                        f.rect(
                            u - 15 + r % 24,
                            y + 6 + r / 33 % 36,
                            1 + r % 6,
                            1,
                            mix(INK, light, 32 + r % 60),
                        )
                    }
                }
                for y in [north + 51, b - 41] {
                    for k in 0..6 {
                        f.rect(a - 27 + k * 10, y, 6, 9, 0x89908b)
                    }
                }
                for k in 0..8 {
                    f.rect(a - 1 - k, b - 79 + k, 3, 2, light);
                    f.rect(a - 1 + k, b - 79 + k, 3, 2, light)
                }
                f.rect(a - 1, b - 77, 3, 14, light);
            }
        }
        f
    }
}
