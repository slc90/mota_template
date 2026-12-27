use crate::roles::*;
use mota_map::{MapDefinition, map};
use mota_project_database::{items::*, monsters::*, terrains::*};

pub(super) const MAP: MapDefinition = MapDefinition {
    name: "地下一层",
    scene: || {
        map! {
            size: (11, 17),
            fill floor();
            border wall();
            wall() at (1..=7, 4);
            wall() at (3..=9, 8);
            wall() at (1..=7, 12);
            bat() at [(4,2), (8,5), (5,6), (2,9), (8,12), (6,14)];
            yellow_key() at [(1,6), (8,10)];
            yellow_door() at (2,8);
            yellow_door() at (8,14) { VaultDoor };
            red_potion() at [(1,11), (9,6)];
            stairs() at (1,1) { PassageEntry };
            stairs() at (9,15) { VaultExit };
        }
    },
};
