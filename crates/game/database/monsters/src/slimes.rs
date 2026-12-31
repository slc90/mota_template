use crate::definition::*;
use crate::special::*;
use mota_animation::SLIME_IDLE;
use mota_atlas::GREEN_SLIME_ATLAS;
use mota_attributes::{Attack, Defense, Health};

const fn slime(name: &'static str, health: u32) -> MonsterDefinition {
    MonsterDefinition {
        name,
        following: &[],
        first: MonsterPhase {
            info: None,
            idle: Some(SLIME_IDLE),
            appearance: GREEN_SLIME_ATLAS.frame(0),
            health: Health(health),
            attack: Attack(20),
            defense: Defense(5),
        },
        reward: Reward {
            gold: 1,
            experience: 1,
        },
        footprint: Footprint::SINGLE,
    }
}

macro_rules! variant {
    ($name:literal, $hp:literal, $atk:literal, $def:literal, $($special:expr),+ $(,)?) => {
        MonsterDefinition {
            first: MonsterPhase {
                info: Some(MonsterInfo { description: None, specials: &[$(&$special),+] }),
                attack: Attack($atk),
                defense: Defense($def),
                ..slime($name, $hp).first
            },
            ..slime($name, $hp)
        }
    };
}

crate::roster::monsters! {
    /// 普通绿头怪。
    GreenSlime => slime("普通绿头怪", 50),
    /// 强壮绿头怪。
    SturdyGreenSlime => slime("强壮绿头怪", 100),
    /// 幻影绿头怪。
    MaskedSlime => variant!("幻影绿头怪", 20, 6, 2, Disguise(&[Stat::Attack, Stat::Gold, Stat::Critical]), FirstStrike, Magic, Combo(2)),
    /// 毒沼绿头怪。
    ToxicSlime => variant!("毒沼绿头怪", 12, 4, 2, Poison, Weakness),
    /// 哨兵绿头怪。
    WatcherSlime => variant!("哨兵绿头怪", 16, 5, 2, Hidden(2), Repulse(4)),
    /// 结界绿头怪。
    WardSlime => variant!("结界绿头怪", 15, 5, 2, Zone(Area::Cross, 3), Invincible),
    /// 双生绿头怪。
    TwinSlime => variant!("双生绿头怪", 30, 6, 2, Pincer { damage: 0, capped: true }),
    /// 不死绿头怪。
    PhoenixSlime => variant!("不死绿头怪", 10, 4, 1, Respawn, TransformInto(&crate::Bat)),
    /// 拟态绿头怪。
    ShiftingSlime => variant!("拟态绿头怪", 14, 3, 2, TransformInto(&crate::Bat)),
    /// 岩甲绿头怪。
    RockSlime => variant!("岩甲绿头怪", 6, 5, 3, Solid, ArmorBreak, Purge),
    /// 镜像绿头怪。
    MirrorSlime => variant!("镜像绿头怪", 18, 3, 1, Mimic, Counter),
    /// 嗜血绿头怪。
    BloodSlime => variant!("嗜血绿头怪", 30, 6, 2, Drain(50), Hatred),
    /// 咒术绿头怪。
    HexSlime => variant!("咒术绿头怪", 12, 4, 1, Slow, Curse),
    /// 爆裂绿头怪。
    BlastSlime => variant!("爆裂绿头怪", 15, 8, 2, Explode, Degenerate(1, 2)),
    /// 烈焰绿头怪。
    FlameSlime => variant!("烈焰绿头怪", 22, 5, 2, Zone(Area::Square(1), 5)),
}
