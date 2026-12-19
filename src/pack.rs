use super::*;

// Only positions and belt shortcuts live here. Bag owns every item and quantity.
pub const GRID: usize = 30;
pub const COLS: usize = 6;
pub fn cell(n: usize) -> (f32, f32, f32) {
    if n < GRID {
        (
            594. + (n % COLS) as f32 * 84.,
            201. + (n / COLS) as f32 * 74.,
            68.,
        )
    } else {
        (197. + (n - GRID) as f32 * 118., 201., 98.)
    }
}
pub fn hit(p: Vec2) -> Option<usize> {
    (0..GRID + 3).find(|&n| {
        let (x, y, w) = cell(n);
        p.x >= x && p.x < x + w && p.y >= y && p.y < y + 66.
    })
}
pub const CHEST: usize = 48;
pub const TOTAL: usize = CHEST + GRID;
pub fn box_cell(n: usize) -> (f32, f32, f32) {
    if n < CHEST {
        (
            182. + (n % 8) as f32 * 54.,
            198. + (n / 8) as f32 * 55.,
            50.,
        )
    } else {
        let k = n - CHEST;
        (
            653. + (k % COLS) as f32 * 74.,
            198. + (k / COLS) as f32 * 66.,
            61.,
        )
    }
}
pub fn box_hit(p: Vec2) -> Option<usize> {
    (0..TOTAL).find(|&n| {
        let (x, y, w) = box_cell(n);
        p.x >= x && p.x < x + w && p.y >= y && p.y < y + w
    })
}
pub fn box_step(n: usize, dx: isize, dy: isize, tab: bool) -> usize {
    let right = (n >= CHEST) ^ tab;
    let local = if n >= CHEST { n - CHEST } else { n };
    let (start, cols, len) = if right {
        (CHEST, COLS, GRID)
    } else {
        (0, 8, CHEST)
    };
    start + (local as isize + dx + dy * cols as isize).rem_euclid(len as isize) as usize
}
fn sync(cells: &mut [Option<Item>], bag: &crate::items::Bag) {
    for n in 0..cells.len() {
        if let Some(i) = cells[n] {
            if bag.count(i) == 0 || cells[..n].contains(&Some(i)) {
                cells[n] = None;
            }
        }
    }
    for &(i, _) in &bag.0 {
        if !cells.contains(&Some(i)) {
            if let Some(empty) = cells.iter_mut().find(|v| v.is_none()) {
                *empty = Some(i);
            }
        }
    }
}
impl Session {
    pub fn sync_grid(&mut self) {
        sync(&mut self.g.layout, &self.g.bag);
    }
    pub(super) fn sync_box(&mut self, n: usize) {
        self.sync_grid();
        let o = &mut self.g.objects[n];
        o.cells.resize(CHEST, None);
        sync(&mut o.cells, &o.items);
    }
    pub(super) fn transfer_box(&mut self, n: usize, from: usize, to: Option<usize>) {
        let Some(i) = self.cell_item(from) else {
            return;
        };
        let depositing = from >= CHEST;
        if let Some(t) = to {
            if depositing == (t >= CHEST) {
                if depositing {
                    self.g.layout.swap(from - CHEST, t - CHEST)
                } else {
                    self.g.objects[n].cells.swap(from, t)
                }
                self.row = t;
                self.g.sound = 4;
                return;
            }
            if self.cell_item(t).is_some_and(|other| other != i) {
                self.g.tell("Выбери пустую ячейку или такой же предмет");
                return;
            }
        }
        let g = &mut self.g;
        let o = &mut g.objects[n];
        let (src, dst, cap) = if depositing {
            (&mut g.bag, &mut o.items, usize::MAX)
        } else {
            (&mut o.items, &mut g.bag, g.cap)
        };
        let count = src.count(i);
        let qty = if to.is_some() {
            count
        } else if matches!(i, Round | Shell | Cartridge) {
            count.min(10)
        } else {
            1
        };
        if count == 0 || dst.count(i).checked_add(qty).is_none() {
            return;
        }
        let ok = if qty == 1 {
            src.transfer(dst, i, cap)
        } else {
            dst.add(i, qty, cap) && src.take(i, qty)
        };
        if !ok {
            g.tell("Нет места в рюкзаке • кликни для переноса части");
            return;
        }
        if !depositing && i == Protocol {
            g.story.set("flag_protocol_f_found");
        }
        g.clean();
        g.sound = 4;
        self.sync_box(n);
        if let Some(t) = to {
            let (cells, index): (&mut [Option<Item>], usize) = if depositing {
                (&mut self.g.objects[n].cells, t)
            } else {
                (&mut self.g.layout, t - CHEST)
            };
            if let Some(old) = cells.iter().position(|&v| v == Some(i)) {
                cells.swap(old, index);
            }
            self.row = t;
        }
        if self.g.objects[n].items.0.is_empty() && self.g.objects[n].kind != Kind::Stash {
            self.open(Play);
        }
    }
    pub fn cell_item(&self, n: usize) -> Option<Item> {
        if let Box(b) = self.page {
            return if n < CHEST {
                self.g.objects[b].cells[n]
            } else {
                self.g.layout[n - CHEST]
            };
        }
        if n < GRID {
            self.g.layout[n]
        } else {
            self.g.quick.get(n - GRID).copied().flatten()
        }
    }
    fn move_cell(&mut self, from: usize, to: usize) {
        let Some(i) = self.cell_item(from) else {
            return;
        };
        if to >= GRID {
            let q = to - GRID;
            if let Some(old) = self.g.quick.iter().position(|v| *v == Some(i)) {
                self.g.quick.swap(old, q)
            } else {
                self.g.quick[q] = Some(i)
            }
        } else {
            if from >= GRID {
                self.g.quick[from - GRID] = None;
            }
            if let Some(old) = self.g.layout.iter().position(|v| *v == Some(i)) {
                self.g.layout.swap(old, to);
            }
        }
        self.row = to;
        self.g.sound = 4;
    }
    pub(super) fn pack_mouse(
        &mut self,
        p: Option<Vec2>,
        mouse: &ButtonInput<MouseButton>,
        keys: &mut ButtonInput<KeyCode>,
        focused: bool,
    ) {
        let changed = self.pointer != p;
        self.pointer = p;
        if !focused || mouse.just_pressed(MouseButton::Right) && self.drag.is_some() {
            self.drag = None;
            self.dragging = false;
            return;
        }
        let target = p.and_then(|pos| self.hover(pos));
        if self.drag.is_none() && (changed || mouse.just_pressed(MouseButton::Left)) {
            if let (Some(n), Some(pos)) = (target, p) {
                self.row = n;
                if mouse.just_pressed(MouseButton::Left) && self.cell_item(n).is_some() {
                    self.drag = Some((n, pos));
                }
            }
        }
        if let Some((from, start)) = self.drag {
            if p.is_some_and(|v| v.distance(start) > 5.) {
                self.dragging = true;
            }
            if mouse.just_released(MouseButton::Left) {
                if let Some(to) = target {
                    if to != from {
                        if let Box(n) = self.page {
                            self.transfer_box(n, from, Some(to));
                        } else {
                            self.move_cell(from, to)
                        }
                    } else if !self.dragging {
                        self.row = from;
                        keys.press(Enter);
                    }
                }
            }
            if !mouse.pressed(MouseButton::Left) {
                self.drag = None;
                self.dragging = false;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn storage() -> (Session, usize) {
        let mut s = Session::default();
        let n =
            s.g.objects
                .iter()
                .position(|o| o.kind == Kind::Stash)
                .unwrap();
        s.g.objects[n].items = crate::items::Bag(vec![(Round, 15), (Fuel, 9), (Protocol, 1)]);
        s.open(Box(n));
        (s, n)
    }
    #[test]
    fn storage_mouse_drag_and_save() {
        let (mut s, n) = storage();
        let mut mouse = ButtonInput::default();
        let mut keys = ButtonInput::default();
        let pos = |k| {
            let (x, y, _) = box_cell(k);
            Some(Vec2::new(x + 18., y + 18.))
        };
        for k in 0..TOTAL {
            assert_eq!(s.hover(pos(k).unwrap()), Some(k));
        }
        mouse.press(MouseButton::Left);
        s.pack_mouse(pos(0), &mouse, &mut keys, true);
        mouse.clear();
        s.pack_mouse(pos(TOTAL - 1), &mouse, &mut keys, true);
        assert!(s.dragging);
        mouse.release(MouseButton::Left);
        s.pack_mouse(pos(TOTAL - 1), &mouse, &mut keys, true);
        assert_eq!(s.g.bag.count(Round), 30);
        assert_eq!(s.g.objects[n].items.count(Round), 0);
        assert_eq!(s.cell_item(TOTAL - 1), Some(Round));
        s.transfer_box(n, TOTAL - 1, Some(41));
        s.g = serde_json::from_str(&serde_json::to_string(&s.g).unwrap()).unwrap();
        s.open(Box(n));
        assert_eq!(s.cell_item(41), Some(Round));
        assert_eq!(s.g.bag.count(Round), 0);
        s.transfer_box(n, 41, None);
        assert_eq!(s.g.bag.count(Round), 10);
        assert_eq!(s.g.objects[n].items.count(Round), 20);
    }
    #[test]
    fn storage_rejects_full_or_occupied_target() {
        let (mut s, n) = storage();
        let before = s.g.bag.0.clone();
        s.transfer_box(n, 1, Some(TOTAL - 1));
        s.transfer_box(n, 2, Some(CHEST));
        assert_eq!(s.g.bag.0, before);
        assert_eq!(s.g.objects[n].items.count(Fuel), 9);
        assert!(!s.g.story.has("flag_protocol_f_found"));
        s.transfer_box(n, 2, Some(TOTAL - 1));
        assert!(s.g.story.has("flag_protocol_f_found"));
        s.transfer_box(n, CHEST, Some(40));
        assert_eq!(s.g.quick[0], None);
        assert_eq!(s.g.equipped, None);
    }
    #[test]
    fn drag_preserves_items_and_positions() {
        let mut s = Session::default();
        s.open(Bag);
        let items = s.g.bag.0.clone();
        let a = s.cell_item(0);
        let b = s.cell_item(1);
        s.move_cell(0, 29);
        s.move_cell(29, 1);
        assert_eq!(s.cell_item(29), b);
        s.move_cell(1, GRID + 2);
        assert_eq!(s.g.quick[2], a);
        s.move_cell(GRID + 2, 24);
        assert_eq!(s.g.quick[2], None);
        s.g = serde_json::from_str(&serde_json::to_string(&s.g).unwrap()).unwrap();
        s.open(Bag);
        assert_eq!(s.cell_item(24), a);
        assert_eq!(items, s.g.bag.0);
        for i in 0..GRID + 3 {
            let (x, y, _) = cell(i);
            assert_eq!(hit(Vec2::new(x + 32., y + 32.)), Some(i));
        }
    }
}
