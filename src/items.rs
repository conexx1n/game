use serde::{Deserialize, Serialize};
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Item {
    Knife,
    Bat,
    Hammer,
    Pipe,
    Pistol,
    Revolver,
    Shotgun,
    Rifle,
    Compact,
    Pocket,
    Round,
    Shell,
    Cartridge,
    Bandage,
    Patch,
    Splint,
    Kit,
    Tourniquet,
    Pills,
    Antiseptic,
    Surgery,
    Serum,
    Protocol,
    Water,
    Can,
    Snack,
    Cloth,
    Tape,
    Wood,
    Pouch,
    Sewing,
    Bottle,
    Key,
    Fuel,
    Pack,
    Military,
    Tea,
    Cigarette,
    Herbs,
    Meat,
    Greens,
    Tool,
    Hide,
    Bone,
    Mutagen,
}
use Item::*;
pub const WEAPONS: [Item; 10] = [
    Knife, Bat, Hammer, Pipe, Pistol, Revolver, Shotgun, Rifle, Compact, Pocket,
];
#[derive(Clone, Copy)]
pub struct Stats {
    pub damage: f32,
    pub reach: f32,
    pub wind: f32,
    pub recovery: f32,
    pub mag: u8,
    pub ammo: Item,
    pub reload: f32,
}
impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Knife => "Нож",
            Bat => "Бита",
            Hammer => "Молоток",
            Pipe => "Труба",
            Pistol => "Пистолет",
            Revolver => "Револьвер",
            Shotgun => "Дробовик",
            Rifle => "Винтовка М-24",
            Compact => "Компакт К-8",
            Pocket => "Карманный П-6",
            Round => "Патроны",
            Shell => "Дробь",
            Cartridge => "Винт. патроны",
            Bandage => "Бинт",
            Patch => "Пластырь",
            Splint => "Шина",
            Kit => "Аптечка",
            Tourniquet => "Жгут",
            Pills => "Обезболивающее",
            Antiseptic => "Антисептик",
            Surgery => "Хир. набор",
            Serum => "Сыворотка-А",
            Protocol => "Протокол Ф",
            Water => "Вода",
            Can => "Консервы",
            Snack => "Батончик",
            Cloth => "Ткань",
            Tape => "Изолента",
            Wood => "Планка",
            Pouch => "Мед. сумка",
            Sewing => "Набор для шитья",
            Bottle => "Бутылка",
            Key => "Ключ",
            Tea => "Травяной чай",
            Cigarette => "Сигарета",
            Herbs => "Травы",
            Meat => "Сырое мясо",
            Hide => "Шкура",
            Bone => "Кость",
            Mutagen => "Мутантная ткань",
            Greens => "Овощи",
            Fuel => "Топливо",
            Pack => "Походный рюкзак",
            Military => "Тактический рюкзак",
            Tool => "Инструмент",
        }
    }
    pub fn weapon(self) -> Option<Stats> {
        let (damage, reach, wind, recovery, mag, ammo, reload) = match self {
            Knife => (22., 46., 0.12, 0.32, 0, Round, 0.),
            Bat => (39., 78., 0.29, 0.54, 0, Round, 0.),
            Hammer => (48., 50., 0.34, 0.6, 0, Round, 0.),
            Pipe => (43., 73., 0.31, 0.6, 0, Round, 0.),
            Pistol => (42., 490., 0.07, 0.27, 10, Round, 1.6),
            Revolver => (71., 530., 0.12, 0.49, 6, Round, 2.6),
            Shotgun => (115., 260., 0.12, 0.83, 4, Shell, 3.),
            Rifle => (138., 920., 0.24, 1.08, 5, Cartridge, 2.3),
            Compact => (34., 380., 0.05, 0.21, 8, Round, 1.25),
            Pocket => (29., 310., 0.045, 0.18, 6, Round, 1.1),
            _ => return None,
        };
        Some(Stats {
            damage,
            reach,
            wind,
            recovery,
            mag,
            ammo,
            reload,
        })
    }
    pub fn grams(self) -> u32 {
        match self {
            Knife => 220,
            Bat => 1050,
            Pipe => 1600,
            Hammer => 900,
            Compact => 540,
            Pocket => 395,
            Pistol => 780,
            Revolver => 1120,
            Shotgun => 3550,
            Rifle => 4290,
            Round => 12,
            Shell => 42,
            Cartridge => 26,
            Water => 600,
            Bottle => 320,
            Can => 450,
            Snack => 80,
            Cloth | Bandage => 60,
            Patch | Pills | Key => 15,
            Fuel => 4000,
            Kit => 850,
            Hide => 650,
            Bone => 280,
            Mutagen => 120,
            Wood | Tool => 1300,
            Military | Pack => 1200,
            _ => 200,
        }
    }
    pub fn slots(self) -> usize {
        match self {
            Key => 0,
            Bat | Pipe | Rifle | Shotgun => 3,
            Hammer | Kit | Surgery | Wood | Fuel => 2,
            _ => 1,
        }
    }
    pub fn stack(self) -> u16 {
        match self {
            Round | Shell | Cartridge => 30,
            Cloth | Tape | Patch | Bandage => 6,
            Water | Can | Snack | Bottle | Pills | Antiseptic | Serum => 3,
            _ => 1,
        }
    }
    pub fn medical(self) -> bool {
        matches!(
            self,
            Bandage
                | Patch
                | Splint
                | Kit
                | Tourniquet
                | Pills
                | Antiseptic
                | Surgery
                | Serum
                | Protocol
        )
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
pub struct Bag(pub Vec<(Item, u16)>);
impl Bag {
    pub fn kg(&self) -> f32 {
        self.0
            .iter()
            .map(|&(i, n)| i.grams() as f32 * n as f32)
            .sum::<f32>()
            / 1000.
    }
    pub fn count(&self, i: Item) -> u16 {
        self.0.iter().find(|p| p.0 == i).map_or(0, |p| p.1)
    }
    pub fn used(&self) -> usize {
        self.0
            .iter()
            .map(|&(i, n)| i.slots() * n.div_ceil(i.stack()) as usize)
            .sum()
    }
    pub fn put(&mut self, i: Item, n: u16) {
        if n == 0 {
            return;
        }
        if let Some(p) = self.0.iter_mut().find(|p| p.0 == i) {
            p.1 += n
        } else {
            self.0.push((i, n))
        }
    }
    pub fn take(&mut self, i: Item, n: u16) -> bool {
        if self.count(i) < n || n == 0 {
            return false;
        }
        if let Some(p) = self.0.iter_mut().find(|p| p.0 == i) {
            p.1 -= n
        }
        self.0.retain(|p| p.1 > 0);
        true
    }
    pub fn add(&mut self, i: Item, n: u16, cap: usize) -> bool {
        let mut next = self.clone();
        next.put(i, n);
        if next.used() > cap {
            return false;
        }
        *self = next;
        true
    }
    pub fn transfer(&mut self, to: &mut Bag, i: Item, cap: usize) -> bool {
        self.count(i) > 0 && to.add(i, 1, cap) && self.take(i, 1)
    }
    pub fn craft(&mut self, r: &Recipe, cap: usize, bench: bool) -> bool {
        if r.bench && !bench {
            return false;
        }
        let mut next = self.clone();
        for &(i, n) in r.needs {
            if !next.take(i, n) {
                return false;
            }
        }
        if !next.add(r.out, 1, cap) {
            return false;
        }
        *self = next;
        true
    }
}
pub struct Recipe {
    pub out: Item,
    pub needs: &'static [(Item, u16)],
    pub bench: bool,
}
pub const RECIPES: &[Recipe] = &[
    Recipe {
        out: Bandage,
        needs: &[(Cloth, 2), (Tape, 1)],
        bench: false,
    },
    Recipe {
        out: Kit,
        needs: &[(Bandage, 2), (Antiseptic, 1), (Pouch, 1)],
        bench: true,
    },
    Recipe {
        out: Splint,
        needs: &[(Wood, 2), (Cloth, 2)],
        bench: false,
    },
    Recipe {
        out: Pack,
        needs: &[(Cloth, 4), (Sewing, 1)],
        bench: true,
    },
    Recipe {
        out: Bat,
        needs: &[(Wood, 2), (Tape, 1)],
        bench: true,
    },
    Recipe {
        out: Tool,
        needs: &[(Pipe, 1), (Tape, 1)],
        bench: true,
    },
    Recipe {
        out: Tea,
        needs: &[(Water, 1), (Herbs, 1)],
        bench: false,
    },
    Recipe {
        out: Bottle,
        needs: &[(Water, 1), (Cloth, 1)],
        bench: false,
    },
];
