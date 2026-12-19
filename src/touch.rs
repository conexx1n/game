//! Touch controls use the same actions as the keyboard. Coordinates are in the 1280×720 design space.
use crate::controls::Page;
use crate::runtime::*;
use KeyCode::*;
pub struct Pad {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub name: &'static str,
    pub key: KeyCode,
}
const fn button(x: f32, y: f32, name: &'static str, key: KeyCode) -> Pad {
    Pad {
        x,
        y,
        w: 76.,
        name,
        key,
    }
}
pub const GAME: &[Pad] = &[
    button(256., 596., "Бег", ControlLeft),
    button(342., 596., "Тихо", ShiftLeft),
    button(800., 596., "Прыжок", Space),
    button(886., 596., "Действ.", KeyF),
    button(972., 596., "Цель", KeyV),
    button(1058., 596., "Удар", KeyJ),
    button(1144., 596., "Тяж.", KeyK),
    button(1170., 118., "Рюкзак", KeyI),
    button(1170., 182., "Тело", KeyH),
    button(1170., 246., "Крафт", KeyC),
    button(1170., 310., "Свет", KeyL),
    button(1170., 374., "Заряд", KeyR),
    button(1170., 438., "Бросок", KeyG),
    button(1170., 502., "Пауза", Escape),
    button(30., 155., "1", Digit1),
    button(30., 219., "2", Digit2),
    button(30., 283., "Райан", KeyT),
];
pub const MENU: &[Pad] = &[
    button(1160., 80., "Вверх", ArrowUp),
    button(1160., 146., "Вниз", ArrowDown),
    button(1160., 212., "Влево", ArrowLeft),
    button(1160., 278., "Вправо", ArrowRight),
    button(1160., 344., "OK", Enter),
    button(1160., 410., "Назад", Escape),
    button(1160., 476., "Tab", Tab),
    button(1160., 542., "1", Digit1),
    button(1160., 608., "2", Digit2),
];
#[derive(Default)]
pub struct TouchPad {
    pub active: bool,
    pub held: Vec<KeyCode>,
    pub taps: Vec<KeyCode>,
    pub stick: f32,
}
impl TouchPad {
    pub fn buttons(page: Page) -> &'static [Pad] {
        if page == Page::Play {
            GAME
        } else {
            MENU
        }
    }
}
impl TouchPad {
    pub fn collect(
        &mut self,
        touches: &std::collections::HashMap<u64, Vec2>,
        size: Vec2,
        page: Page,
    ) {
        let pad = self;
        let old = std::mem::take(&mut pad.held);
        pad.taps.clear();
        pad.stick = 0.;
        let scale = (size.x / 1280.).min(size.y / 720.).max(0.01);
        for pos in touches.values() {
            let p = (*pos - size * 0.5) / scale + Vec2::new(640., 360.);
            if page == Page::Play && p.x < 247. && p.y > 500. {
                if p.y < 563. {
                    pad.held.push(KeyW)
                } else if p.y > 623. {
                    pad.held.push(KeyS)
                }
                pad.stick = ((p.x - 135.) / 65.).clamp(-1., 1.);
                if pad.stick.abs() > 0.2 {
                    let key = if pad.stick < 0. { KeyA } else { KeyD };
                    pad.held.push(key)
                }
                continue;
            }
            for b in TouchPad::buttons(page) {
                if (p.x - b.x).abs() <= b.w / 2. && (p.y - b.y).abs() < 30. {
                    pad.held.push(b.key);
                    if !old.contains(&b.key) {
                        pad.taps.push(b.key)
                    }
                }
            }
        }
    }
}
