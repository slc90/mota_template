use crate::roles::*;
use crate::teleport::{Tower, destination};
use mota_items::*;
use mota_map::MapDefinition;
use mota_map::map;
use mota_monsters::*;
use mota_terrains::*;

pub(crate) static MAP: MapDefinition = MapDefinition {
    name: "地下一层",
    scene: || {
        let layout = map! {
            size: (11, 17),
            fill Floor;
            border Wall;
            Wall at (1..=7, 4);
            Wall at (3..=9, 8);
            Wall at (1..=7, 12);
            RockSlime at (3,2);
            MirrorSlime at (6,2);
            BloodSlime at (5,5);
            HexSlime at (3,7);
            BlastSlime at (7,11);
            FlameSlime at (4,14);
            Bat at [(4,2), (8,5), (5,6), (2,9), (8,12), (6,14)];
            YellowKey at [(1,6), (8,10)];
            YellowDoor at (2,8);
            YellowDoor at (8,14) { VaultDoor };
            RedPotion at [(1,11), (9,6)];
            Stairs at (1,1) { PassageEntry };
            Stairs at (9,15) { VaultExit StairLanding::FromAbove };
            SlownessCure at (4,7);
            CurseCure at (5,7);
        };
        Box::new((layout, destination(Tower::Underground, 1, 2, 1)))
    },
};
