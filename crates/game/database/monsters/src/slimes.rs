use crate::definition::*;
use crate::special::*;
use bevy::prelude::*;
use mota_animation::SLIME_IDLE;
use mota_atlas::GREEN_SLIME_ATLAS;
use mota_attributes::{Attack, Defense, Health};
use mota_object::DatabaseObject;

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

/// 普通绿头怪。
#[derive(Component, Default, Clone, Copy)]
pub struct GreenSlime;

impl DatabaseObject for GreenSlime {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = slime("普通绿头怪", 50);
}

/// 强壮绿头怪。
#[derive(Component, Default, Clone, Copy)]
pub struct SturdyGreenSlime;

impl DatabaseObject for SturdyGreenSlime {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = slime("强壮绿头怪", 100);
}

macro_rules! variant {
    ($kind:ident, $name:literal, $hp:literal, $atk:literal, $def:literal, $($special:expr),+ $(,)?) => {
        #[doc = $name]
        #[derive(Component, Default, Clone, Copy)]
        pub struct $kind;
        impl DatabaseObject for $kind {
            type Definition = MonsterDefinition;
            const DEFINITION: MonsterDefinition = MonsterDefinition {
                first: MonsterPhase {
                info: Some(MonsterInfo { description: None, specials: &[$(&$special),+] }),
                attack: Attack($atk),
                defense: Defense($def),
                ..slime($name, $hp).first
                },
                ..slime($name, $hp)
            };
        }
    };
}

variant!(
    MaskedSlime,
    "幻影绿头怪",
    20,
    6,
    2,
    Disguise(&[Stat::Attack, Stat::Gold, Stat::Critical]),
    FirstStrike,
    Magic,
    Combo(2)
);
variant!(ToxicSlime, "毒沼绿头怪", 12, 4, 2, Poison, Weakness);
variant!(WatcherSlime, "哨兵绿头怪", 16, 5, 2, Hidden(2), Repulse(4));
variant!(
    WardSlime,
    "结界绿头怪",
    15,
    5,
    2,
    Zone(Area::Cross, 3),
    Invincible
);
variant!(
    TwinSlime,
    "双生绿头怪",
    30,
    6,
    2,
    Pincer {
        damage: 0,
        capped: true
    }
);
variant!(
    PhoenixSlime,
    "不死绿头怪",
    10,
    4,
    1,
    Respawn,
    TransformInto(&crate::Bat)
);
variant!(
    ShiftingSlime,
    "拟态绿头怪",
    14,
    3,
    2,
    TransformInto(&crate::Bat)
);
variant!(RockSlime, "岩甲绿头怪", 6, 5, 3, Solid, ArmorBreak, Purge);
variant!(MirrorSlime, "镜像绿头怪", 18, 3, 1, Mimic, Counter);
variant!(BloodSlime, "嗜血绿头怪", 30, 6, 2, Drain(50), Hatred);
variant!(HexSlime, "咒术绿头怪", 12, 4, 1, Slow, Curse);
variant!(
    BlastSlime,
    "爆裂绿头怪",
    15,
    8,
    2,
    Explode,
    Degenerate(1, 2)
);
variant!(FlameSlime, "烈焰绿头怪", 22, 5, 2, Zone(Area::Square(1), 5));
