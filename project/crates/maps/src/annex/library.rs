use crate::teleport::{Tower, destination};
use mota_map::{MapDefinition, map};
use mota_project_database::{items::*, monsters::*, terrains::*};

pub(super) static MAP: MapDefinition = MapDefinition {
    name: "藏书室",
    scene: || {
        let layout = map! {
            size: (14, 10),
            fill Floor;
            border Wall;
            Wall at (2..=5, 2);
            Wall at (8..=11, 2);
            Wall at (2..=5, 5);
            Wall at (8..=11, 5);
            Wall at (2..=5, 7);
            Wall at (8..=11, 7);
            BlueGem at (1,8);
            RedPotion at (12,8);
            YellowKey at (3,4);
            GreenSlime at [(2,3), (11,4)];
            Bat at (7,6);
        };
        Box::new((layout, destination(Tower::Annex, 2, 6, 1)))
    },
};
