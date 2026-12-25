use bevy::prelude::*;
use mota_map::{GridPosition, MapSize};
use mota_project_database::{characters::*, items::*, monsters::*, terrains::*};

// 从上到下对应 y = 14 到 y = 0。地砖铺满全图，# 表示叠放石墙。
const WALLS: [&str; 15] = [
    "###############",
    "#...#.....#...#",
    "#...##...##...#",
    "#...##...##...#",
    "#...##...##...#",
    "##.####.####.##",
    "#...###.###...#",
    "#.............#",
    "###.###.###.###",
    "#...#.....#...#",
    "#...#..#..#...#",
    "#...#..#..#...#",
    "###.##...##.###",
    "#.............#",
    "###############",
];

/// 一楼。勇士从南侧进入，红龙占据北侧楼梯前的九格。
pub fn first_floor() -> impl Scene {
    let width = WALLS[0].len() as u32;
    let height = WALLS.len() as u32;
    let mut floors = Vec::new();
    let mut walls = Vec::new();
    for (y, row) in WALLS.iter().rev().enumerate() {
        for (x, tile) in row.bytes().enumerate() {
            let (x, y) = (x as u32, y as u32);
            floors.push(bsn! { @floor() GridPosition { x: x, y: y } });
            if tile == b'#' {
                walls.push(bsn! { @wall() GridPosition { x: x, y: y } });
            }
        }
    }

    bsn! {
        #FirstFloor MapSize { width: width, height: height }
        Children [
            {floors}
            --
            {walls}
            --
            @hero() GridPosition { x: 7, y: 1 }
            --
            @red_potion() GridPosition { x: 1, y: 1 }
            --
            @blue_gem() GridPosition { x: 13, y: 1 }
            --
            @yellow_key() GridPosition { x: 1, y: 4 }
            --
            @yellow_key() GridPosition { x: 13, y: 4 }
            --
            @green_slime() GridPosition { x: 3, y: 4 }
            --
            @bat() GridPosition { x: 11, y: 4 }
            --
            @green_slime() GridPosition { x: 3, y: 7 }
            --
            @green_slime() GridPosition { x: 11, y: 7 }
            --
            @yellow_door() GridPosition { x: 2, y: 9 }
            --
            @yellow_door() GridPosition { x: 12, y: 9 }
            --
            @yellow_door() GridPosition { x: 7, y: 9 }
            --
            @bat() GridPosition { x: 2, y: 11 }
            --
            @bat() GridPosition { x: 12, y: 11 }
            --
            @blue_gem() GridPosition { x: 1, y: 13 }
            --
            @red_potion() GridPosition { x: 13, y: 13 }
            --
            @yellow_key() GridPosition { x: 11, y: 13 }
            --
            @bat() GridPosition { x: 7, y: 6 }
            --
            @red_potion() GridPosition { x: 5, y: 5 }
            --
            @blue_gem() GridPosition { x: 9, y: 5 }
            --
            @green_slime() GridPosition { x: 5, y: 7 }
            --
            @green_slime() GridPosition { x: 9, y: 7 }
            --
            @yellow_key() GridPosition { x: 6, y: 3 }
            --
            @yellow_key() GridPosition { x: 8, y: 3 }
            --
            @blue_gem() GridPosition { x: 3, y: 13 }
            --
            @dragon() GridPosition { x: 6, y: 10 }
            --
            @stairs() GridPosition { x: 7, y: 13 }
        ]
    }
}
