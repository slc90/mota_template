//! Deterministic encounter snapshots. Cost is linear in phases and skills, not in HP.
use crate::gear::Hero;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skill {
    First,
    Magic,
    Hard,
    Chain(u8),
    Pierce(u8),
    Reflect(u8),
    Drain(u8),
    Pulse { every: u16, damage: u16 },
}

impl Skill {
    fn describe(&self) -> String {
        match self {
            Self::First => "先攻".into(),
            Self::Magic => "无视防御".into(),
            Self::Hard => "物伤上限1".into(),
            Self::Chain(n) => format!("{n}连击"),
            Self::Pierce(p) => format!("开场扣防御的{p}%生命"),
            Self::Reflect(p) => format!("每刀反伤攻击的{p}%"),
            Self::Drain(p) => format!("吸血{p}%"),
            Self::Pulse { every, damage } => format!("每{every}次敌攻追加{damage}伤害"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Phase {
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    #[serde(default)]
    pub skills: Vec<Skill>,
}

fn one() -> i32 { 1 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enemy {
    pub name: String,
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub gold: i32,
    #[serde(default = "one")]
    pub xp: i32,
    #[serde(default)]
    pub skills: Vec<Skill>,
    #[serde(default)]
    pub phases: Vec<Phase>,
}

impl Enemy {
    fn stages(&self) -> impl Iterator<Item = (i32, i32, i32, &[Skill])> + '_ {
        std::iter::once((self.hp, self.atk, self.def, self.skills.as_slice()))
            .chain(self.phases.iter().map(|p| (p.hp, p.atk, p.def, p.skills.as_slice())))
    }

    pub fn traits(&self) -> String {
        self.stages().enumerate().map(|(i, (hp, atk, def, skills))| {
            let text = if skills.is_empty() {
                "普通".into()
            } else {
                skills.iter().map(Skill::describe).collect::<Vec<_>>().join("、")
            };
            if self.phases.is_empty() {
                text
            } else {
                format!("阶段{} 生命{hp} 攻{atk} 防{def} {text}", i + 1)
            }
        }).collect::<Vec<_>>().join("；")
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    pub loss: Option<i32>,
    pub safe: bool,
    pub critical: Option<i32>,
    pub saving: i32,
    pub benefit: i32,
    pub rounds: i32,
    pub need: i32,
    pub summary: String,
}

#[derive(Default)]
struct Outcome {
    loss: i128,
    rounds: i128,
    need: i128,
    next: Option<i128>,
}

fn bounded(n: i128) -> i32 {
    n.clamp(i32::MIN as i128, i32::MAX as i128) as i32
}

fn simulate(hero: &Hero, enemy: &Enemy, attack: i128, defense: i128) -> Outcome {
    let (magic, shield) = hero.magic();
    let magic = i128::from(magic);
    let mut out = Outcome::default();
    for (hp, atk, def, skills) in enemy.stages() {
        let armor = i128::from(def.max(0));
        let physical = (attack - armor).max(0);
        let hard = skills.iter().any(|s| matches!(s, Skill::Hard));
        let hit = magic + if hard { physical.min(1) } else { physical };
        if hit == 0 {
            out.need = out.need.max(armor + 1 - attack);
            continue;
        }
        let mut first = false;
        let mut ignore_def = false;
        let mut chain = 1;
        let mut drain = 0;
        let mut reflect = 0;
        let mut pierce = 0;
        for skill in skills {
            match *skill {
                Skill::First => first = true,
                Skill::Magic => ignore_def = true,
                Skill::Hard | Skill::Pulse { .. } => (),
                Skill::Chain(n) => chain = i128::from(n.max(1)),
                Skill::Drain(p) => drain = i128::from(hero.hp.max(0)) * i128::from(p) / 100,
                Skill::Reflect(p) => reflect = attack * i128::from(p) / 100,
                Skill::Pierce(p) => pierce = defense * i128::from(p) / 100,
            }
        }
        let health = i128::from(hp.max(1)) + drain;
        let rounds = 1 + (health - 1) / hit;
        let replies = rounds - 1 + i128::from(first);
        let blocked = if ignore_def { 0 } else { defense };
        let damage = (i128::from(atk) - blocked).max(0);
        out.loss += drain + pierce + rounds * reflect + replies * damage * chain;
        for skill in skills {
            if let Skill::Pulse { every, damage } = *skill {
                out.loss += replies / i128::from(every.max(1)) * i128::from(damage);
            }
        }
        out.rounds += rounds;
        // Invert ceil(health / hit) for the next strictly shorter stage.
        if rounds > 1 {
            let required = 1 + (health - 1) / (rounds - 1) - magic;
            let target = armor + required;
            if (!hard || required <= 1) && target <= i128::from(i32::MAX) {
                let delta = target - attack;
                out.next = Some(out.next.map_or(delta, |n| n.min(delta)));
            }
        }
    }
    out.loss = (out.loss - i128::from(shield)).max(0);
    out
}

pub fn forecast(hero: &Hero, enemy: &Enemy) -> Report {
    let (atk, def) = hero.power();
    let (a, d) = (i128::from(atk), i128::from(def));
    let base = simulate(hero, enemy, a, d);
    if base.need > 0 {
        return Report {
            need: bounded(base.need),
            summary: format!("无法破防 · 需攻击 +{} 或提升魔攻", base.need),
            ..Report::default()
        };
    }
    let safe = base.loss < i128::from(hero.hp);
    let saving = base.next.map_or(0, |delta| {
        bounded(base.loss - simulate(hero, enemy, a + delta, d).loss)
    });
    let benefit = if def == i32::MAX { 0 } else {
        bounded(base.loss - simulate(hero, enemy, a, d + 1).loss)
    };
    let loss = bounded(base.loss);
    let rounds = bounded(base.rounds);
    let tag = if safe { "损血" } else { "致命" };
    Report {
        loss: Some(loss), safe, critical: base.next.map(bounded), saving, benefit, rounds,
        need: 0, summary: format!("{tag} {loss} · {rounds} 回合"),
    }
}

pub fn fight(hero: &mut Hero, enemy: &Enemy) -> Result<String, String> {
    let report = forecast(hero, enemy);
    let Some(loss) = report.loss.filter(|_| report.safe) else {
        return Err(report.summary);
    };
    hero.hp -= loss;
    let gold = enemy.gold.max(0);
    let xp = enemy.xp.max(0);
    let levels = hero.reward(gold, xp);
    let mut text = format!("击败{} · 损血 {loss} · 金币 +{gold} · 经验 +{xp}", enemy.name);
    if levels > 0 {
        text.push_str(&format!(" · 升至 Lv.{}", hero.level));
    }
    Ok(text)
}
