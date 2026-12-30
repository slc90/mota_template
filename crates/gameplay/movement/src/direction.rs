use bevy::prelude::*;
use mota_characters::Facing;

/// 玩家发起的地图操作。
#[derive(Message)]
pub enum MoveInput {
    /// 原地顺时针转向。
    Turn,
    /// 按下方向键，起步或指定下一步。
    Start(Facing),
    /// 松开指定的方向键。
    Release(Facing),
}

/// 勇士实际执行的移动操作。连走时每次起步都会发出一次。
#[derive(Event, Clone, Copy)]
pub enum Movement {
    /// 尝试走向相邻格，包括在门前或怪物面前触发交互。
    Step(Facing),
    /// 原地转向后的朝向。
    Face(Facing),
}

/// 一段连续行走中仍按住的方向，以及尚未用于迈步的最后一次按键。
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct DirectionKeys {
    held: Vec<Facing>,
    pending: Option<Facing>,
}

impl DirectionKeys {
    /// 起步的按键已经生效，松开后不额外走一步。
    pub fn starting(direction: Facing) -> Self {
        Self {
            held: vec![direction],
            pending: None,
        }
    }

    /// 行走途中只保留最近一次按下的方向，当前步仍按原方向走完。
    pub fn press(&mut self, direction: Facing) {
        self.release(direction);
        self.held.push(direction);
        self.pending = Some(direction);
    }

    /// 松开后不再连走，尚未走出的点按仍有效。
    pub fn release(&mut self, direction: Facing) {
        self.held.retain(|&key| key != direction);
    }

    /// 落脚时优先消费点按，再沿仍按住的最后一个方向连走。
    pub fn take_next(&mut self) -> Option<Facing> {
        self.pending.take().or_else(|| self.held.last().copied())
    }
}
