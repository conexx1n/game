use crate::{
    body::*,
    items::{Item::*, *},
    save,
    sim::*,
    story::*,
    world::*,
};
#[test]
fn death_frames_and_input_lock() {
    use crate::{
        controls::{update, Page, Session},
        pixel::Stage,
        runtime::{ButtonInput, KeyCode, Screen},
    };
    let mut s = Session::default();
    s.playing = true;
    s.open(Page::Play);
    s.g.body.parts[1].hp = 0.;
    let mut keys = ButtonInput::default();
    let pad = Default::default();
    let mouse = Default::default();
    let screen = Screen::default();
    update(&mut s, 0.016, &keys, &pad, &mouse, &screen);
    assert!(s.page == Page::Death);
    let mut stage = Stage::new();
    s.time = 0.1;
    let early = stage.render(&s).to_vec();
    keys.press(KeyCode::Escape);
    update(&mut s, 0.05, &keys, &pad, &mouse, &screen);
    assert!(s.page == Page::Death);
    s.time = 0.5;
    let middle = stage.render(&s).to_vec();
    s.time = 1.;
    let late = stage.render(&s);
    assert_ne!(early, middle);
    assert_ne!(middle, late);
    s.time = 1.5;
    update(&mut s, 0.016, &keys, &pad, &mouse, &screen);
    assert!(s.page == Page::Start);
}
#[test]
fn knife_five_strikes() {
    let mut g = Game::default();
    g.enemies.clear();
    g.x = 800.;
    g.tick(
        0.02,
        Input {
            shoot: true,
            ..Default::default()
        },
    );
    for _ in 0..30 {
        g.tick(0.02, Input::default())
    }
    assert_eq!(g.knife_hits, 0);
    let mut e = Enemy::new(825., Species::Heavy);
    e.stunned = 20.;
    g.enemies.push(e);
    for strike in 1..=5 {
        g.tick(
            0.02,
            Input {
                shoot: true,
                ..Default::default()
            },
        );
        for _ in 0..30 {
            g.tick(0.02, Input::default())
        }
        assert_eq!(g.bag.count(Knife), if strike == 5 { 0 } else { 1 });
    }
    assert!(g.equipped.is_none() && g.quick[0].is_none());
}
#[test]
fn jam_clear_and_preserve_ammo() {
    let mut g = Game::default();
    g.seed = 16;
    g.equipped = Some(Pistol);
    g.tick(
        0.01,
        Input {
            shoot: true,
            ..Default::default()
        },
    );
    for _ in 0..50 {
        g.tick(0.02, Input::default())
    }
    assert!(g.jam[4]);
    assert_eq!(g.mags[4], 6);
    g.tick(
        0.01,
        Input {
            reload: true,
            ..Default::default()
        },
    );
    for _ in 0..60 {
        g.tick(0.02, Input::default())
    }
    assert!(!g.jam[4]);
    assert_eq!(g.bag.count(Round), 15);
}
#[test]
fn skills_require_parent_and_weight_slows() {
    let mut g = Game::default();
    let mut heavy = g.clone();
    heavy.bag.put(Fuel, 1);
    let c = || Input {
        axis: 1.,
        ..Default::default()
    };
    g.tick(0.05, c());
    heavy.tick(0.05, c());
    assert!(heavy.x < g.x);
    g.learn(5);
    assert_eq!(g.points(), 1);
    g.learn(2);
    g.learn(5);
    assert_eq!(g.skills[5], 0);
    g.xp = 100;
    g.learn(5);
    assert_eq!(g.skills[5], 1);
    assert_eq!(g.points(), 0);
}
#[test]
fn sewer_save_and_return() {
    let mut g = Game::default();
    let n = g.objects.len();
    g.visit(1, -305., 49.);
    assert_eq!(
        g.objects
            .iter()
            .filter(|o| o.kind == Kind::Portal(0))
            .count(),
        30
    );
    g.enemies[0].hp = 0.;
    let root = std::path::PathBuf::from(format!("target/test-underground-{}", std::process::id()));
    save::write(&root, &g).unwrap();
    let mut g = save::read(&root).unwrap();
    assert_eq!(g.travel.id, 1);
    g.visit(0, -305., 49.);
    assert_eq!(g.objects.len(), n);
    g.visit(2, -226., -138.);
    assert!(g.enemies.is_empty());
    g.visit(0, 0., 127.);
    assert_eq!(g.x, -226.);
    g.visit(1, -305., 49.);
    assert_eq!(g.enemies[0].hp, 0.);
    std::fs::remove_file(root.join("checkpoint.json")).unwrap();
    std::fs::remove_dir(root).unwrap();
}
#[test]
fn menu_hit_regions() {
    let mut s = crate::controls::Session::default();
    use glam::Vec2;
    assert_eq!(s.hover(Vec2::new(140., 414.)), Some(0));
    assert_eq!(s.hover(Vec2::new(140., 514.)), Some(2));
    assert_eq!(s.hover(Vec2::new(710., 414.)), None);
    s.open(crate::controls::Page::Play);
    assert_eq!(s.hover(Vec2::new(720., 659.)), Some(2));
}
#[test]
fn city_loop() {
    let mut g = Game::default();
    for (u, v) in [(0., -1600.), (ALLEY, -1600.), (ALLEY, 0.), (0., 0.)] {
        for _ in 0..1100 {
            let dx: f32 = u - g.x;
            let dz: f32 = v - g.depth;
            if dx.hypot(dz) < 2. && g.vault.is_none() {
                break;
            }
            let axis = if dx.abs() > 2. { dx.signum() } else { 0. };
            let forward = if dz.abs() > 2. { dz.signum() } else { 0. };
            let jump = crate::obstacles::at(0, g.x + axis * 10., g.depth + forward * 10.).is_some();
            g.tick(
                1. / 60.,
                Input {
                    axis,
                    forward,
                    jump,
                    ..Default::default()
                },
            );
            assert!(pavement(g.x, g.depth));
        }
        assert!((u - g.x).hypot(v - g.depth) < 3., "{} {}", g.x, g.depth);
    }
    assert!(!passage(210., 0., 210., -800.));
    assert!(passage(0., 0., 0., -1600.));
}
#[test]
fn buildings_stop_motion() {
    let mut g = Game::default();
    g.x = 215.;
    for _ in 0..230 {
        g.tick(
            1. / 60.,
            Input {
                forward: -1.,
                ..Default::default()
            },
        )
    }
    assert!((-145. ..-140.).contains(&g.depth));
}
#[test]
fn locomotion_in_depth() {
    let mut g = Game::default();
    let mut diag = g.clone();
    for _ in 0..30 {
        g.tick(
            1. / 60.,
            Input {
                forward: -1.,
                ..Default::default()
            },
        );
        diag.tick(
            1. / 60.,
            Input {
                forward: -1.,
                axis: 1.,
                ..Default::default()
            },
        )
    }
    assert!(g.depth < -60. && g.x == 0.);
    assert!((diag.x.hypot(diag.depth) - g.depth.abs()).abs() < 0.01);
    let json = serde_json::to_vec(&diag).unwrap();
    let re: Game = serde_json::from_slice(&json).unwrap();
    assert_eq!(diag.depth, re.depth);
    for _ in 0..200 {
        g.tick(
            1. / 60.,
            Input {
                forward: 1.,
                ..Default::default()
            },
        )
    }
    assert_eq!(g.depth, 145.);
}
#[test]
fn combat_in_depth() {
    let mut g = Game::default();
    g.x = 900.;
    g.enemies = vec![
        Enemy::new(900., Species::Walker),
        Enemy::new(900., Species::Walker),
    ];
    g.enemies[0].depth = -34.;
    g.enemies[1].depth = 34.;
    g.story.set("flag_ryan_dead");
    g.tick(
        0.02,
        Input {
            aim: true,
            aim_z: -1.,
            shoot: true,
            ..Default::default()
        },
    );
    for _ in 0..8 {
        g.tick(0.02, Input::default())
    }
    assert!(g.enemies[0].hp < 75.);
    assert_eq!(g.enemies[1].hp, 75.);
}
#[test]
fn distance_to_objects() {
    let mut g = Game::default();
    g.x = 84.;
    g.depth = 99.;
    assert!(g.near().is_none());
    g.depth = -88.;
    assert!(g.objects[g.near().unwrap()].kind == Kind::Stash)
}
#[test]
fn capacity_and_transaction() {
    let mut b = Bag(vec![(Bat, 3), (Cloth, 2), (Tape, 1), (Water, 1)]);
    assert_eq!(b.used(), 12);
    assert!(!b.add(Rifle, 1, 12));
    assert!(b.add(Key, 1, 12));
    let before = b.clone();
    assert!(!b.craft(&RECIPES[1], 12, true));
    assert_eq!(b, before);
    assert!(b.craft(&RECIPES[0], 12, false));
    assert_eq!(b.count(Bandage), 1)
}
#[test]
fn no_loss_on_transfer() {
    let mut a = Bag(vec![(Rifle, 1)]);
    let mut b = Bag::default();
    assert!(!a.transfer(&mut b, Rifle, 2));
    assert_eq!(a.count(Rifle), 1);
    assert!(b.0.is_empty())
}
#[test]
fn critical_only() {
    for p in 0..8 {
        let mut body = Body::default();
        body.hurt(p, 105., false, 7);
        assert_eq!(body.dead(), p < 2)
    }
}
#[test]
fn splint_and_bleeding() {
    let mut b = Body::default();
    b.hurt(6, 35., false, 6);
    assert!(b.mobility() < 0.5);
    assert!(b.duration(Bandage, 6, true).is_err());
    b.apply(Tourniquet, 6);
    b.apply(Splint, 6);
    b.tick(36., true, 0.);
    assert!(b.mobility() > 0.8);
    assert_eq!(b.parts[1].hp, 100.)
}
#[test]
fn treatment_is_delayed() {
    let mut g = Game::default();
    g.body.hurt(1, 22., false, 7);
    assert!(g.use_item(Bandage, 1));
    assert_eq!(g.bag.count(Bandage), 2);
    for _ in 0..130 {
        g.tick(1. / 60., Input::default())
    }
    assert_eq!(g.bag.count(Bandage), 1);
    assert_eq!(g.body.parts[1].hp, 100.)
}
#[test]
fn infection() {
    let mut b = Body::default();
    b.hurt(3, 12., true, 1);
    assert_eq!(b.stage, 1);
    assert!(b.duration(Serum, 3, true).is_err());
    b.apply(Antiseptic, 3);
    assert!(b.duration(Serum, 3, true).is_ok());
    b.tick(181., true, 0.);
    assert_eq!(b.stage, 2);
    b.tick(181., true, 0.);
    assert!(b.duration(Serum, 3, true).is_err());
    assert!(b.duration(Protocol, 3, true).is_ok());
    assert!(b.duration(Protocol, 3, false).is_err());
    b.tick(181., true, 0.);
    assert!(b.duration(Protocol, 3, true).is_err())
}
#[test]
fn endings() {
    let mut s = Story::default();
    assert_eq!(s.ending(0), "Одиночка");
    s.set("flag_flash_taken");
    s.trust(0, 50);
    assert_eq!(s.ending(2), "Выход");
    assert_eq!(s.ending(3), "Одиночка");
    s.set("flag_protocol_f_found");
    s.lead(60);
    assert_eq!(s.ending(0), "Жертва");
    s.set("flag_ryan_truth_seen");
    s.set("flag_cctv_saved");
    s.set("flag_publish_chosen");
    assert_eq!(s.ending(0), "Правда");
    assert_eq!(s.ending(4), "Заражение")
}
#[test]
fn deer_flees_and_never_chases() {
    let mut e = Enemy::new(1000., Species::Deer);
    e.hostile = true;
    e.change(State::Chase);
    assert!(e.sense(0.05, 900., 0., 0., true, None, 0.) > 0.);
    assert!(!e.hostile);
    assert_eq!(e.state, State::Search);
    assert_eq!(e.sense(1.5, 650., 0., 0., false, None, 0.), 0.);
    assert_eq!(e.state, State::Idle);
    assert!(e.sense(0.05, 650., 0., 0., false, Some((1100., 500.)), 0.) < 0.);
}
#[test]
fn listener_hears_not_sees() {
    let mut e = Enemy::new(1000., Species::Listener);
    e.sense(0.1, 790., 0., 0., true, None, 0.);
    assert_eq!(e.state, State::Idle);
    e.sense(0.1, 790., 0., 0., false, Some((790., 100.)), 0.);
    assert_eq!(e.state, State::Alert);
    e.sense(0.5, 790., 0., 0., false, None, 0.);
    assert_eq!(e.state, State::Search)
}
#[test]
fn door_blocks_both_ways() {
    let v = layout();
    assert!(blocked(&v, 608., 611.));
    assert!(blocked(&v, 611., 607.));
    assert!(!blocked(&v, 500., 605.))
}
#[test]
fn ghost_does_not_fight() {
    let mut g = Game::default();
    g.x = 950.;
    g.story.ryan_x = 900.;
    g.enemies = vec![Enemy::new(900., Species::Walker)];
    g.story.set("flag_ryan_dead");
    g.tick(0.01, Input::default());
    assert!(g.enemies[0].stunned <= 0.);
    g.story.flags.clear();
    g.tick(0.01, Input::default());
    assert!(g.enemies[0].stunned > 0.)
}
#[test]
fn gun_and_reload() {
    let mut g = Game::default();
    g.equipped = Some(Pistol);
    // Both combatants must be outside the protected shelter and on the same side of the gate.
    g.x = 800.;
    g.enemies = vec![Enemy::new(940., Species::Walker)];
    g.tick(
        0.02,
        Input {
            aim: true,
            shoot: true,
            ..Default::default()
        },
    );
    for _ in 0..30 {
        g.tick(0.02, Input::default())
    }
    assert_eq!(g.mags[4], 5);
    assert!(g.enemies[0].hp < 75.);
    g.tick(
        0.02,
        Input {
            reload: true,
            ..Default::default()
        },
    );
    for _ in 0..100 {
        g.tick(0.02, Input::default())
    }
    assert_eq!(g.mags[4], 10);
    assert_eq!(g.bag.count(Round), 10)
}
#[test]
fn upgrade_old_city_once() {
    let root = std::path::PathBuf::from(format!("target/test-city-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let mut g = Game::default();
    let mut fresh = Game::default();
    fresh.populate(5, 5);
    let counts = (fresh.objects.len(), fresh.enemies.len());
    g.skills.truncate(6);
    g.objects
        .retain(|o| o.depth >= -145. && !matches!(o.kind, Kind::Portal(_)));
    g.quick.truncate(2);
    g.mags.truncate(8);
    g.enemies.retain(|e| e.home_z >= -145.);
    std::fs::write(
        root.join("checkpoint.json"),
        serde_json::to_vec(&serde_json::json!({"version":1,"game":g})).unwrap(),
    )
    .unwrap();
    let mut restored = save::read(&root).unwrap();
    assert_eq!((restored.objects.len(), restored.enemies.len()), counts);
    assert_eq!(restored.skills.len(), 15);
    restored.depth = -1600.;
    save::write(&root, &restored).unwrap();
    let again = save::read(&root).unwrap();
    assert_eq!((again.objects.len(), again.enemies.len()), counts);
    assert_eq!(again.depth, -1600.);
    for name in ["checkpoint.json", "previous.json"] {
        std::fs::remove_file(root.join(name)).unwrap()
    }
    std::fs::remove_dir(root).unwrap();
}
#[test]
fn checkpoint_and_fallback() {
    let root = std::path::PathBuf::from(format!("target/test-save-{}", std::process::id()));
    let mut g = Game::default();
    g.story.set("flag_ryan_dead");
    g.story.set("flag_ryan_truth_seen");
    g.body.hurt(2, 10., false, 2);
    save::write(&root, &g).unwrap();
    g.x = 300.;
    save::write(&root, &g).unwrap();
    assert_eq!(save::read(&root).unwrap().x, 300.);
    std::fs::write(root.join("checkpoint.json"), "broken").unwrap();
    let old = save::read(&root).unwrap();
    assert!(old.story.ghost() && old.story.has("flag_ryan_truth_seen"));
    assert_eq!(old.body.parts[2].hp, 90.);
    assert_eq!(old.x, 0.);
    for name in ["checkpoint.json", "previous.json"] {
        std::fs::remove_file(root.join(name)).unwrap()
    }
    std::fs::remove_dir(root).unwrap()
}

#[test]
fn surface_vault_and_sight() {
    use crate::obstacles::*;
    for x in [0., ALLEY] {
        assert!(!path(0, x, -310., x, -372.));
        assert!(path(1, x, -310., x, -372.));
        assert_eq!(clear(0, x, -310., x, -372.), x == 0.);
    }
    for (x, z, dir) in [(0., -326., -1.), (ALLEY, -326., -1.), (VEHICLE_X, 57., 1.)] {
        let mut g = Game::default();
        g.x = x;
        g.depth = z;
        g.enemies.clear();
        for _ in 0..12 {
            g.tick(
                0.016,
                Input {
                    forward: dir,
                    ..Default::default()
                },
            );
            assert!(at(0, x, g.depth).is_none())
        }
        let energy = g.body.energy;
        assert!(g.start_vault(0., dir));
        assert_eq!(g.body.energy, energy - 13.);
        g.climb(0.4);
        assert!(g.y > 70.);
        g.climb(0.6);
        assert!(g.grounded && g.vault.is_none() && g.dust > 0.);
        assert!(at(0, x, g.depth).is_none() && (g.depth - z) * dir > 30.);
    }
}
#[test]
fn wildlife_and_old_positions() {
    let mut g = Game::default();
    g.populate(5, 5);
    let n = g.enemies.len();
    g.wildlife(5);
    assert_eq!(g.enemies.len(), n);
    for k in [
        Species::Dog,
        Species::Deer,
        Species::Wolf,
        Species::Boar,
        Species::Rat,
    ] {
        for infected in [true, false] {
            let mut e = g
                .enemies
                .iter()
                .find(|e| e.kind == k && e.infected == infected)
                .unwrap()
                .clone();
            let loot = e.corpse().items;
            assert_eq!(loot.count(Mutagen), infected as u16);
            assert_eq!(loot.count(Bone), (!infected) as u16);
        }
    }
    assert!(g
        .enemies
        .iter()
        .all(|e| crate::obstacles::at(0, e.x, e.depth).is_none()));
    g.x = VEHICLE_X;
    g.depth = 108.;
    g.unstuck();
    assert!(g.near().is_some() && crate::obstacles::at(0, g.x, g.depth).is_none());
}
#[test]
fn injuries_persist() {
    let mut e = Enemy::new(800., Species::Walker);
    for zone in [2, 3, 1] {
        let mut f = e.dismember(Shotgun, 24., zone, 0, (1., 0.), 0).unwrap();
        assert!(e.dismember(Shotgun, 24., zone, 0, (1., 0.), 0).is_none());
        for _ in 0..70 {
            f.advance(0.02);
        }
        assert!(f.x > 800. && f.y == 0.);
    }
    let e: Enemy = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
    assert!(e.crawling() && e.missing == 7 && e.hp == 0.);
}
#[test]
fn daylight_and_night_hunt() {
    let mut l = crate::survival::Life::default();
    for (t, h, dark) in [
        (150., 12., false),
        (300., 18., false),
        (450., 0., true),
        (600., 6., false),
    ] {
        l.time = t;
        assert_eq!(l.hour(), h);
        assert_eq!(l.night(), dark);
    }
    let mut e = Enemy::new(980., Species::Wolf);
    e.infected = true;
    let speed = e.speed();
    e.night_boost = 1.;
    assert!(e.speed() > speed);
    e.sense(0.01, 641., 0., 0., true, None, 0.);
    assert!(e.hostile && e.state == State::Chase);
}
