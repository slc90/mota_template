//! One immutable encounter snapshot for the map, handbook, assistant and move commit.
use crate::{
    data::{CELLS, Enemy, Hero, N, Tower, adjacent, xy},
    run::Run,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Default, Clone, Copy)]
struct Traits {
    boss: bool,
    first: bool,
    magic: bool,
    hard: bool,
    pierce: i32,
    chain: i32,
    drain: i32,
    reflect: i32,
    guard: i32,
    poison: i32,
    weak: i32,
    curse: bool,
    field: i32,
    flank: bool,
    assist: bool,
}

impl Traits {
    fn parse(text: &str) -> Option<Self> {
        let mut s = Self {
            chain: 1,
            ..Self::default()
        };
        let mut seen = 0u16;
        const NAMES: [&str; 16] = [
            "普通", "首领", "先攻", "魔法", "坚固", "破甲", "连击", "吸血", "反击", "防反", "毒",
            "衰弱", "诅咒", "领域", "夹击", "支援",
        ];
        for token in text.split('+') {
            let (name, param) = token
                .split_once(':')
                .map_or((token, None), |(n, v)| (n, Some(v)));
            let bit = 1 << NAMES.iter().position(|&v| v == name)?;
            if seen & bit != 0 {
                return None;
            }
            seen |= bit;
            let number = |default: i32, lo: i32, hi: i32| {
                let n = match param {
                    Some(p) => p.parse::<i32>().ok()?,
                    None => default,
                };
                (lo..=hi).contains(&n).then_some(n)
            };
            match name {
                "破甲" => s.pierce = number(30, 1, 100)?,
                "连击" => s.chain = number(2, 2, 99)?,
                "吸血" => s.drain = number(5, 1, 100)?,
                "反击" => s.reflect = number(10, 1, 100)?,
                "防反" => s.guard = number(20, 1, 100)?,
                "毒" => s.poison = number(1, 1, 9999)?,
                "衰弱" => s.weak = number(2, 1, 9999)?,
                "领域" => s.field = number(10, 1, 9999)?,
                _ if param.is_some() => return None,
                "普通" => (),
                "首领" => s.boss = true,
                "先攻" => s.first = true,
                "魔法" => s.magic = true,
                "坚固" => s.hard = true,
                "诅咒" => s.curse = true,
                "夹击" => s.flank = true,
                "支援" => s.assist = true,
                _ => return None,
            }
        }
        Some(s)
    }
}

pub fn valid(text: &str) -> bool {
    Traits::parse(text).is_some()
}

fn traits(e: &Enemy) -> Traits {
    Traits::parse(&e.6).expect("tower loader validates enemy traits")
}

pub(crate) fn explain(e: &Enemy) -> Vec<String> {
    let s = traits(e);
    e.6.split('+')
        .map(|v| match v.split(':').next().unwrap_or_default() {
            "普通" => "普通 · 默认勇者先手".into(),
            "首领" => "首领 · 胜利触发本层后记".into(),
            "先攻" => "先攻 · 开战多攻一次".into(),
            "魔法" => "魔法 · 敌攻无视防御".into(),
            "坚固" => "坚固 · 单次物伤上限 1".into(),
            "破甲" => format!("破甲 · 开场损失防御的 {}%", s.pierce),
            "连击" => format!("连击 · 每次敌攻连打 {} 下", s.chain),
            "吸血" => format!("吸血 · 吸取当前生命 {}%", s.drain),
            "反击" => format!("反击 · 每刀反伤攻击的 {}%", s.reflect),
            "防反" => format!("防反 · 每刀反伤防御的 {}%", s.guard),
            "毒" => format!("毒 · 战后每步损血 {}", s.poison),
            "衰弱" => format!("衰弱 · 战后攻防各减 {}", s.weak),
            "诅咒" => "诅咒 · 下战起无金币".into(),
            "领域" => format!("领域 · 四邻步损 {}", s.field),
            "夹击" => "夹击 · 同种对夹损半血".into(),
            "支援" => "支援 · 为四邻敌人助战".into(),
            _ => unreachable!(),
        })
        .collect()
}

