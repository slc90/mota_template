use crate::roles::*;
use crate::teleport::{Tower, destination};
use mota_items::*;
use mota_map::MapDefinition;
use mota_map::map;
use mota_monsters::*;
use mota_object::EventLayer;
use mota_shops::GoldShop;
use mota_terrains::*;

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
            Stairs at (1,1) { TowerEntry StairLanding::FromBelow };
            Stairs at (19,11) { PassageExit };
            GoldShop at (3,2);
            YellowKey at (2,10);
            YellowDoor at (10,6) { DragonSealDoor EventLayer };
            Detector at (3,1);
            HolyCross at (8,2);
            MaskedSlime at (5,1);
            ToxicSlime at (7,3);
            WatcherSlime at (6,11);
            WardSlime at (8,8);
            TwinSlime at [(12,2), (14,2)];
            PhoenixSlime at (17,7);
            ShiftingSlime at (17,5);
            Bat at [(5,6), (15,6), (18,9)];
            GreenSlime at [(2,5), (8,6), (12,6), (18,3)];
            BlueGem at [(8,10), (18,2)];
            RedPotion at [(6,1), (13,10)];
            Antidote at [(7,4), (7,5)];
            WeaknessCure at (8,4);
            Descender at (2,2);
            DarkIce at (4,6);
            DarkLava at (16,6);
            BlueDoor at (3,9);
            GreenDoor at (7,9);
            RedDoor at (13,9);
            IronDoor at (17,9);
            Net at (12,9);
            CorridorSpikes at (6..=8, 10) { HallSpikes };
        };
        Box::new((layout, destination(Tower::Main, 2, 2, 1)))
    },
};
