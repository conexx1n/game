use super::*;

impl Canvas {
    fn glyph(&mut self, x: f32, y: f32, size: f32, lines: &[&str], colors: &[u32]) {
        for (r, line) in lines.iter().enumerate() {
            let mut l = 0;
            let b = line.as_bytes();
            while l < b.len() {
                let mut end = l + 1;
                while end < b.len() && b[end] == b[l] {
                    end += 1
                }
                if b[l] != b'.' {
                    self.rect(
                        x + l as f32 * size,
                        y + r as f32 * size,
                        (end - l) as f32 * size,
                        size,
                        colors[(b[l] - b'0') as usize],
                    )
                }
                l = end
            }
        }
    }
    pub(super) fn icon(&mut self, item: Item, x: f32, y: f32) {
        use Item::*;
        let lines: &[&str] = match item {
            Knife => &[
                ".........11",
                "........121",
                ".......122.",
                "......122..",
                ".....122...",
                "..3.122....",
                "...332.....",
                "..4533.....",
                ".45...3....",
                "45.........",
            ],
            Pistol | Compact | Pocket | Revolver => &[
                "...........",
                "..1.....1..",
                ".2222222222",
                ".1111111112",
                "..55522....",
                "..45..2....",
                ".45522.....",
                ".454.......",
                ".555.......",
            ],
            Rifle | Shotgun => &[
                "...........",
                "........22.",
                "......22111",
                "....2244...",
                "...445.....",
                "..4452.....",
                ".445.......",
                "445........",
                "55.........",
            ],
            Snack => &[
                "........33.",
                "......3344.",
                ".....1443..",
                "....1771...",
                "...1771....",
                "..1771.....",
                ".3441......",
                ".333.......",
            ],
            Can => &[
                "..2111112..",
                "..1222222..",
                "..4777775..",
                "..4711175..",
                "..4713175..",
                "..4711175..",
                "..4777775..",
                "..1111122..",
                "..2222222..",
            ],
            Key => &[
                "......3333.",
                ".....33..34",
                ".....33..34",
                ".....433334",
                "....33.444.",
                "...33......",
                "..3334.....",
                ".33.44.....",
                "..34.......",
            ],
            Bottle => &[
                "....333....",
                "....552....",
                "....162....",
                "....162....",
                "...16662...",
                "..1666662..",
                "..1555552..",
                "..1553552..",
                "..1666662..",
                "..2222222..",
            ],
            Water | Fuel => &[
                "....222....",
                "....111....",
                "...16661...",
                "...16662...",
                "...11112...",
                "...66162...",
                "...16662...",
                "...66662...",
                "...22222...",
            ],
            Round | Cartridge | Shell => &[
                "..3..3..3..",
                "..4..4..4..",
                ".33.33.33..",
                ".34.34.34..",
                ".34.34.34..",
                ".34.34.34..",
                ".34.34.34..",
                ".55.55.55..",
            ],
            Bandage | Kit | Patch | Pills | Splint | Antiseptic | Serum | Protocol | Tourniquet
            | Surgery => &[
                "...22222...",
                ".111111111.",
                ".111771112.",
                ".111771112.",
                ".177777712.",
                ".177777712.",
                ".111771112.",
                ".111771112.",
                ".222222222.",
            ],
            Bat | Pipe | Hammer | Tool => &[
                ".......444.",
                "......4345.",
                ".....4345..",
                "....4345...",
                "...4455....",
                "...45......",
                "..45.......",
                ".25........",
                "22.........",
            ],
            _ => &[
                "...55555...",
                "..4333334..",
                "..4444445..",
                "..1111115..",
                "..1666615..",
                "..1111115..",
                "..4444445..",
                "..5555555..",
            ],
        };
        self.glyph(
            x,
            y,
            3.,
            lines,
            &[
                DARK, 0xe3e9de, 0x758799, GOLD, 0xbe7846, 0x73422c, 0x55b6b1, RED,
            ],
        );
    }
    pub(super) fn status(&mut self, g: &Game) {
        // Silhouette traced on the supplied 8-pixel grid. Separate tint per injury zone.
        self.alpha(20., 19., 118., 208., 0x0b1219, 0.83);
        let ink = 0x191c17;
        for (x, y, w, h) in [(6, 0, 10, 11), (0, 10, 22, 16), (6, 25, 10, 17)] {
            self.rect(
                35. + x as f32 * 4.,
                29. + y as f32 * 4.,
                w as f32 * 4.,
                h as f32 * 4.,
                ink,
            )
        }
        for (i, x, y, w, h) in [
            (0, 7, 1, 8, 8),
            (1, 7, 11, 8, 8),
            (2, 7, 19, 8, 6),
            (3, 1, 11, 4, 14),
            (4, 17, 11, 4, 14),
            (5, 7, 27, 3, 9),
            (6, 12, 27, 3, 9),
            (7, 7, 38, 3, 3),
            (7, 12, 38, 3, 3),
        ] {
            let zone = g.body.parts[i];
            let c = if zone.hp <= 0. {
                0x4d222e
            } else if zone.bleed > 0 || zone.hp < 30. {
                0xe4483f
            } else if zone.hp < 65. {
                0xf69a37
            } else if zone.hp < 90. {
                0xa3ad32
            } else {
                0x387821
            };
            self.rect(
                35. + x as f32 * 4.,
                29. + y as f32 * 4.,
                w as f32 * 4.,
                h as f32 * 4.,
                c,
            );
        }
        for (y, val, c) in [
            (202., g.body.energy, 0xffdc56),
            (216., g.body.food, 0xec8851),
        ] {
            self.rect(27., y, 83., 7., 0x313840);
            self.rect(27., y, 0.83 * val, 7., c)
        }
        self.glyph(
            115.,
            197.,
            2.,
            &[
                "..333.", ".333..", ".33...", "33333.", "..33..", ".33...", ".3....",
            ],
            &[DARK, WHITE, RED, 0xffdc56],
        );
        self.glyph(
            114.,
            211.,
            2.,
            &[
                "...4433", "..43334", "..43334", "..3444.", "..11...", "111....", ".11....",
            ],
            &[DARK, WHITE, RED, 0xffb056, 0xbb5828],
        );
        self.alpha(150., 19., 318., 36., DARK, 0.82);
        self.rect(150., 19., 4., 36., MINT);
        self.text(165., 37., 17., WHITE, g.location());
        if let Some(i) = g.equipped {
            let w = i.weapon().unwrap();
            if w.mag > 0 {
                self.alpha(1046., 20., 210., 79., DARK, 0.91);
                self.text(1061., 39., 16., GREY, i.name());
                self.text(
                    1061.,
                    72.,
                    31.,
                    WHITE,
                    format!("{:02} / {:03}", g.mags[slot(i)], g.bag.count(w.ammo)),
                );
                for n in 0..w.mag {
                    self.rect(
                        1211. + (n % 5) as f32 * 7.,
                        56. + (n / 5) as f32 * 14.,
                        4.,
                        10.,
                        if n < g.mags[slot(i)] { GOLD } else { 0x434c55 },
                    )
                }
                if g.jam[slot(i)] {
                    self.text(1050., 120., 18., RED, "ОСЕЧКА   /   R")
                }
            }
        }
        for (n, q) in g.quick.iter().enumerate() {
            let x = 505. + n as f32 * 92.;
            let active = q.is_some() && *q == g.equipped;
            self.alpha(
                x,
                619.,
                86.,
                80.,
                if active { GOLD } else { 0x52616c },
                0.97,
            );
            self.rect(
                x + 3.,
                622.,
                80.,
                74.,
                if active { 0x342b25 } else { 0x101b25 },
            );
            self.text(
                x + 8.,
                635.,
                14.,
                if active { GOLD } else { GREY },
                (n + 1).to_string(),
            );
            if let Some(i) = q {
                self.icon(*i, x + 27., 638.);
                let count = if *i == Item::Knife {
                    format!("{} / 5", 5 - g.knife_hits)
                } else {
                    format!("×{}", g.bag.count(*i))
                };
                self.text(x + 24., 683., 14., WHITE, count)
            }
        }
        self.conditions(g);
    }
}