pub fn hazard(t: &Tower, r: &Run, i: usize) -> i32 {
    if i >= CELLS {
        return 0;
    }
    let grid = r.grid();
    let mut harm = r.hero.poison.max(0);
    for j in adjacent(i) {
        if let Some(e) = t.book.enemies.get(&grid[j]) {
            harm = harm.saturating_add(traits(e).field);
        }
    }
    let (x, y) = xy(i);
    for (axis, delta) in [(x, 1), (y, N)] {
        if axis > 0
            && axis + 1 < N
            && grid[i - delta] == grid[i + delta]
            && t.book
                .enemies
                .get(&grid[i - delta])
                .is_some_and(|e| traits(e).flank)
        {
            harm = harm.saturating_add(r.hero.hp.max(0) / 2);
        }
    }
    harm
}

fn helpers<'a>(t: &'a Tower, r: &'a Run, i: usize) -> impl Iterator<Item = usize> + 'a {
    adjacent(i).filter(move |&j| {
        t.book
            .enemies
            .get(&r.grid()[j])
            .is_some_and(|e| traits(e).assist)
    })
}

/// Same species only share a row if their supporting lineups match too.
pub fn entries(t: &Tower, r: &Run) -> Vec<usize> {
    let mut groups = BTreeMap::new();
    for (i, &key) in r.grid().iter().enumerate() {
        if t.book.enemies.contains_key(&key) {
            let mut party: Vec<_> = helpers(t, r, i).map(|j| r.grid()[j]).collect();
            party.sort_unstable();
            groups.entry((key, party)).or_insert(i);
        }
    }
    groups.into_values().collect()
}

#[derive(Default, Serialize, Clone)]
pub struct Report {
    pub loss: Option<i32>,
    pub safe: bool,
    pub lethal: bool,
    pub critical: Option<i32>,
    pub saving: Option<i32>,
    pub benefit: Option<i32>,
    pub need: i32,
    pub rounds: i32,
    pub hit: i32,
    pub counter: i32,
    pub gold: i32,
    pub support: Vec<usize>,
    pub poison: i32,
    pub weak: i32,
    pub curse: i32,
    pub boss: bool,
}

// Keep even HP * rounds * chain and comparisons before/after upgrades exact.
fn bounded(v: i128) -> i32 {
    v.clamp(i32::MIN as i128, i32::MAX as i128) as i32
}

#[derive(Default)]
struct Outcome {
    loss: i128,
    need: i128,
    rounds: i128,
    hit: i128,
    counter: i128,
    next: Option<i128>,
}

fn simulate(party: &[(&Enemy, Traits)], h: &Hero, atk_up: i128, def_up: i128) -> Outcome {
    let weak = h.weak.max(0) as i128;
    let atk = h.atk as i128 + atk_up - weak;
    let def = (h.def as i128 + def_up - weak).max(0);
    let magic = h.matk.max(0) as i128;
    let mut out = Outcome::default();
    for (index, &(e, s)) in party.iter().enumerate() {
        let armor = e.4 as i128;
        let physical = (atk - armor).max(0);
        let hit = magic + if s.hard { physical.min(1) } else { physical };
        if hit == 0 {
            out.need = out.need.max(armor + 1 - atk);
            continue;
        }
        let drain = h.hp.max(0) as i128 * s.drain as i128 / 100;
        let hp = e.2 as i128 + drain;
        let rounds = 1 + (hp - 1) / hit;
        let replies = rounds - 1 + i128::from(s.first);
        let damage = if s.magic {
            e.3 as i128
        } else {
            (e.3 as i128 - def).max(0)
        };
        let counter = damage * s.chain as i128;
        let reflect = atk.max(0) * s.reflect as i128 / 100 + def * s.guard as i128 / 100;
        out.loss += drain + def * s.pierce as i128 / 100 + replies * counter + rounds * reflect;
        out.rounds += rounds;
        if index == 0 {
            out.hit = hit;
            out.counter = counter;
        }
        // Invert ceil(HP / hit) directly; no per-point or per-round search.
        if rounds > 1 {
            let required = 1 + (hp - 1) / (rounds - 1) - magic;
            let delta = armor + required - atk;
            if (!s.hard || required <= 1) && h.atk as i128 + delta <= i32::MAX as i128 {
                out.next = Some(out.next.map_or(delta, |n| n.min(delta)));
            }
        }
    }
    out.loss = (out.loss - h.mdef.max(0) as i128).max(0);
    out
}

