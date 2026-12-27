use crate::roles::*;
use bevy::prelude::*;
use mota_map::{EventLayer, MapDefinition, map};
use mota_project_database::{characters::*, items::*, monsters::*, terrains::*};

pub(super) const MAP: MapDefinition = MapDefinition {
    name: "一楼",
    scene: || {
        map! {
            size: (15, 15),
            fill floor();
            border wall();
            wall() at (4, 10..=13);
            wall() at (10, 10..=13);
            wall() at (5, 9..=12);
            wall() at (9, 9..=12);
            wall() at [(1,9), (3,9), (4,9), (6,9), (8,9), (10,9), (11,9), (13,9)];
            wall() at (4..=6, 8);
            wall() at (8..=10, 8);
            wall() at (1..=2, 6);
            wall() at (4..=6, 6);
            wall() at (8..=10, 6);
            wall() at (12..=13, 6);
            wall() at (4, 2..=5);
            wall() at (10, 2..=5);
            wall() at (7, 3..=4);
            wall() at [(1,2), (2,2), (5,2), (9,2), (12,2), (13,2)];
            hero() at (7, 1);
            red_potion() at [(1,1), (13,13), (5,5)];
            blue_gem() at [(13,1), (1,13), (9,5), (3,13)];
            yellow_key() at [(1,4), (13,4), (11,13), (6,3), (8,3)];
            green_slime() at [(3,4), (3,7), (11,7), (5,7), (9,7)];
            bat() at [(11,4), (2,11), (12,11), (7,6)];
            yellow_door() at [(2,9), (12,9)];
            yellow_door() at (7,9) { CentralGate EventLayer };
            dragon() at (6, 10) { SealGuardian EventLayer };
            stairs() at (7, 13) { TowerExit };
            story_trigger() at (7, 5);
        }
    },
};

fn story_trigger() -> impl Scene {
    bsn! { Name("剧情触发点") SwordAltar EventLayer }
}
