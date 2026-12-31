use crate::roles::*;
use crate::teleport::{Tower, destination};
use mota_characters::*;
use mota_items::*;
use mota_map::MapDefinition;
use mota_map::{drops, map};
use mota_monsters::*;
use mota_object::EventLayer;
use mota_shops::GoldShop;
use mota_terrains::*;

pub(crate) static MAP: MapDefinition = MapDefinition {
    name: "一楼",
    scene: || {
        let layout = map! {
            size: (15, 15),
            fill Floor;
            border Wall;
            Wall at (4, 10..=13);
            Wall at (10, 10..=13);
            Wall at (5, 9..=12);
            Wall at (9, 9..=12);
            Wall at [(1,9), (3,9), (4,9), (6,9), (8,9), (10,9), (11,9), (13,9)];
            Wall at (4..=6, 8);
            Wall at (8..=10, 8);
            Wall at (1..=2, 6);
            Wall at (4..=6, 6);
            Wall at (8..=10, 6);
            Wall at (12..=13, 6);
            Wall at (4, 2..=5);
            Wall at (10, 2..=5);
            Wall at (7, 4);
            Wall at [(1,2), (2,2), (5,2), (9,2), (12,2), (13,2)];
            Warrior at (7, 1) { Facing::Down Hero };
            Maiden at (9, 1) { Facing::Down Joined };
            GoldShop at (7, 3);
            Teleporter at (8, 1);
            IronSword at (6, 1);
            IronShield at (5, 1);
            FrostSword at (3, 3);
            RedPotion at [(1,1), (13,13), (5,5)];
            BlueGem at [(13,1), (1,13), (9,5), (3,13)];
            YellowKey at [(1,4), (13,4), (11,13), (6,3), (8,3)];
            GreenSlime at (3,4) { drops(YellowKey) };
            GreenSlime at (3,7) { drops(RedPotion) };
            GreenSlime at [(11,7), (5,7), (9,7)];
            Bat at [(11,4), (2,11), (12,11), (7,6)];
            YellowDoor at [(2,9), (12,9)];
            YellowDoor at (7,9) { CentralGate EventLayer };
            SealDragon at (6, 10) { SealGuardian EventLayer PhaseBar(7, 14) drops(BlueGem) };
            Stairs at (7, 13) { TowerExit StairLanding::FromAbove };
            StoryTrigger at (7, 5) { SwordAltar };
        };
        Box::new((layout, destination(Tower::Main, 1, 7, 1)))
    },
};
