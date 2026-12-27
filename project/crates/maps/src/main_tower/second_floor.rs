use crate::roles::*;
use mota_map::{EventLayer, MapDefinition, map};
use mota_project_database::{items::*, monsters::*, terrains::*};

pub(super) const MAP: MapDefinition = MapDefinition {
    name: "二楼",
    scene: || {
        map! {
            size: (21, 13),
            fill floor();
            border wall();
            wall() at (4..=6, 3..=5);
            wall() at (14..=16, 3..=5);
            wall() at (4..=6, 7..=9);
            wall() at (14..=16, 7..=9);
            wall() at (10, 1..=5);
            wall() at (10, 7..=11);
            stairs() at (1,1) { TowerEntry };
            stairs() at (19,11) { PassageExit };
            yellow_key() at (2,10);
            yellow_door() at (10,6) { DragonSealDoor EventLayer };
            bat() at [(5,6), (15,6), (18,9)];
            green_slime() at [(2,5), (8,6), (12,6), (18,3)];
            blue_gem() at [(8,10), (18,2)];
            red_potion() at [(6,1), (13,10)];
        }
    },
};
