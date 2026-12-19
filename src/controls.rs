use crate::runtime::*;
use crate::{
    items::{Item, Item::*, RECIPES},
    save,
    sim::*,
    world::*,
};
use std::path::Path;
use KeyCode::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Start,
    Confirm,
    Options,
    Play,
    Pause,
    Bag,
    Skills,
    Body,
    Craft,
    Box(usize),
    Talk(usize),
    Lab,
    Archive,
    Scene(bool),
    Death,
    Help,
}
use Page::{Help, Pause, *};
#[path = "pack.rs"]
pub mod pack;

pub struct Session {
    pub cfg: crate::settings::Config,
    pub tab: usize,
    pub binding: Option<usize>,
    pub zoom: [f32; 80],
    pub camera:crate::camera::Camera,
    pub g: Game,
    pub page: Page,
    pub row: usize,
    pub part: usize,
    pub time: f32,
    pub elapsed: f32,
    pub volume: f32,
    pub weather: bool,
    pub effects: bool,
    pub playing: bool,
    pub caption: String,
    pub quick: usize,
    pub last: Page,
    pub scale: f32,
    pub pointer: Option<Vec2>,
    pub drag: Option<(usize, Vec2)>,
    pub dragging: bool,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            g: Game::default(),
            cfg: Default::default(),
            tab: 0,
            binding: None,
            zoom: [0.; 80],
            camera:Default::default(),
            page: Start,
            row: 0,
            part: 0,
            time: 0.,
            elapsed: 0.,
            volume: 0.55,
            weather: true,
            effects: true,
            playing: false,
            caption: String::new(),
            quick: 0,
            last: Start,
            scale: 1.,
            pointer: None,
            drag: None,
            dragging: false,
        }
    }
}
pub fn lab_options() -> [&'static str; 14] {
    [
        "Травма выбранной зоны",
        "Перелом и кровотечение",
        "Загрязнение раны",
        "Следующая стадия заражения",
        "Восстановить организм",
        "Райан: физический / воспринимаемый",
        "Запись просмотрена",
        "Флешка Майкла",
        "Запись сохранена",
        "Разрешение на публикацию",
        "Доверие Эмили +15",
        "Авторитет +15",
        "Протокол Ф найден",
        "Сбросить отношения и флаги",
    ]
}
impl Session {
    pub fn open(&mut self, p: Page) {
        self.last = self.page;
        self.page = p;
        self.zoom.fill(0.);
        self.binding = None;
        self.drag = None;
        self.dragging = false;
        self.row = 0;
        if p == Bag {
            self.sync_grid();
            self.row = self.g.layout.iter().position(Option::is_some).unwrap_or(0);
        }
        self.time = 0.;
        if let Box(n) = p {
            self.sync_box(n);
            self.row = self.g.objects[n]
                .cells
                .iter()
                .position(Option::is_some)
                .unwrap_or(0);
        }
        self.g.ttl = 0.;
    }
    pub fn save(&mut self) {
        match save::write(Path::new("saves"), &self.g) {
            Ok(()) => self.g.tell("Контрольная точка записана"),
            Err(e) => self.g.tell(format!("Не удалось сохранить: {e}")),
        }
    }
    fn load(&mut self) {
        match save::read(Path::new("saves")) {
            Ok(g) => {
                self.g = g;
                self.playing = true;
                self.open(Play);
                self.g.tell("Прогресс восстановлен")
            }
            Err(_) => self.g.tell("Нет доступной контрольной точки"),
        }
    }
    pub fn meds(&self) -> Vec<Item> {
        self.g
            .bag
            .0
            .iter()
            .filter_map(|&(i, _)| i.medical().then_some(i))
            .collect()
    }
    fn scene(&mut self, text: &str, critical: bool) {
        self.caption = text.into();
        self.open(Scene(critical));
        self.g.sound = 6
    }
    fn interact(&mut self) {
        if self.g.hidden {
            self.g.hidden = false;
            return;
        }
        let Some(n) = self.g.near() else {
            if (self.g.story.ryan_x - self.g.x).abs() < 100. {
                self.open(Talk(7))
            }
            return;
        };
        let o = &self.g.objects[n];
        let kind = o.kind;
        let x = o.x;
        let active = o.active;
        let depth = o.depth;
        if kind == Kind::Door && x == 610. && self.g.raid {
            self.g.tell("Во время атаки ворота заклинило");
            return;
        }
        if o.locked {
            if x == 4700. {
                self.g.tell("Нужен сигнал с пульта");
                return;
            }
            if self.g.bag.count(Key) == 0 && self.g.bag.count(Tool) == 0 {
                self.g.tell("Нужен ключ или инструмент");
                return;
            }
            self.g.objects[n].locked = false
        }
        if self.g.special(n) {
            return;
        }
        match kind {
            Kind::Portal(id) => self.g.visit(id, x, depth),
            Kind::Loot | Kind::Lab | Kind::Stash | Kind::Vehicle => {
                if kind == Kind::Vehicle {
                    self.g.noise = Some((x, 228.))
                }
                self.open(Box(n))
            }
            Kind::Bench => self.open(Craft),
            Kind::Checkpoint => self.save(),
            Kind::Npc(i) => {
                self.g.life.recipes |= 1 << (i % 7);
                self.open(Talk(i))
            }
            Kind::Trial => self.open(Lab),
            Kind::Terminal => self.open(Archive),
            Kind::Gate => self.g.raid(),
            Kind::Camera => {
                let msg = if self.g.story.ghost() {
                    "ЗАПИСЬ   /   В кадре только Алекс. У стены никого нет."
                } else {
                    "ЗАПИСЬ   /   Алекс и Райан стоят у входа в убежище."
                };
                self.scene(msg, false)
            }
            Kind::Phone => {
                self.g.story.set("flag_mother_called");
                self.scene(
                    "Городские службы   /   Оставайтесь в помещении. Не выходите на улицу.",
                    false,
                )
            }
            Kind::Mirror => {
                self.g.story.distortion = 2.;
                self.g.tell("Отражение запаздывает…")
            }
            Kind::Hide => {
                self.g.hidden = true;
                self.g.torch = false;
                self.g.tell("В укрытии • E выйти")
            }
            Kind::Window => {
                let dest = x + if self.g.x <= x { 72. } else { -72. };
                if !blocked(&self.g.objects, self.g.x, dest) {
                    self.g.x = dest;
                    self.g.vy = 165.;
                    self.g.noise = Some((x, 165.))
                }
            }
            Kind::Switch => {
                for door in &mut self.g.objects {
                    if door.x == 4700. {
                        door.locked = false
                    }
                }
                self.g.tell("Пожарная дверь разблокирована")
            }
            Kind::Radio => {
                self.g.life.radio = !self.g.life.radio;
            }
            Kind::Door | Kind::Generator => {
                if kind == Kind::Generator && !active && !self.g.bag.take(Fuel, 1) {
                    self.g.tell("Нужно топливо");
                    return;
                }
                self.g.objects[n].active = !active;
                self.g.noise = Some((x, 256.));
                self.g.sound = 3;
                self.g.tell(if active {
                    "Закрыто / выключено"
                } else {
                    "Открыто / включено"
                })
            }
        }
    }
    fn lab(&mut self) {
        let g = &mut self.g;
        let p = self.part;
        match self.row {
            0 => g.body.hurt(p, 22., false, 7),
            1 => g.body.hurt(p, 34., false, 6),
            2 => g.body.parts[p].dirty = true,
            3 => {
                g.body.stage = (g.body.stage + 1) % 5;
                g.body.incubation = 0.
            }
            4 => g.body = Default::default(),
            5 | 6 | 7 | 8 | 9 | 12 => {
                let f = match self.row {
                    5 => "flag_ryan_dead",
                    6 => "flag_ryan_truth_seen",
                    7 => "flag_flash_taken",
                    8 => "flag_cctv_saved",
                    9 => "flag_publish_chosen",
                    _ => "flag_protocol_f_found",
                };
                if !g.story.flags.remove(f) {
                    g.story.set(f)
                }
            }
            10 => g.story.trust(0, 15),
            11 => g.story.lead(15),
            _ => g.story = Default::default(),
        }
        g.sound = 4;
        g.tell("Изменение применено • Esc выйти")
    }
    fn talk(&mut self, n: usize) {
        let r = self.row;
        self.open(Play);
        let g = &mut self.g;
        if n == 7 {
            if !g.story.ghost() {
                g.story.trust(n, if r == 0 { 5 } else { -5 })
            }
            g.tell(if g.story.ghost() {
                "Райан: Я ведь всегда был рядом. Всегда был рядом."
            } else {
                "Райан: Ладно. Я всё равно с тобой."
            });
            return;
        }
        let flag = format!("help_{n}");
        if r == 0 {
            let item = [Water, Bandage, Wood, Snack, Fuel, Water, Can][n];
            if g.story.has(&flag) {
                g.tell("Мы уже договорились. Спасибо.");
                return;
            }
            if !g.bag.take(item, 1) {
                g.tell(format!("Нужен предмет: {}", item.name()));
                return;
            }
            g.story.set(&flag);
            g.story.trust(n, 25);
            g.story.lead(15);
            if n == 4 {
                g.story.trust(5, 25)
            }
            if n == 6 && !g.bag.add(Round, 10, g.cap) {
                g.objects.push(Object::drop(g.x, Round, 10).at(g.depth))
            }
            g.clean();
            g.tell("Помощь принята • доверие +25, авторитет +15")
        } else if r == 1 {
            let key = format!("honest_{n}");
            if !g.story.has(&key) {
                g.story.set(&key);
                g.story.trust(n, 10);
                g.story.lead(5)
            }
            g.tell(if g.story.ghost() {
                "С кем ты сейчас говорил, Алекс?"
            } else {
                "Райан, присмотри за другом."
            })
        } else {
            let key = format!("refused_{n}");
            if !g.story.has(&key) {
                g.story.set(&key);
                g.story.trust(n, -20);
                g.story.lead(-15);
                if n == 0 {
                    g.story.set("flag_emily_refused")
                }
                if n == 4 {
                    g.story.trust(4, -5)
                }
            }
            g.tell("Тебе это ещё припомнят.")
        }
    }
    fn action(&mut self, i: Item) {
        if self.g.use_item(i, self.part) {
            self.page = Play;
            self.time = 0.
        }
    }
    pub fn hover(&self, p: Vec2) -> Option<usize> {
        let hit = |x: f32, y: f32, w: f32, h: f32| {
            p.x >= x && p.x < x + w && p.y >= y - h / 2. && p.y < y + h / 2.
        };
        let list = |x, y: f32, w, dy: f32, n: usize| {
            (0..n).find(|&i| hit(x, y + i as f32 * dy, w, dy.min(39.)))
        };
        match self.page {
            Start => list(76., 414., 335., 50., 4),
            Options => crate::settings::hit(self.tab, p),
            Pause | Confirm => list(
                184.,
                193.,
                462.,
                49.,
                if self.page == Options {
                    4
                } else if self.page == Pause {
                    6
                } else {
                    2
                },
            ),
            Help => hit(142., 356., 996., 594.).then_some(0),
            Death => {
                if hit(160., 477., 340., 38.) {
                    Some(0)
                } else {
                    hit(522., 477., 230., 38.).then_some(1)
                }
            }
            Play => (0..3).find(|&i| hit(505. + 92. * i as f32, 659., 86., 80.)),
            Skills => (0..15).find(|&i| {
                hit(
                    186. + (i % 5) as f32 * 183.,
                    252. + (i / 5) as f32 * 116.,
                    172.,
                    94.,
                )
            }),
            Bag => pack::hit(p),
            Craft => list(185., 195., 400., 48., RECIPES.len()),
            Body => list(702., 217., 369., 36., self.meds().len()),
            Box(_) => pack::box_hit(p),
            Talk(_) => list(188., 357., 665., 52., 3),
            Archive => list(183., 206., 395., 56., 4),
            _ => None,
        }
    }
    fn menu(&mut self, k: &ButtonInput<KeyCode>) {
        let key = |b| k.just_pressed(b);
        let accept = key(Enter) || key(Space) || key(KeyE);
        let page = self.page;
        if key(Escape) {
            match page {
                Start => {}
                Options | Help => self.open(if self.playing { Pause } else { Start }),
                Death => {
                    self.playing = false;
                    self.open(Start)
                }
                Confirm => self.open(Start),
                Scene(true) if self.time < 5. => {}
                _ => self.open(Play),
            }
            return;
        }
        if page == Options {
            self.configure(k);
            return;
        }
        if matches!(page, Scene(_)) {
            if (accept && (page == Scene(false) || self.time > 5.)) || self.time > 9. {
                self.open(Play)
            }
            return;
        }
        if page == Skills && key(KeyP)
            || page == Bag && (key(KeyE) || key(KeyI))
            || page == Body && key(KeyH)
            || page == Craft && key(KeyC)
        {
            self.open(Play);
            return;
        }
        if let Box(n) = page {
            if key(KeyF) {
                self.open(Play);
                return;
            }
            if self.drag.is_some() {
                return;
            }
            let dx =
                (key(ArrowRight) || key(KeyD)) as isize - (key(ArrowLeft) || key(KeyA)) as isize;
            let dy = (key(ArrowDown) || key(KeyS)) as isize - (key(ArrowUp) || key(KeyW)) as isize;
            self.row = pack::box_step(self.row, dx, dy, key(Tab));
            if accept {
                self.transfer_box(n, self.row, None);
            }
            return;
        }
        let len = match page {
            Start => 4,
            Pause => 6,
            Confirm | Death => 2,
            Options => 4,
            Help => 1,
            Skills => 15,
            Bag => pack::GRID + 3,
            Body => self.meds().len(),
            Craft => RECIPES.len(),
            Talk(_) => 3,
            Lab => lab_options().len(),
            Archive => 4,
            _ => 1,
        }
        .max(1);
        let step = (key(ArrowDown) || key(KeyS)) as isize - (key(ArrowUp) || key(KeyW)) as isize;
        let horizontal =
            (key(ArrowRight) || key(KeyD)) as isize - (key(ArrowLeft) || key(KeyA)) as isize;
        if page == Bag {
            if self.drag.is_some() {
                return;
            }
            if step != 0 || horizontal != 0 {
                self.row = (self.row as isize + step * pack::COLS as isize + horizontal)
                    .rem_euclid(pack::GRID as isize) as usize;
            }
        } else {
            self.row = (self.row.min(len - 1) as isize + step).rem_euclid(len as isize) as usize;
        }
        let r = self.row;
        if page == Skills && (horizontal != 0 || step != 0) {
            self.row = (self.row as isize + 4 * step + horizontal).rem_euclid(15) as usize;
            return;
        }
        if matches!(page, Lab | Body) {
            self.part = (self.part as isize + horizontal).rem_euclid(8) as usize
        }
        if page == Bag {
            if let Some(i) = self.cell_item(r) {
                if let Some(q) = [Digit1, Digit2, Digit3].iter().position(|&b| key(b)) {
                    for slot in &mut self.g.quick {
                        if *slot == Some(i) {
                            *slot = None
                        }
                    }
                    self.g.quick[q] = Some(i);
                    self.g.tell(format!("Слот {}: {}", q + 1, i.name()))
                }
                if key(KeyX) {
                    self.g.bag.take(i, 1);
                    self.g
                        .objects
                        .push(Object::drop(self.g.x, i, 1).at(self.g.depth));
                    self.g.clean();
                    self.sync_grid();
                    self.g.noise = Some((self.g.x, 103.));
                    return;
                }
            }
        }
        if page == Talk(0)
            && key(KeyT)
            && self.g.story.has("help_0")
            && !self.g.story.has("emily_rescue")
            && self.g.bag.take(Kit, 1)
        {
            self.g.story.trust(0, 25);
            self.g.story.set("emily_rescue");
            self.g.story.lead(15);
            self.open(Play);
            self.g.tell("Эмили спасла раненого • доверие +25");
            return;
        }
        if !accept {
            return;
        }
        match page {
            Start => match r {
                0 => {
                    if Path::new("saves/checkpoint.json").exists() {
                        self.open(Confirm)
                    } else {
                        self.new_game()
                    }
                }
                1 => self.load(),
                2 => self.open(Options),
                _ => self.open(Help),
            },
            Confirm => {
                if r == 1 {
                    self.new_game()
                } else {
                    self.open(Start)
                }
            }
            Help => self.open(if self.playing { Pause } else { Start }),
            Pause => match r {
                0 => self.open(Play),
                1 => self.save(),
                2 => self.load(),
                3 => self.open(Options),
                4 => self.open(Help),
                _ => {
                    self.playing = false;
                    self.open(Start)
                }
            },
            Death => {
                if r == 0 {
                    self.load()
                } else {
                    self.playing = false;
                    self.open(Start)
                }
            }
            Skills => self.g.learn(TREE[r]),
            Bag => {
                if let Some(i) = self.cell_item(r) {
                    if i.medical() {
                        self.open(Body);
                        self.row = self.meds().iter().position(|&m| m == i).unwrap_or(0)
                    } else {
                        self.action(i)
                    }
                }
            }
            Body => {
                if let Some(&i) = self.meds().get(r) {
                    self.action(i)
                }
            }
            Craft => {
                if self.g.life.recipes & (1 << r) == 0 {
                    self.g.tell("Нужна запись с рецептом");
                    return;
                }
                let recipe = &RECIPES[r];
                let bench = self
                    .g
                    .objects
                    .iter()
                    .any(|o| o.kind == Kind::Bench && self.g.distance(o) < 54.);
                if recipe.out == Pack && self.g.cap >= 20 {
                    self.g.tell("Рюкзак уже улучшен")
                } else if self
                    .g
                    .bag
                    .craft(recipe, self.g.cap, bench || self.g.skills[13] >= 2)
                {
                    self.g.clean();
                    self.g.tell(format!("Создано: {}", recipe.out.name()))
                } else {
                    self.g.tell("Нужны материалы, место или верстак")
                }
            }
            Talk(n) => {
                if self.time < 1.6 {
                    self.time = 2.
                } else {
                    self.talk(n)
                }
            }
            Lab => self.lab(),
            Archive => match r {
                0 => {
                    if self.g.story.ghost() {
                        self.g.story.set("flag_ryan_truth_seen");
                        self.scene(
                            "Архив   /   На записи Алекс один. Райан остался в прошлом.",
                            true,
                        )
                    } else {
                        self.g.tell("Нет записи о потере Райана")
                    }
                }
                1 => {
                    if self.g.story.has("flag_ryan_truth_seen")
                        && self.g.story.has("flag_flash_taken")
                    {
                        self.g.story.set("flag_cctv_saved");
                        self.g.tell("Запись сохранена")
                    } else {
                        self.g.tell("Нужны просмотренная запись и флешка")
                    }
                }
                2 => {
                    if self.g.story.has("flag_cctv_saved") {
                        self.g.story.set("flag_publish_chosen");
                        self.g.tell("Публикация разрешена")
                    } else {
                        self.g.tell("Нет сохранённой записи")
                    }
                }
                _ => {
                    let end = self.g.story.ending(self.g.body.stage);
                    self.scene(&format!("Проверка финала   /   {end}"), false)
                }
            },
            _ => {}
        }
    }
    fn new_game(&mut self) {
        self.camera=Default::default();self.g = Game::default();
        self.g.populate(self.cfg.density, self.cfg.crowd);
        self.part = 0;
        self.quick = 0;
        self.playing = true;
        self.open(Play);
        self.save();
        self.g
            .tell("W — через переулок к рынку и набережной     F — осмотреть")
    }
}
pub fn update(
    s: &mut Session,
    dt: f32,
    keyboard: &ButtonInput<KeyCode>,
    pad: &crate::touch::TouchPad,
    mouse: &ButtonInput<MouseButton>,
    window: &Screen,
) {
    if let Some(i) = s.binding {
        if let Some(&key) = keyboard.taps.first() {
            s.bind(i, key);
        }
        return;
    }
    let mut k = if s.page == Play {
        keyboard.mapped(|key| s.cfg.translate(key))
    } else {
        keyboard.clone()
    };
    for &key in &pad.held {
        k.press(key);
        if !pad.taps.contains(&key) && !keyboard.just_pressed(key) {
            k.clear_just_pressed(key);
        }
    }

    s.scale = (window.width() / 1280.).min(window.height() / 720.);
    s.time += dt;
    s.elapsed += dt;
    if matches!(s.page, Play | Box(_)) {
        for e in &mut s.g.enemies {
            if e.falling > 0. {
                e.falling = (e.falling - dt).max(0.);
            }
        }
    }
    if s.page == Death && s.time < 1.35 {
        return;
    }
    let cursor = if s.page==Play{None}else{window
        .cursor_position()
        .map(|pos| (pos - window.size() * 0.5) / s.scale.max(0.01) + Vec2::new(640., 360.))};
    let click = mouse.just_pressed(MouseButton::Left);
    let cancel_drag = s.drag.is_some();
    if matches!(s.page, Bag | Box(_)) {
        s.pack_mouse(cursor, &mouse, &mut k, window.focused);
        if s.page == Play {
            return;
        }
    } else if cursor != s.pointer || click {
        s.pointer = cursor;
        if let Some(p) = cursor {
            if let Some(r) = s.hover(p) {
                if s.page == Play {
                    if click {
                        s.quick = r;
                        if let Some(item) = s.g.quick[r] {
                            s.action(item)
                        }
                        return;
                    }
                } else {
                    s.row = r;
                    if click {
                        k.press(Enter)
                    }
                }
            }
        }
    }
    if !cancel_drag && s.page != Play && mouse.just_pressed(MouseButton::Right) {
        k.press(Escape)
    }
    let key = |b| k.just_pressed(b);
    let down = |b| k.pressed(b);
    if s.page==Bag&&key(Tab){s.open(Play);return;}if s.page != Play {
        if let Box(n) = s.page {
            s.g.factions(dt, Some(n));
        }
        s.g.ttl -= dt;
        s.menu(&k);
        return;
    }
    if key(Escape) {
        s.open(Pause);
        return;
    }
    if key(Tab){s.open(Bag);return;} if key(F1) {
        s.open(Help);
        return;
    }
    if key(F9) {
        s.load();
        return;
    }
    if key(F5) {
        s.save()
    }
    if key(KeyB) {
        s.g.life.radio = !s.g.life.radio;
    }
    if s.g.life.radio {
        s.g.tune(
            dt,
            down(ArrowRight) as i32 - down(ArrowLeft) as i32,
            key(Enter),
        );
    }
    if key(KeyZ) && s.g.vault.is_none() {
        s.g.rest();
    }
    if key(KeyL) && !s.g.hidden {
        s.g.torch = !s.g.torch
    }
    if key(KeyX) {
        s.g.job = None
    }
    if s.g.vault.is_none() && s.g.job.is_none() && s.g.body.blackout <= 0. && s.g.caught <= 0. {
        if key(KeyF) {
            s.interact();
            return;
        }
        if !s.g.hidden {
            if key(KeyP) {
                s.open(Skills);
                return;
            }
            if key(KeyE) || key(KeyI) {
                s.open(Bag);
                return;
            }
            if key(KeyH) {
                s.open(Body);
                return;
            }
            if key(KeyC) {
                s.open(Craft);
                return;
            }
            if key(KeyT) && (s.g.story.ryan_x - s.g.x).hypot(s.g.ryan_z - s.g.depth) < 105. {
                s.open(Talk(7));
                return;
            }
            if key(Digit1) || key(Digit2) || key(Digit3) || key(KeyQ) {
                if let Some(n) = [Digit1, Digit2, Digit3].iter().position(|&b| key(b)) {
                    s.quick = n
                }
                if let Some(i) = s.g.quick[s.quick] {
                    s.action(i)
                }
            }
            if key(KeyG) {
                let p = s.part;
                s.g.use_item(Bottle, p);
            }
        }
    }
    s.camera.advance(dt);let basis=s.camera.basis();let movement=basis.world(down(KeyD)as u8 as f32-down(KeyA)as u8 as f32,down(KeyS)as u8 as f32-down(KeyW)as u8 as f32);
    let c=Input{axis:movement.x,forward:movement.y,face:-basis.down.x,aim_z:-basis.down.y,
        run: down(ControlLeft) || down(ControlRight),
        jump: key(Space),
        aim: mouse.pressed(MouseButton::Right) || down(KeyV),
        shoot: mouse.just_pressed(MouseButton::Left) || key(KeyJ),
        heavy: key(KeyK),
        reload: key(KeyR),
        sneak: down(ShiftLeft) || down(ShiftRight),
        ..Default::default()};
    s.g.life.rain = s.weather;
    s.g.tick(dt, c);
    if s.g.body.dead() {
        s.g.ttl = 0.;
        s.open(Death)
    } else if s.g.autosave {
        s.g.autosave = false;
        s.save()
    }
}
