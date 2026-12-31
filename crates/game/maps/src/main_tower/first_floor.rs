use crate::roles::*;
use crate::teleport::{Tower, destination};
use mota_characters::*;
use mota_items::*;
use mota_map::MapDefinition;
use mota_map::{drops, map};
use mota_monsters::*;
use mota_object::EventLayer;
use mota_shops::{GoldShop, RedMerchant};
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
            Wall at [(1,2), (2,2), (9,2), (12,2), (13,2)];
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
            StoryTrigger at (3, 5) { SwordAltar };
            Guard at (9, 2) { GateWarden EventLayer };
            Pickaxe at [(6,2), (8,2)];
            IcePick at (5,3);
            FrostBadge at (9,3);
            IceWall at (5,4);
            Lava at (9,4);
            DarkWall at (6,4);
            PortalWall at (8,4);
            DoorWand at [(6,5), (8,5)];
            Bomb at (2,3);
            HolyHammer at (12,3);
            DivineSword at (11,3);
            Earthquake at (1,5);
            MasterKey at (13,5);
            SymmetryFlyer at (2,7);
            Ascender at (12,7);
            Descender at (11,5);
            LuckyCoin at (4,1);
            DragonDagger at (10,1);
            RedMerchant at (5,2);
            Plate at (2,5) { WestPlate EventLayer };
            Gate at (3,6) { WestGate };
            Switch at (12,4) { SpikeSwitch EventLayer };
            CorridorSpikes at (11..=13,8) { HallSpikes };
        };
        Box::new((layout, destination(Tower::Main, 1, 7, 1)))
    },
};
