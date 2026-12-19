use super::*;
use crate::controls::pack::{cell, hit, GRID};

fn category(i: Item) -> (&'static str, u32) {
    use Item::*;
    if i.weapon().is_some() {
        return ("ОРУЖИЕ", GOLD);
    }
    if i.medical() {
        return ("МЕДИЦИНА", RED);
    }
    match i {
        Round | Shell | Cartridge => ("БОЕПРИПАСЫ", 0xd4a5ff),
        Water | Can | Snack => ("ПРОВИЗИЯ", MINT),
        _ => ("СНАРЯЖЕНИЕ", 0x8ec9f5),
    }
}
impl Canvas {
    pub(super) fn storage(&mut self, s: &Session, n: usize) {
        use crate::controls::pack::{box_cell, box_hit, CHEST, TOTAL};
        let g = &s.g;
        let contents = &g.objects[n].items;
        self.text(185., 167., 18., GOLD, "СОДЕРЖИМОЕ");
        self.text(
            455.,
            167.,
            15.,
            GREY,
            format!("Групп: {}", contents.0.len()),
        );
        self.text(653., 167., 18., MINT, "РЮКЗАК");
        self.text(
            808.,
            167.,
            15.,
            WHITE,
            format!("Место {} / {}", g.bag.used(), g.cap),
        );
        self.text(978., 167., 15., GREY, format!("{:.2} кг", g.weight()));
        self.rect(185., 184., 422., 3., 0x805d39);
        self.rect(653., 184., 431., 3., 0x304554);
        self.rect(
            653.,
            184.,
            431. * g.bag.used() as f32 / g.cap as f32,
            3.,
            if g.bag.used() == g.cap { GOLD } else { MINT },
        );
        let target = if s.dragging {
            s.pointer.and_then(box_hit)
        } else {
            Some(s.row)
        };
        for k in 0..TOTAL {
            let (x, y, w) = box_cell(k);
            let item = s.cell_item(k);
            let left = k < CHEST;
            let selected = target == Some(k);
            let invalid = s.dragging
                && (s.row < CHEST) != left
                && item.is_some()
                && item != s.cell_item(s.row);
            let edge = if selected {
                if invalid {
                    RED
                } else if s.dragging {
                    MINT
                } else {
                    GOLD
                }
            } else if item.is_none() {
                0x273847
            } else if left {
                0x745943
            } else {
                0x45617d
            };
            self.rect(x, y + 2., w, w, 0x050c17);
            self.rect(x, y, w, w, edge);
            let pad = if selected { 3. } else { 2. };
            self.rect(
                x + pad,
                y + pad,
                w - 2. * pad,
                w - 2. * pad,
                if selected {
                    0x334e5e
                } else if item.is_none() {
                    0x122231
                } else if left {
                    0x302a29
                } else {
                    0x203650
                },
            );
            self.alpha(x + 4., y + 4., w - 8., 12., WHITE, 0.04);
            if let Some(i) = item {
                if s.dragging && k == s.row {
                    continue;
                }
                self.icon(i, x + w / 2. - 16., y + w / 2. - 18.);
                self.rect(x + 5., y + w - 7., 12., 3., category(i).1);
                let count = if left {
                    contents.count(i)
                } else {
                    g.bag.count(i)
                };
                if count > 1 {
                    let label = count.to_string();
                    let width = label.len() as f32 * 9. + 6.;
                    self.alpha(x + w - width - 2., y + w - 18., width, 16., DARK, 0.93);
                    self.text(x + w - width + 1., y + w - 10., 13., WHITE, label);
                }
            }
        }
        self.rect(184., 533., 910., 45., 0x122231);
        if let Some(i) = s.cell_item(s.row) {
            let count = if s.row < CHEST {
                contents.count(i)
            } else {
                g.bag.count(i)
            };
            self.rect(184., 533., 4., 45., category(i).1);
            self.text(201., 555., 18., WHITE, i.name());
            self.text(
                506.,
                555.,
                15.,
                GREY,
                format!(
                    "{} шт.   /   {:.2} кг",
                    count,
                    i.grams() as f32 * count as f32 / 1000.
                ),
            );
            let amount = if matches!(i, Item::Round | Item::Cartridge | Item::Shell) {
                count.min(10)
            } else {
                1
            };
            let action = if s.row < CHEST {
                "В рюкзак"
            } else {
                "Оставить"
            };
            self.text(817., 555., 16., MINT, format!("{}   ×{}", action, amount));
        } else {
            self.text(201., 555., 16., GREY, "Перетащи предмет в свободную ячейку");
        }
        self.drag_icon(s);
    }
    pub(super) fn inventory(&mut self, s: &Session) {
        let g = &s.g;
        self.rect(184., 155., 360., 127., 0x101e29);
        self.rect(184., 155., 4., 127., GOLD);
        self.text(200., 176., 18., GOLD, "ПОЯС");
        self.text(310., 176., 14., GREY, "БЫСТРЫЙ ДОСТУП");
        self.text(594., 171., 20., WHITE, "РЮКЗАК");
        self.text(
            763.,
            171.,
            16.,
            MINT,
            format!("Место  {} / {}", g.bag.used(), g.cap),
        );
        self.text(959., 171., 16., WHITE, format!("{:.2} кг", g.weight()));
        self.rect(594., 188., 488., 4., 0x273c50);
        self.rect(
            594.,
            188.,
            488. * g.bag.used() as f32 / g.cap as f32,
            4.,
            if g.bag.used() == g.cap { GOLD } else { MINT },
        );
        let target = if s.dragging {
            s.pointer.and_then(hit)
        } else {
            Some(s.row)
        };
        for n in 0..GRID + 3 {
            let (x, y, w) = cell(n);
            let item = s.cell_item(n);
            let active = target == Some(n);
            let belt = n >= GRID;
            let tone = item.map(|i| category(i).1).unwrap_or(GREY);
            let edge = if active {
                if s.dragging {
                    MINT
                } else {
                    GOLD
                }
            } else if belt {
                0x776044
            } else if item.is_some() {
                0x45617d
            } else {
                0x293d4d
            };
            self.rect(x, y + 3., w, 66., 0x050c17);
            self.rect(x, y, w, 66., edge);
            let pad = if active { 3. } else { 2. };
            self.rect(
                x + pad,
                y + pad,
                w - 2. * pad,
                66. - 2. * pad,
                if active {
                    0x334e5e
                } else if belt {
                    0x302a29
                } else if item.is_some() {
                    0x203650
                } else {
                    0x122231
                },
            );
            self.alpha(x + 4., y + 4., w - 8., 22., 0x85c4f5, 0.05);
            if belt {
                self.text(x + 8., y + 14., 14., GOLD, (n - GRID + 1).to_string());
            }
            if let Some(i) = item {
                if s.dragging && s.drag.map(|d| d.0) == Some(n) {
                    continue;
                }
                self.icon(i, x + w / 2. - 16., y + 13.);
                self.rect(x + 7., y + 56., 16., 3., tone);
                let count = g.bag.count(i);
                if count > 1 {
                    self.text(x + w - 27., y + 52., 14., WHITE, count.to_string());
                }
                if !belt {
                    if let Some(q) = g.quick.iter().position(|&v| v == Some(i)) {
                        self.text(x + 6., y + 12., 12., GOLD, (q + 1).to_string());
                    }
                }
            }
        }
        self.rect(184., 298., 360., 257., 0x101e29);
        if let Some(i) = s.cell_item(s.row) {
            let (label, tone) = category(i);
            self.rect(184., 298., 4., 257., tone);
            self.text(205., 323., 14., tone, label);
            self.text(205., 358., 23., WHITE, i.name());
            self.rect(205., 382., 311., 1., 0x324759);
            let count = g.bag.count(i);
            self.text(
                205.,
                406.,
                16.,
                GREY,
                format!("{} шт.   /   {} г за шт.", count, i.grams()),
            );
            self.text(
                205.,
                435.,
                16.,
                WHITE,
                format!(
                    "Вес группы   {:.2} кг",
                    i.grams() as f32 * count as f32 / 1000.
                ),
            );
            if let Some(w) = i.weapon() {
                self.text(
                    205.,
                    475.,
                    16.,
                    tone,
                    format!("Урон {:.0}      Дальность {:.0}", w.damage, w.reach),
                );
                if i == Item::Knife {
                    self.text(205., 517., 15., GREY, "Прочность");
                    for k in 0..5 {
                        self.rect(
                            335. + k as f32 * 35.,
                            512.,
                            29.,
                            10.,
                            if k < 5 - g.knife_hits { tone } else { 0x39485a },
                        );
                    }
                } else if w.mag > 0 {
                    self.text(
                        205.,
                        517.,
                        16.,
                        WHITE,
                        format!(
                            "{}    {} / {}",
                            w.ammo.name(),
                            g.mags[slot(i)],
                            g.bag.count(w.ammo)
                        ),
                    );
                }
            } else {
                self.text(
                    205.,
                    475.,
                    16.,
                    tone,
                    format!("В стопке до {} шт.", i.stack()),
                );
                self.text(
                    205.,
                    517.,
                    15.,
                    GREY,
                    format!("Место за стопку: {}", i.slots()),
                );
            }
        } else {
            self.text(205., 361., 22., WHITE, "Свободная ячейка");
            self.text(205., 409., 16., GREY, "Перетащи сюда предмет");
        }
        self.text(
            185.,
            572.,
            14.,
            GREY,
            format!("Штраф к скорости: {:.0}%", 32. * g.load()),
        );
        self.text(
            594.,
            572.,
            14.,
            GREY,
            "Цифра на предмете — его слот на поясе",
        );
        self.drag_icon(s);
    }
    fn drag_icon(&mut self, s: &Session) {
        if s.dragging {
            if let (Some((n, _)), Some(p)) = (s.drag, s.pointer) {
                if let Some(i) = s.cell_item(n) {
                    self.alpha(p.x - 26., p.y - 24., 52., 48., DARK, 0.95);
                    self.rect(p.x - 26., p.y + 23., 52., 3., category(i).1);
                    self.icon(i, p.x - 16., p.y - 14.);
                }
            }
        }
    }
}