pub fn analyze(t: &Tower, r: &Run, i: usize) -> Report {
    let grid = r.grid();
    if !grid.get(i).is_some_and(|c| t.book.enemies.contains_key(c)) {
        return Report::default();
    }
    let h = &r.hero;
    let mut report = Report {
        support: helpers(t, r, i).collect(),
        poison: h.poison,
        weak: h.weak,
        curse: h.curse,
        ..Report::default()
    };
    let party: Vec<_> = std::iter::once(i)
        .chain(report.support.iter().copied())
        .map(|j| {
            let e = &t.book.enemies[&grid[j]];
            (e, traits(e))
        })
        .collect();
    let base = simulate(&party, h, 0, 0);
    if base.need > 0 {
        report.need = bounded(base.need);
        return report;
    }
    report.rounds = bounded(base.rounds);
    report.hit = bounded(base.hit);
    report.counter = bounded(base.counter);
    report.loss = Some(bounded(base.loss));
    report.safe = base.loss < h.hp as i128;
    report.lethal = !report.safe;
    if let Some(delta) = base.next.filter(|&n| n <= i32::MAX as i128) {
        report.critical = Some(bounded(delta));
        report.saving = Some(bounded(base.loss - simulate(&party, h, delta, 0).loss));
    }
    if h.def < i32::MAX {
        report.benefit = Some(bounded(base.loss - simulate(&party, h, 0, 1).loss));
    }
    for &(e, s) in &party {
        report.boss |= s.boss;
        report.poison = report.poison.max(s.poison);
        report.weak = report.weak.max(s.weak);
        report.curse = report.curse.max(i32::from(s.curse));
        if h.curse <= 0 {
            report.gold = report
                .gold
                .saturating_add(e.5)
                .min(i32::MAX.saturating_sub(h.gold));
        }
    }
    report
}

pub fn resolve(t: &Tower, r: &mut Run, i: usize) -> Result<&'static str, String> {
    let e = r
        .grid()
        .get(i)
        .and_then(|key| t.book.enemies.get(key))
        .ok_or("这里没有敌人")?;
    let b = analyze(t, r, i);
    let loss = b
        .loss
        .ok_or_else(|| format!("无法破防 · 还需攻击 +{}，或提升魔攻", b.need))?;
    if !b.safe {
        return Err(format!("此战致命 · 损血 {loss}，先强化或补给"));
    }
    let h = &mut r.hero;
    h.hp -= loss;
    h.gold = h.gold.saturating_add(b.gold);
    let changed = (h.poison, h.weak, h.curse) != (b.poison, b.weak, b.curse);
    (h.poison, h.weak, h.curse) = (b.poison, b.weak, b.curse);
    r.fights = r.fights.saturating_add(1 + b.support.len() as u32);
    for j in std::iter::once(i).chain(b.support.iter().copied()) {
        r.grids[r.floor][j] = '.';
    }
    let extra = if b.support.is_empty() {
        String::new()
    } else {
        format!("及{}援军", b.support.len())
    };
    r.log(format!(
        "击退{}{extra} · 生命 −{loss}   金币 +{}",
        e.0, b.gold
    ));
    if changed {
        let mut status = Vec::new();
        if b.poison > 0 {
            status.push(format!("毒 −{}/步", b.poison));
        }
        if b.weak > 0 {
            status.push(format!("攻防 −{}", b.weak));
        }
        if b.curse > 0 {
            status.push("诅咒停金".into());
        }
        r.log(format!("{} · 可净化", status.join("  ")));
    }
    let after = &t.floors[r.floor].after;
    if b.boss && !after.is_empty() {
        r.log(after.clone());
    }
    Ok("hit")
}
