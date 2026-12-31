use crate::{MonsterDefinition, bats, dragons, slimes};

/// 每一族按声明顺序列出所有怪物，包括尚未放入地图的种类。
pub fn monster_definitions() -> impl Iterator<Item = MonsterDefinition> {
    slimes::definitions()
        .chain(bats::definitions())
        .chain(dragons::definitions())
}

// 地图使用具体组件类型，数据库页读取同一组类型的关联定义。
macro_rules! monsters {
    ($($(#[$attr:meta])* $kind:ident => $definition:expr,)+) => {
        $(
            #[derive(bevy::prelude::Component, Default, Clone, Copy)]
            $(#[$attr])*
            pub struct $kind;

            impl mota_object::DatabaseObject for $kind {
                type Definition = $crate::MonsterDefinition;
                const DEFINITION: Self::Definition = $definition;
            }
        )+

        pub(super) fn definitions() -> impl Iterator<Item = $crate::MonsterDefinition> {
            [$(<$kind as mota_object::DatabaseObject>::DEFINITION,)+].into_iter()
        }
    };
}
pub(super) use monsters;
