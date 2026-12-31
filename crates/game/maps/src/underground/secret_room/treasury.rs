use crate::roles::*;
use crate::teleport::{Tower, destination};
use mota_items::*;
use mota_map::MapDefinition;
use mota_map::map;
use mota_monsters::*;
use mota_terrains::*;

pub(crate) static MAP: MapDefinition = MapDefinition {
    name: "宝库",
    scene: || {
        let layout = map! {
            size: (9, 9),
            fill Floor;
            border Wall;
            Wall at (1..=3, 3);
            Wall at (5..=7, 3);
            Stairs at (4,1) { VaultEntry StairLanding::FromBelow };
            YellowDoor at (4,3) { VaultDoor };
            GreenSlime at [(2,2), (6,2)];
            BlueGem at (2..=6, 7);
            RedPotion at [(1,5), (7,5)];
            YellowKey at [(4,5), (2,1)];
        };
        Box::new((layout, destination(Tower::Underground, 2, 4, 2)))
    },
};
