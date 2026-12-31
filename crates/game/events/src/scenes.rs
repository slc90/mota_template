use bevy::prelude::*;
use mota_cutscene::{Clip, Content, Layer, Scenery};

const fn line(start: f32, text: &'static str) -> Layer {
    Layer {
        content: Content::Caption(text, 44.),
        from: Vec2::new(0., 405.),
        to: Vec2::new(0., 405.),
        size: Vec2::new(1600., 150.),
        start,
        duration: 4.4,
        fade: Vec2::splat(0.7),
    }
}

pub(super) static ALTAR: Clip = Clip {
    name: "宝剑在祭坛上显现",
    duration: 0.6,
    scenery: Scenery::Altar { rising: false },
    layers: &[],
    sounds: &[],
};
pub(super) static RISE: Clip = Clip {
    name: "宝剑升起，剑鸣后化作金光",
    duration: 2.9,
    scenery: Scenery::Altar { rising: true },
    layers: &[],
    sounds: &[(1.64, mota_sounds::BLADE)],
};

pub(super) static BELL: Clip = Clip {
    name: "塔门外的黎明 · 晨钟与飞鸟",
    duration: 10.5,
    scenery: Scenery::Belfry,
    layers: &[],
    sounds: &[(5.9, mota_sounds::BELL)],
};
pub(super) static ROAD: Clip = Clip {
    name: "塔门外的黎明 · 佩剑远行",
    duration: 9.,
    scenery: Scenery::Road,
    layers: &[],
    sounds: &[(6.4, mota_sounds::BLADE)],
};

pub(super) static DOOR: Clip = Clip {
    name: "二楼封印门",
    duration: 1.15,
    scenery: Scenery::Map,
    layers: &[],
    sounds: &[],
};
pub(super) static FLASH: Clip = Clip {
    name: "封印解除",
    duration: 0.65,
    scenery: Scenery::Map,
    layers: &[],
    sounds: &[],
};

/// 每幕淡入、淡出各 0.7 秒，中间完整显示三秒。
pub static OPENING: Clip = Clip {
    name: "沉默的晨钟",
    scenery: Scenery::Night,
    duration: 14.6,
    layers: &[
        line(0.7, "从前，塔顶的钟每天清晨都会响。"),
        line(5.1, "自从守卫丢了佩剑，镇上的人就再没听见过晨钟。"),
        line(9.5, "今夜，守卫怀里的空剑鞘，忽然轻轻响了一声。"),
    ],
    sounds: &[(10.2, mota_sounds::BLADE)],
};
