use crate::teleport::{Tower, destination};
use mota_items::*;
use mota_map::MapDefinition;
use mota_map::map;
use mota_monsters::*;
use mota_terrains::*;

pub(super) static MAP: MapDefinition = MapDefinition {
    name: "庭院",
    scene: || {
        let layout = map! {
            size: (25, 21),
            fill Floor;
            border Wall;
            // 四角用药水、宝石、钥匙和红龙区分方位。
            Wall at (4..=8, 4);
            Wall at (4, 5..=7);
            Wall at (16..=20, 4);
            Wall at (20, 5..=7);
            Wall at (4..=8, 16);
            Wall at (4, 13..=15);
            Wall at (16..=20, 16);
            Wall at (20, 13..=15);
            Wall at (9..=10, 7..=8);
            Wall at (14..=15, 7..=8);
            Wall at (9..=10, 12..=13);
            Wall at (14..=15, 12..=13);
            RedPotion at [(2,2), (11,12)];
            BlueGem at [(22,2), (13,8)];
            YellowKey at [(2,18), (12,6)];
            Dragon at (20,17);
            GreenSlime at [(6,7), (18,13), (12,14)];
            Bat at [(6,13), (18,7)];
        };
        Box::new((
            layout,
            bevy::prelude::template(|_| Ok(crate::roles::NoFloorTools)),
            destination(Tower::Annex, 1, 12, 10),
        ))
    },
};
