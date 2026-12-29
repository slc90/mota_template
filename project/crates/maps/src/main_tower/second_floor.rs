use crate::roles::*;
use crate::teleport::{Tower, destination};
use mota_map::{EventLayer, MapDefinition, map};
use mota_project_database::{items::*, monsters::*, shops::GoldShop, terrains::*};

pub(crate) static MAP: MapDefinition = MapDefinition {
    name: "二楼",
    scene: || {
        let layout = map! {
            size: (21, 13),
            fill Floor;
            border Wall;
            Wall at (4..=6, 3..=5);
            Wall at (14..=16, 3..=5);
            Wall at (4..=6, 7..=9);
            Wall at (14..=16, 7..=9);
            Wall at (10, 1..=5);
            Wall at (10, 7..=11);
            Stairs at (1,1) { TowerEntry };
            Stairs at (19,11) { PassageExit };
            GoldShop at (3,2);
            YellowKey at (2,10);
            YellowDoor at (10,6) { DragonSealDoor EventLayer };
            Bat at [(5,6), (15,6), (18,9)];
            GreenSlime at [(2,5), (8,6), (12,6), (18,3)];
            BlueGem at [(8,10), (18,2)];
            RedPotion at [(6,1), (13,10)];
        };
        Box::new((layout, destination(Tower::Main, 2, 2, 1)))
    },
};
