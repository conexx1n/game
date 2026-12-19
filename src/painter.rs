use super::*;
use crate::{controls::pack, settings, sim::SKILLS};
use fontdue::{Font, Metrics};
use std::collections::HashMap;
pub struct Painter {
    font: Font,
    glyphs: HashMap<(char, u16), (Metrics, Vec<u8>)>,
    canvas: Vec<u32>,
}
fn blend(dst: &mut u32, c: u32, a: u32) {
    if a >= 255 {
        *dst = c;
        return;
    }
    let b = 256 - a;
    *dst = (((*dst & 0xff00ff) * b + (c & 0xff00ff) * a) >> 8 & 0xff00ff)
        | (((*dst & 0xff00) * b + (c & 0xff00) * a) >> 8 & 0xff00);
}
impl Painter {
    pub fn new() -> Self {
        Self {
            font: Font::from_bytes(
                include_bytes!("../assets/tiny5/Tiny5.ttf") as &[u8],
                Default::default(),
            )
            .unwrap(),
            glyphs: HashMap::new(),
            canvas: vec![0; 1280 * 720],
        }
    }
    pub fn paint(
        &mut self,
        s: &Session,
        pad: &crate::touch::TouchPad,
        scene: &[u32],
        pixels: &mut [u32],
        w: usize,
        h: usize,
    ) {
        let p = &mut self.canvas;
        for (y, row) in p.chunks_exact_mut(1280).enumerate() {
            let offset = y * 270 / 720 * 480;
            for (x, d) in row.iter_mut().enumerate() {
                *d = scene[offset + x * 480 / 1280];
            }
        }
        let mut cv = compose(s, pad);
        cv.hover_scale(s);
        if let Some(pos) = if s.page==Play{Some(glam::Vec2::new(640.,360.))}else{s.pointer} {
            let (x, y) = (pos.x.floor(), pos.y.floor());
            if s.page == Play {
                let gap = 6. + s.g.life.panic * 0.055 + if s.g.flash > 0. { 5. } else { 0. };
                for sign in [-1., 1.] {
                    let d = sign * (gap + 4.);
                    cv.rect(x + d - 5., y - 2., 10., 5., DARK);
                    cv.rect(x - 2., y + d - 5., 5., 10., DARK);
                    cv.rect(x + d - 4., y - 1., 8., 2., WHITE);
                    cv.rect(x - 1., y + d - 4., 2., 8., WHITE);
                }
                cv.rect(x - 2., y - 2., 5., 5., DARK);
                cv.rect(x - 1., y - 1., 3., 3., GOLD);
            } else {
                for (j, row) in [
                    "#",
                    "##",
                    "#o#",
                    "#ow#",
                    "#oww#",
                    "#owww#",
                    "#owwww#",
                    "#owwwww#",
                    "#oww#####",
                    "#ow#w#",
                    "#o##ow#",
                    "## #ow#",
                    "#   ###",
                ]
                .iter()
                .enumerate()
                {
                    for (i, c) in row.bytes().enumerate() {
                        if c != b' ' {
                            cv.rect(
                                x + i as f32 * 2.,
                                y + j as f32 * 2.,
                                2.,
                                2.,
                                match c {
                                    b'#' => DARK,
                                    b'o' => 0x55c9b1,
                                    _ if hot => GOLD,
                                    _ => WHITE,
                                },
                            );
                        }
                    }
                }
            }
        }
        let mut text = cv.t.into_iter().peekable();
        let mut blocks = cv.b.into_iter().peekable();
        while blocks.peek().is_some() || text.peek().is_some() {
            if blocks
                .peek()
                .is_some_and(|b| text.peek().is_none_or(|t| b.7 < t.5))
            {
                let (x, y, b, h, c, a, _, _) = blocks.next().unwrap();
                let l = (x - b * 0.5).round().clamp(0., 1280.) as usize;
                let r = (x + b * 0.5).round().clamp(0., 1280.) as usize;
                if l >= r {
                    continue;
                }
                for j in
                    (y - h * 0.5).round().max(0.) as usize..(y + h * 0.5).round().min(720.) as usize
                {
                    let row = &mut p[j * 1280 + l..j * 1280 + r];
                    if a >= 0.999 {
                        row.fill(c)
                    } else {
                        for dst in row {
                            blend(dst, c, (a * 255.) as u32)
                        }
                    }
                }
            } else {
                let (x, y, sz, c, msg, _) = text.next().unwrap();
                let mut pos = x;
                let zoom = (sz / 8.).round().clamp(2., 4.) as i32;
                let size = (sz / zoom as f32).round().max(8.) as u16;
                let mut line = y;
                for ch in msg.chars() {
                    if ch == '\n' {
                        line += sz + 5.;
                        pos = x;
                        continue;
                    }
                    let (m, bits) = self
                        .glyphs
                        .entry((ch, size))
                        .or_insert_with(|| self.font.rasterize(ch, size as f32));
                    let left = pos.round() as i32 + m.xmin * zoom;
                    let top = (line + sz * 0.34).round() as i32 - (m.ymin + m.height as i32) * zoom;
                    for outline in [true, false] {
                        let pad = outline as i32;
                        for v in 0..m.height {
                            for u in 0..m.width {
                                if bits[v * m.width + u] < 95 {
                                    continue;
                                }
                                let i = left + u as i32 * zoom;
                                let j = top + v as i32 * zoom;
                                for row in (j - pad).max(0)..(j + zoom + pad).min(720) {
                                    let a = (i - pad).clamp(0, 1280);
                                    let b = (i + zoom + pad).clamp(0, 1280);
                                    p[(row * 1280 + a) as usize..(row * 1280 + b) as usize]
                                        .fill(if outline { 0x050912 } else { c });
                                }
                            }
                        }
                    }
                    pos +=
                        (m.advance_width * zoom as f32).round() + if sz < 18. { 0.5 } else { 1. };
                }
            }
        }
        let a = (1280. * s.scale).round().max(1.) as usize;
        let b = (720. * s.scale).round().max(1.) as usize;
        let (a, b) = (a.min(w), b.min(h));
        let left = (w - a) / 2;
        let top = (h - b) / 2;
        if (a, b) == (1280, 720) && (w, h) == (a, b) {
            pixels.copy_from_slice(p);
            return;
        }
        if a != w || b != h {
            pixels.fill(0x061018);
        }
        for j in 0..b {
            let row = &mut pixels[(j + top) * w + left..][..a];
            let offset = j * 720 / b * 1280;
            for (i, d) in row.iter_mut().enumerate() {
                *d = p[offset + i * 1280 / a];
            }
        }
    }
}
impl Canvas {
    fn hover_scale(&mut self, s: &Session) {
        for (n, &z) in s.zoom.iter().enumerate() {
            if z < 0.01 {
                continue;
            }
            let (x, y, w, h) = match s.page {
                Bag if n < 33 => {
                    let (x, y, w) = pack::cell(n);
                    (x, y + 33., w, 66.)
                }
                Box(_) if n < pack::TOTAL => {
                    let (x, y, w) = pack::box_cell(n);
                    (x, y + w / 2., w, w)
                }
                Start => (76., 414. + n as f32 * 50., 335., 40.),
                Pause | Confirm => (184., 193. + n as f32 * 49., 462., 39.),
                Options if n < settings::count(s.tab) + 4 => {
                    let (x, y, w) = settings::rect(s.tab, n);
                    (x, y, w, 36.)
                }
                Play => (505. + n as f32 * 92., 659., 86., 80.),
                Skills => (
                    186. + (n % 5) as f32 * 183.,
                    252. + (n / 5) as f32 * 116.,
                    172.,
                    94.,
                ),
                Craft => (185., 195. + n as f32 * 48., 400., 40.),
                Body => (702., 217. + n as f32 * 36., 369., 36.),
                Talk(_) => (188., 357. + n as f32 * 52., 665., 40.),
                Archive => (183., 206. + n as f32 * 56., 395., 40.),
                Death => {
                    if n == 0 {
                        (160., 477., 340., 38.)
                    } else {
                        (522., 477., 230., 38.)
                    }
                }
                _ => continue,
            };
            let mid = x + w / 2.;
            let scale = 1. + z * if w < 120. { 0.085 } else { 0.032 };
            let inside = |a: f32, b: f32| a >= x && a < x + w && (b - y).abs() <= h * 0.5;
            for r in &mut self.b {
                if r.2 <= w + 1. && r.3 <= h + 1. && inside(r.0, r.1) {
                    r.0 = mid + (r.0 - mid) * scale;
                    r.1 = y + (r.1 - y) * scale - 2. * z;
                    r.2 *= scale;
                    r.3 *= scale;
                }
            }
            for t in &mut self.t {
                if inside(t.0, t.1) {
                    t.0 = mid + (t.0 - mid) * scale;
                    t.1 = y + (t.1 - y) * scale - 2. * z;
                    t.2 *= scale;
                }
            }
        }
    }
    pub(super) fn options(&mut self, s: &Session) {
        for k in 0..4 + settings::count(s.tab) {
            let (x, y, w) = settings::rect(s.tab, k);
            let active = s.row == k;
            let c = if active {
                GOLD
            } else if k == s.tab {
                MINT
            } else {
                GREY
            };
            self.rect(x, y - 17., w, 34., if active { 0x293f48 } else { 0x11242f });
            self.rect(x, y - 17., 3., 34., c);
            if k < 4 {
                self.text(x + 15., y, 17., c, settings::TABS[k]);
            } else {
                let (name, val) = s.cfg.label(s.tab, k - 4);
                self.text(x + 12., y, 16., WHITE, name);
                self.text(
                    x + w - 129.,
                    y,
                    15.,
                    c,
                    if s.binding == Some(k - 4) {
                        "Нажми клавишу".into()
                    } else {
                        val
                    },
                );
                if w > 500. {
                    self.text(x + w / 2. - 70., y, 16., GREY, "−              +");
                }
            }
        }
        if s.tab == 3 {
            self.text(
                187.,
                524.,
                16.,
                GREY,
                "Плотность находок и патрулей применяется при старте новой игры.",
            );
        }
        self.text(
            185.,
            611.,
            16.,
            GREY,
            "Tab   Раздел      Стрелки   Изменить      Enter   Выбрать      Esc   Назад",
        );
    }
    pub(super) fn tree(&mut self, s: &Session) {
        let g = &s.g;
        self.text(
            185.,
            160.,
            16.,
            MINT,
            format!("Очки: {}      Опыт: {} / 100", g.points(), g.xp % 100),
        );
        for (col, title) in ["БОЙ", "ВЫЖИВАНИЕ", "СТЕЛС", "РЕМЕСЛО", "ПСИХИКА"]
            .iter()
            .enumerate()
        {
            let x = 186. + col as f32 * 183.;
            self.text(x + 7., 187., 15., GREY, *title);
            for r in 0..3 {
                let idx = r * 5 + col;
                let i = crate::sim::TREE[idx];
                let y = 252. + r as f32 * 116.;
                let open = r == 0 || g.skills[crate::sim::TREE[col]] > 0;
                let color = if s.row == idx {
                    GOLD
                } else if open {
                    MINT
                } else {
                    0x587080
                };
                if r > 0 {
                    self.rect(x + 83., y - 69., 4., 22., color);
                }
                self.rect(x, y - 47., 172., 94., color);
                self.rect(x + 2., y - 45., 168., 90., 0x122430);
                self.text(x + 8., y - 24., 16., color, SKILLS[i].0);
                self.text(
                    x + 8.,
                    y + 1.,
                    12.,
                    WHITE,
                    if open {
                        SKILLS[i].1
                    } else {
                        "Нужна основа"
                    },
                );
                for k in 0..3 {
                    self.rect(
                        x + 9. + k as f32 * 52.,
                        y + 24.,
                        47.,
                        5.,
                        if k < g.skills[i] { color } else { 0x364c56 },
                    )
                }
            }
        }
    }
    pub(super) fn conditions(&mut self, g: &Game) {
        let l = &g.life;
        self.alpha(20., 233., 180., 69., DARK, 0.92);
        self.text(
            29.,
            248.,
            14.,
            WHITE,
            format!("{:.1}°   Влага {:.0}%", l.temp, l.wet),
        );
        for d in -5i32..=5 {
            self.rect(36. + d as f32, 270., 1., 1., 0x99dcff);
            self.rect(36., 270. + d as f32, 1., 1., 0x99dcff);
            for f in [-1, 1] {
                self.rect(36. + d as f32, 270. + (d * f) as f32, 1., 1., 0x99dcff);
            }
        }
        for k in 0..11 {
            self.rect(
                51. + k as f32 * 11.,
                269.,
                8.,
                3.,
                if k < 5 { 0x609eba } else { 0xcf885c },
            );
        }
        let u = 51. + ((l.temp - 30.) * 13.).clamp(0., 110.);
        for k in 0..5 {
            self.rect(u - k as f32, 265. + k as f32, k as f32 * 2. + 2., 2., WHITE);
        }
        self.rect(179., 263., 4., 12., RED);
        self.rect(176., 267., 10., 7., GOLD);
        self.rect(179., 270., 4., 5., 0xffedbc);
        self.text(
            29.,
            289.,
            13.,
            if l.panic > 55. { RED } else { GREY },
            format!(
                "Д{}  {:02}:{:02}  Стресс {:.0}%",
                l.day(),
                l.hour() as u8,
                (l.hour() * 60.) as u32 % 60,
                l.panic
            ),
        );
        if l.radio {
            self.alpha(744., 117., 516., 112., DARK, 0.94);
            self.text(
                758.,
                135.,
                16.,
                GOLD,
                format!("FM  {:.2}    ← →    Enter   Ответить", l.freq),
            );
            for i in 0..50 {
                self.rect(
                    760. + i as f32 * 9.6,
                    151.,
                    2.,
                    if i % 5 == 0 { 10. } else { 5. },
                    GREY,
                )
            }
            self.rect(760. + (l.freq - 88.) * 24., 148., 3., 16., MINT);
            self.text(758., 181., 15., WHITE, g.broadcast());
            self.text(
                758.,
                209.,
                14.,
                GREY,
                format!("X {:.0}   Z {:.0}    /    B   Выкл.", g.x, g.depth),
            );
        }
    }
}
