#[path = "interface.rs"]
mod interface;
#[path = "inventory.rs"]
mod inventory;
use crate::{
    body::*,
    controls::{lab_options, Page::*, Session},
    items::{Item, RECIPES},
    sim::{slot, Action, Game},
    story::*,
    world::State,
};

const WHITE: u32 = 0xedece1;
const GOLD: u32 = 0xf2b86f;
const GREY: u32 = 0x9ab1b6;
const RED: u32 = 0xed7764;
const MINT: u32 = 0x8ad2ba;
const DARK: u32 = 0x091319;
#[derive(Default)]
struct Canvas {
    b: Vec<(f32, f32, f32, f32, u32, f32, f32, f32)>,
    t: Vec<(f32, f32, f32, u32, String, f32)>,
    z: f32,
}
impl Canvas {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32) {
        self.alpha(x, y, w, h, col, 1.)
    }
    fn alpha(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32, a: f32) {
        self.z += 0.01;
        self.b
            .push((x + w / 2., y + h / 2., w, h, col, a, 0., self.z))
    }
    fn text(&mut self, x: f32, y: f32, size: f32, col: u32, msg: impl Into<String>) {
        self.z += 0.01;
        self.t.push((
            x,
            y,
            if size < 20. { size + 2. } else { size },
            col,
            msg.into(),
            self.z,
        ))
    }
    fn button(&mut self, x: f32, y: f32, w: f32, label: &str, active: bool) {
        if active {
            self.alpha(x, y - 17., w, 34., GOLD, 0.19);
            self.rect(x, y - 17., 4., 34., GOLD);
            self.rect(x + w - 11., y - 3., 6., 6., GOLD)
        }
        self.text(x + 15., y, 19., if active { GOLD } else { WHITE }, label)
    }
    fn hud(&mut self, g: &Game) {
        self.status(g);
        let mut alerts = vec![];
        if g.body.parts.iter().any(|z| z.bleed > 0) {
            alerts.push("Кровотечение")
        }
        if g.body.mobility() < 0.7 {
            alerts.push("Хромота")
        }
        if g.body.stage > 0 {
            alerts.push("Заражение")
        }
        if g.body.water < 12. {
            alerts.push("Жажда")
        }
        if g.body.food < 12. {
            alerts.push("Голод")
        }
        self.text(154., 76., 16., RED, alerts.join("  •  "));
        if !g.raid {
            if let Some(e) = g
                .enemies
                .iter()
                .filter(|e| e.hp > 0. && matches!(e.state, State::Chase | State::Attack))
                .min_by_key(|e| (e.x - g.x).hypot(e.depth - g.depth) as i32)
            {
                self.text(564., 52., 20., RED, e.name())
            }
        }

        if g.raid {
            self.text(
                500.,
                52.,
                20.,
                GOLD,
                format!("Оборона   /   {:.0}%", g.integrity),
            )
        }
        let prompt = if let Some((a, t)) = g.job {
            match a {
                Action::Heal(i, _) => format!("{}  {:.1} с   •   X отменить", i.name(), t),
                Action::Unjam(_) => format!("Устранение осечки  {:.1} с", t),
                Action::Reload(_) => format!("Перезарядка  {:.1}", t),
                _ => String::new(),
            }
        } else if g.hidden {
            "F   Выйти".into()
        } else if let Some(n) = g.near() {
            format!("F    {}", g.objects[n].title)
        } else {
            String::new()
        };
        if !prompt.is_empty() {
            self.alpha(428., 543., 424., 40., DARK, 0.9);
            self.text(450., 563., 18., GOLD, prompt)
        }
    }
    fn panel(&mut self, s: &Session) {
        let g = &s.g;
        let p = s.page;
        let row = s.row;
        if p == Play {
            self.hud(g);
            return;
        }
        if matches!(p, Scene(_)) {
            self.rect(0., 0., 1280., 82., 0x05090b);
            self.rect(0., 594., 1280., 126., 0x05090b);
            self.text(122., 641., 22., WHITE, &s.caption);
            self.text(
                122.,
                680.,
                15.,
                GREY,
                if p == Scene(true) && s.time < 5. {
                    "Воспроизведение…"
                } else {
                    "Enter   Далее"
                },
            );
            return;
        }
        if p == Death {
            let fade = ((s.time - 0.55) / 0.8).clamp(0., 1.);
            self.alpha(0., 0., 1280., 720., 0x100c18, 0.84 * fade);
            if s.time < 1.35 {
                self.alpha(
                    0.,
                    0.,
                    1280.,
                    720.,
                    0x99212e,
                    0.19 * (1. - s.time * 3.).max(0.),
                );
                return;
            }
            self.alpha(0., 174., 1280., 353., 0x190f19, 0.88);
            self.rect(160., 176., 72., 4., RED);
            self.rect(232., 177., 880., 1., 0x63303a);
            self.text(
                160.,
                217.,
                18.,
                RED,
                "СВЯЗЬ ПРЕРВАНА     /     АЛЕКС КАРТЕР",
            );
            self.text(155., 290., 74., WHITE, "ВЫ ПОГИБЛИ");
            let reason = if g.life.temp < 32. {
                "Переохлаждение"
            } else if g.body.parts[0].hp <= 0. {
                "Критическое повреждение головы"
            } else {
                "Критическое повреждение торса"
            };
            self.text(163., 356., 23., GOLD, reason);
            self.text(
                163.,
                404.,
                18.,
                GREY,
                format!(
                    "{}    /    Время в пути   {:02}:{:02}",
                    g.location(),
                    g.clock as u32 / 60,
                    g.clock as u32 % 60
                ),
            );
            for (i, h) in [3., 3., 6., 14., 35., 76., 29., 13., 5., 3., 3., 3., 3., 3.]
                .into_iter()
                .enumerate()
            {
                self.rect(860. + i as f32 * 15., 290. - h / 2., 12., h, RED)
            }
            self.button(160., 477., 340., "Загрузить контрольную точку", row == 0);
            self.button(522., 477., 230., "В главное меню", row == 1);
            self.text(
                160.,
                565.,
                17.,
                GREY,
                "↑ ↓    Выбор       Enter    Подтвердить",
            );
            return;
        }
        if p == Start {
            self.alpha(0., 0., 1280., 720., DARK, 0.07);
            self.alpha(0., 0., 445., 720., DARK, 0.88);
            for n in 0..32 {
                self.alpha(
                    445. + n as f32 * 6.,
                    0.,
                    6.,
                    720.,
                    DARK,
                    0.88 - n as f32 * 0.0275,
                )
            }
            self.rect(0., 0., 1280., 16., DARK);
            self.rect(0., 704., 1280., 16., DARK);
            for n in 0..47 {
                let h =
                    3. + ((s.elapsed * 2. + n as f32 * 0.51).sin() * ((n * 37) % 15) as f32).abs();
                self.rect(
                    77. + n as f32 * 7.,
                    361. - h / 2.,
                    4.,
                    h,
                    if n % 9 == 0 { GOLD } else { 0x416466 },
                )
            }
            self.text(70., 300., 108., 0x923431, "RYAN");
            self.rect(76., 102., 53. + 12. * (s.elapsed * 1.75).sin(), 3., GOLD);
            let scan = 77. + (s.elapsed * 66.) % 323.;
            self.alpha(scan, 345., 2., 31., GOLD, 0.78);
            self.alpha(scan - 10., 348., 10., 25., GOLD, 0.09);
            self.text(
                76.,
                139.,
                15.,
                GOLD,
                "R I V E R T O N      /      P A      •      2 0 2 6",
            );
            self.text(70., 210., 69., WHITE, "ECHO OF");
            self.text(67., 296., 108., GOLD, "RYAN");
            for (i, v) in ["Новая игра", "Продолжить", "Настройки", "Управление"]
                .iter()
                .enumerate()
            {
                let y = 414. + i as f32 * 50.;
                let active = i == row;
                if active {
                    self.rect(76., y - 19., 329., 38., GOLD);
                    self.rect(406., y - 19., 5., 38., GOLD)
                }
                self.text(
                    89.,
                    y,
                    15.,
                    if active { DARK } else { GREY },
                    format!("0{}", i + 1),
                );
                self.text(135., y, 23., if active { DARK } else { WHITE }, *v)
            }
            self.text(76., 668., 15., GREY, "ЛКМ    Выбрать      ПКМ    Назад");
            self.alpha(913., 646., 327., 40., DARK, 0.83);
            self.rect(932., 663., 7., 7., RED);
            self.text(953., 666., 16., WHITE, "РИВЕРТОН    /    СИГНАЛ  04");
            return;
        }
        self.alpha(0., 0., 1280., 720., DARK, 0.57);
        self.alpha(142., 59., 996., 594., DARK, 0.97);
        if let Talk(i) = p {
            self.rect(186., 174., 121., 123., 0x273942);
            let palette = [
                0x987698, 0xc3cdbe, 0x53546a, 0x83943f, 0x863837, 0x445266, 0x95624c, 0xc35634,
            ];
            let face = [
                "   ######   ",
                "  #++++++#  ",
                " #++***+++# ",
                " #++++++### ",
                " #++#@@@#@# ",
                " #++@#@@#@# ",
                "  #+@@@@@@# ",
                "   #@@##@#  ",
                "  %%#@@@#%  ",
                " %%%*##*%%% ",
                "%%#%%%%%%#%%",
                "%%#%%#%%%#%%",
            ];
            for (r, line) in face.iter().enumerate() {
                for (k, ch) in line.bytes().enumerate() {
                    let c = match ch {
                        b'#' => 0x121725,
                        b'+' => {
                            if i == 7 {
                                0xce4432
                            } else {
                                0x593830
                            }
                        }
                        b'*' => 0xcd8b57,
                        b'@' => 0xeeb47e,
                        b'%' => palette[i],
                        _ => continue,
                    };
                    self.rect(186. + k as f32 * 10., 176. + r as f32 * 10., 10., 10., c)
                }
            }
        }
        self.rect(142., 59., 996., 3., 0x354c58);
        self.rect(142., 59., 136., 3., GOLD);
        self.rect(142., 650., 996., 3., 0x354c58);
        self.rect(184., 587., 910., 1., 0x30424a);
        if matches!(p, Craft | Body | Box(_)) {
            self.rect(627., 202., 1., 363., 0x30424a)
        }
        let title = match p {
            Bag => "Инвентарь",
            Skills => "Навыки выживания",
            Body => "Состояние Алекса",
            Craft => "Создание предметов",
            Box(n) => &g.objects[n].title,
            Talk(i) => NAMES[i],
            Pause => "Пауза",
            Options => "Настройки",
            Lab => "Стенд состояний",
            Archive => "Архив",
            Death => "Алекс погиб",
            Confirm => "Новая игра заменит контрольную точку",
            Help => "Управление",
            _ => "",
        };
        self.text(183., 108., 32., WHITE, title);
        self.text(965., 107., 14., GREY, "ECHO OF RYAN");
        self.rect(184., 140., 910., 1., 0x30424a);
        if p == Options {
            self.options(s);
            return;
        }
        let mut footer = "↑ ↓   Выбор       Enter   Подтвердить       Esc   Назад";
        match p {
            Pause | Options | Death | Confirm => {
                let list: Vec<String> = match p {
                    Pause => [
                        "Вернуться",
                        "Сохранить",
                        "Загрузить",
                        "Настройки",
                        "Управление",
                        "Главное меню",
                    ]
                    .map(String::from)
                    .to_vec(),
                    Options => vec![
                        format!("Громкость   ◀   {:.0}%   ▶", s.volume * 100.),
                        format!("Дождь: {}", on(s.weather)),
                        format!("Искажения: {}", on(s.effects)),
                        "Назад".into(),
                    ],
                    Death => vec!["Загрузить точку".into(), "В главное меню".into()],
                    _ => vec!["Отмена".into(), "Начать заново".into()],
                };
                for (i, v) in list.iter().enumerate() {
                    self.button(184., 193. + 49. * i as f32, 462., v, i == row)
                }
            }
            Help => {
                for (i, v) in [
                    "WASD  Движение   •   Ctrl  Бег   •   Shift  Тихий шаг",
                    "Space  Прыжок   •   У машины или забора: направление + Space",
                    "F  Действие / выход   •   L  Фонарь   •   T  Райан   •   F11  Экран",
                    "ЛКМ / J  Атака   •   ПКМ  Прицел   •   K  Сильный удар",
                    "R  Перезарядка / осечка   •   G  Бутылка   •   X  Отмена",
                    "E  Рюкзак   •   H  Здоровье   •   C  Рецепты   •   P  Навыки",
                    "1–3  Пояс   •   Q  Повторить   •   F5  Сохранить   •   F9  Загрузить",
                    "W / S  Выбор   •   Enter  Принять   •   Tab  Сторона ящика",
                    "F  Войти в дверь или люк   •   B  Радио   •   Z  Сон",
                ]
                .iter()
                .enumerate()
                {
                    self.text(
                        187.,
                        182. + i as f32 * 44.,
                        18.,
                        if i >= 7 { GOLD } else { WHITE },
                        *v,
                    )
                }
            }
            Bag => {
                self.inventory(s);
                footer="ЛКМ   Применить    Зажать и тянуть   Переместить    1–3   На пояс    X   Выбросить    E   Назад"
            }
            Skills => {
                self.tree(s);
                footer = "↑ ↓   Выбор      Enter / ЛКМ   Улучшить       P   Закрыть"
            }
            Box(n) => {
                self.storage(s, n);
                footer="ЛКМ / Enter   Перенести     Тянуть   Всю группу     Tab   Сменить сторону     F / Esc   Закрыть"
            }
            Body => {
                self.text(187.,174.,16.,GREY,format!("Боль {:.0}    Еда {:.0}    Вода {:.0}    Стадия заражения {}    Слабость {:.0} с",g.body.pain(),g.body.food,g.body.water,g.body.stage,g.body.weak));
                for (i, z) in g.body.parts.iter().enumerate() {
                    let y = 219. + i as f32 * 43.;
                    let c = if i == s.part {
                        GOLD
                    } else if z.hp < 40. {
                        RED
                    } else {
                        WHITE
                    };
                    self.text(188., y, 18., c, PARTS[i]);
                    self.text(347., y, 18., c, format!("{:.0}", z.hp));
                    let mut a = vec![];
                    if z.bleed == 1 {
                        a.push("Кровь")
                    }
                    if z.bleed == 2 {
                        a.push("Сильная кровь")
                    }
                    if z.fracture {
                        a.push("Перелом")
                    }
                    if z.splint > 0. {
                        a.push("Шина")
                    }
                    if z.dirty {
                        a.push(if z.infection > 45. {
                            "Инфекция"
                        } else {
                            "Грязь"
                        })
                    }
                    self.text(395., y, 14., RED, a.join(" / "))
                }
                for (i, v) in s.meds().iter().enumerate() {
                    let ok = g.body.duration(*v, s.part, g.safe()).is_ok();
                    self.button(
                        702.,
                        217. + i as f32 * 36.,
                        369.,
                        &format!(
                            "{} {}  ×{}",
                            if ok { "+" } else { "–" },
                            v.name(),
                            g.bag.count(*v)
                        ),
                        i == row,
                    )
                }
                footer="← →   Часть тела      ↑ ↓   Препарат      +   Подходит      Enter   Лечить      Esc   Назад"
            }
            Craft => {
                for (i, r) in RECIPES.iter().enumerate() {
                    self.button(
                        185.,
                        195. + i as f32 * 48.,
                        400.,
                        if g.life.recipes & (1 << i) == 0 {
                            "?   Нужен рецепт"
                        } else {
                            r.out.name()
                        },
                        row == i,
                    )
                }
                let r = &RECIPES[row];
                self.text(
                    655.,
                    200.,
                    20.,
                    GOLD,
                    if r.bench {
                        "Нужен верстак"
                    } else {
                        "Сборка в рюкзаке"
                    },
                );
                for (i, &(v, n)) in r.needs.iter().enumerate() {
                    let have = g.bag.count(v);
                    self.text(
                        655.,
                        256. + i as f32 * 40.,
                        19.,
                        if have >= n { MINT } else { RED },
                        format!("{}     {} / {}", v.name(), have, n),
                    )
                }
            }
            Talk(n) => {
                self.text(
                    337.,
                    196.,
                    18.,
                    GOLD,
                    format!(
                        "Доверие   {:+}     /     Авторитет   {}",
                        g.story.trust[n], g.story.authority
                    ),
                );
                let line = if n == 7 && g.story.ghost() {
                    "Ты же слышишь меня, Алекс? Слышишь меня?"
                } else {
                    LINES[n]
                };
                self.text(
                    337.,
                    253.,
                    21.,
                    WHITE,
                    line.chars()
                        .take((s.time * 38.) as usize)
                        .collect::<String>(),
                );
                for (i, v) in if n == 7 {
                    ["Я с тобой.", "Пойдём.", "Помолчи немного."]
                } else {
                    [
                        "Помочь / обменяться",
                        "Честно рассказать о случившемся",
                        "Отказать и пригрозить",
                    ]
                }
                .iter()
                .enumerate()
                {
                    self.button(188., 357. + i as f32 * 52., 665., v, i == row)
                }
                if n == 0 && g.story.has("help_0") {
                    self.text(190., 539., 17., GOLD, "T   Передать аптечку для раненого")
                }
            }
            Lab => {
                for (i, v) in lab_options().iter().enumerate() {
                    self.button(
                        181. + (i / 7) as f32 * 468.,
                        197. + (i % 7) as f32 * 47.,
                        448.,
                        v,
                        i == row,
                    )
                }
                self.text(
                    188.,
                    538.,
                    18.,
                    GOLD,
                    format!(
                        "{} {:.0}   /   Заражение {}   /   Райан: {}   /   Финал: {}",
                        PARTS[s.part],
                        g.body.parts[s.part].hp,
                        g.body.stage,
                        if g.story.ghost() {
                            "образ"
                        } else {
                            "жив"
                        },
                        g.story.ending(g.body.stage)
                    ),
                );
                footer = "← →   Часть тела      ↑ ↓   Тест      Enter   Применить      Esc   Выйти"
            }
            Archive => {
                for (i, v) in [
                    "Посмотреть запись",
                    "Сохранить на флешку",
                    "Выбрать публикацию",
                    "Проверить финал",
                ]
                .iter()
                .enumerate()
                {
                    self.button(183., 206. + i as f32 * 56., 395., v, i == row)
                }
                for (i, v) in [
                    "flag_flash_taken",
                    "flag_ryan_truth_seen",
                    "flag_cctv_saved",
                    "flag_publish_chosen",
                    "flag_protocol_f_found",
                ]
                .iter()
                .enumerate()
                {
                    self.text(
                        659.,
                        207. + i as f32 * 40.,
                        16.,
                        if g.story.has(v) { MINT } else { GREY },
                        format!("{}    {}", if g.story.has(v) { "+" } else { "–" }, v),
                    )
                }
                self.text(
                    185.,
                    522.,
                    18.,
                    GOLD,
                    format!(
                        "Доверие {:.0}    /    Эмили {}    /    Авторитет {}    /    Стадия {}",
                        g.story.average(),
                        g.story.trust[0],
                        g.story.authority,
                        g.body.stage
                    ),
                )
            }
            _ => {}
        }
        self.text(185., 614., 16., GREY, footer)
    }
}
fn on(v: bool) -> &'static str {
    if v {
        "вкл"
    } else {
        "выкл"
    }
}
fn compose(s: &Session, pad: &crate::touch::TouchPad) -> Canvas {
    let mut cv = Canvas::default();

    cv.panel(&s);
    if pad.active {
        if s.page == Play {
            cv.alpha(47., 562., 176., 70., DARK, 0.81);
            cv.rect(114. + pad.stick * 62., 572., 42., 50., 0x56717a);
        }
        for b in crate::touch::TouchPad::buttons(s.page) {
            cv.alpha(b.x - b.w / 2., b.y - 27., b.w, 54., DARK, 0.91);
            cv.text(
                b.x - b.w / 2. + 7.,
                b.y,
                14.,
                if pad.held.contains(&b.key) {
                    GOLD
                } else {
                    WHITE
                },
                b.name,
            );
        }
    }
    if s.g.ttl > 0. {
        let top = if s.page == Play { 589. } else { 647. };
        cv.alpha(277., top, 735., 39., DARK, 0.95);
        cv.text(
            294.,
            top + 19.,
            18.,
            GOLD,
            s.g.message.chars().take(72).collect::<String>(),
        )
    }
    cv
}
#[path = "painter.rs"]
mod painter;
pub use painter::Painter;
