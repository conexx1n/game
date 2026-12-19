use crate::sim::Game;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
#[derive(Serialize, Deserialize)]
struct Save {
    version: u8,
    game: Game,
}
pub fn write(root: &Path, g: &Game) -> Result<(), String> {
    if g.vault.is_some() {
        return Err("Сначала приземлитесь".into());
    }
    if g.body.dead() {
        return Err("Нельзя сохранить после гибели".into());
    }
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = root.join("checkpoint.tmp");
    let file = root.join("checkpoint.json");
    let bytes = serde_json::to_vec(&Save {
        version: 4,
        game: g.clone(),
    })
    .map_err(|e| e.to_string())?;
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    if file.exists() && load(&file).is_ok() {
        fs::copy(&file, root.join("previous.json")).map_err(|e| e.to_string())?;
    }
    fs::rename(tmp, file).map_err(|e| e.to_string())
}
fn load(file: &Path) -> Result<Game, String> {
    let data = fs::read(file).map_err(|e| e.to_string())?;
    let s: Save = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    let mut g = s.game;
    if s.version < 3 {
        g.mags.resize(10, 0);
        g.quick.resize(3, None);
    }
    if s.version == 2 {
        crate::districts::expand(&mut g.objects);
        g.enemies.extend(crate::districts::patrols())
    }
    if s.version == 1 {
        g.objects.extend(
            crate::world::layout()
                .into_iter()
                .filter(|o| o.depth < -145. || matches!(o.kind, crate::world::Kind::Portal(_))),
        );
        g.enemies.extend(
            crate::world::population()
                .into_iter()
                .filter(|e| e.home_z < -145.),
        );
    }
    if s.version < 4 {
        g.skills.resize(15, 0);
        g.populate(5, 5);
    }
    if !matches!(s.version, 1..=4)
        || g.skills.len() != 15
        || g.quick.len() != 3
        || g.mags.len() != 10
        || g.skills.iter().any(|&r| r > 3)
        || g.knife_hits >= 5
        || g.travel.id > 31
        || (g.travel.id != 0 && !g.travel.areas.contains_key(&0))
        || g.travel.areas.contains_key(&g.travel.id)
        || !crate::world::pavement(g.x, g.depth)
        || !(-575. ..=6080.).contains(&g.x)
        || g.body.stage > 4
        || !matches!(g.cap, 12 | 20 | 28)
        || g.bag.used() > g.cap
        || g.objects
            .iter()
            .any(|o| matches!(o.kind,crate::world::Kind::Npc(n) if n>=8))
        || matches!(g.job, Some((crate::sim::Action::Heal(_, 8..), _)))
        || g.mags
            .iter()
            .zip(crate::items::WEAPONS)
            .any(|(n, i)| *n > i.weapon().unwrap().mag)
    {
        return Err("Неверное сохранение".into());
    }
    if g.life.seeded {
        g.wildlife(5);
    }
    g.clear_spawns();
    g.unstuck();
    Ok(g)
}
pub fn read(root: &Path) -> Result<Game, String> {
    load(&root.join("checkpoint.json")).or_else(|_| load(&root.join("previous.json")))
}
