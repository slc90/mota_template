use crate::roles::*;
use mota_map::{MapDefinition, map};
use mota_project_database::{items::*, monsters::*, terrains::*};

pub(super) const MAP: MapDefinition = MapDefinition {
    name: "宝库",
    scene: || {
        map! {
            size: (9, 9),
            fill floor();
            border wall();
            wall() at (1..=3, 3);
            wall() at (5..=7, 3);
            stairs() at (4,1) { VaultEntry };
            yellow_door() at (4,3) { VaultDoor };
            green_slime() at [(2,2), (6,2)];
            blue_gem() at (2..=6, 7);
            red_potion() at [(1,5), (7,5)];
            yellow_key() at [(4,5), (2,1)];
        }
    },
};
