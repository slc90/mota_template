use crate::Snapshot;
use bevy::prelude::*;
use mota_characters::{Facing, Hero};
use mota_control::HeroControl;
use mota_dialogue::{Answer, DialogueQueue};
use mota_map_index::MapId;
use mota_movement::Movement;
use mota_shop_rules::ShopVisit;
use mota_travel::{PendingTravel, Teleport};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::{fs, io::Write, path::Path, time::SystemTime};

const PROJECT: &str = "魔塔样板";

/// 一次实际行动。事件结果由回放时的游戏规则产生。
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Step {
    /// 行走或接触相邻格的对象。进入商店时一并保存购买选择。
    Move {
        /// 勇士尝试前往的方向。
        direction: Facing,
        /// 确认购买的商品序号，离开商店或未进入商店时为空。
        purchase: Option<usize>,
    },
    /// 切换操控角色。
    SwitchHero(mota_map_index::InstanceHandle),
    /// 原地转向。
    Face(Facing),
    /// 使用楼层传送器前往指定楼层。
    Teleport(MapId),
    /// 以当前勇士的位置和朝向使用道具。
    UseTool(mota_items::Tool),
    /// 从背包使用一份解药。
    UseRemedy(mota_items::Remedy),
    /// 切换一个已掌握的主动技能。
    ToggleSkill(mota_characters::ActiveSkill),
    /// 穿戴或卸下一件装备。
    ChangeGear(mota_inventory::GearChange),
    /// 在指定商人处完成一笔交易。
    Trade {
        /// 商人的地图实例。
        merchant: mota_map_index::InstanceHandle,
        /// 玩家买入或卖出。
        side: mota_shop_rules::Side,
        /// 成交前该方向列表中的物品序号。
        row: usize,
    },
}

/// 从一份独立游戏进度开始的录像。
#[derive(Serialize, Deserialize)]
pub struct Replay {
    project: String,
    recorded_at: SystemTime,
    /// 第 0 步的完整进度。
    pub start: Snapshot,
    /// 从起点开始实际执行的操作。
    pub steps: Vec<Step>,
    /// 以操作步数为键，同一步内的回答按确认顺序保存。
    pub answers: BTreeMap<usize, Vec<Answer>>,
}

impl Replay {
    /// 读取本塔的录像。
    pub fn read(path: &Path) -> Result<Self> {
        let replay: Self = postcard::from_bytes(&fs::read(path)?)?;
        if replay.project != PROJECT {
            return Err(format!("录像属于另一座魔塔「{}」", replay.project).into());
        }
        Ok(replay)
    }
}

/// 本局正在录制的路线。撤回位置只在录制期间有效。
#[derive(Resource)]
pub struct Recording {
    replay: Replay,
    undo: Vec<usize>,
}

impl Recording {
    /// 在勇士可自由行动时开始新的一段。
    pub fn start(world: &mut World) -> Result {
        if world.contains_resource::<Self>() {
            return Err("正在录像，请先保存或取消当前录像".into());
        }
        Self::require_idle(world)?;
        let start = Snapshot::capture(world)?;
        world.insert_resource(Self {
            replay: Replay {
                project: PROJECT.into(),
                recorded_at: SystemTime::now(),
                start,
                steps: Vec::new(),
                answers: BTreeMap::new(),
            },
            undo: Vec::new(),
        });
        tracing::info!("开始录制路线");
        Ok(())
    }

    fn require_idle(world: &mut World) -> Result {
        let control = world
            .query_filtered::<&HeroControl, With<Hero>>()
            .single(world)?;
        if !mota_movement::can_act(
            *control,
            world.resource::<DialogueQueue>(),
            world.resource::<PendingTravel>(),
        ) {
            return Err("请等勇士恢复自由行动".into());
        }
        Ok(())
    }

    /// 已录入的操作数。
    pub fn steps(&self) -> usize {
        self.replay.steps.len()
    }

    /// 只创建新录像，写入成功后结束录制。失败时可换名重试。
    pub fn save(world: &mut World, path: &Path) -> Result {
        Self::require_idle(world)?;
        let current = world.get_resource::<Self>().ok_or("尚未开始录像")?;
        let bytes = postcard::to_stdvec(&current.replay)?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::File::create_new(path)?.write_all(&bytes)?;
        tracing::info!(path = %path.display(), steps = current.steps(), "已保存录像");
        world.remove_resource::<Self>();
        Ok(())
    }

    /// 只记录成功切换的主动技能，开关技能不产生撤回点。
    pub fn skill_changed(&mut self, skill: mota_characters::ActiveSkill) {
        self.replay.steps.push(Step::ToggleSkill(skill));
    }

    pub(super) fn mark(&mut self) {
        self.undo.push(self.steps().saturating_sub(1));
    }

    pub(super) fn menu_action(&mut self, step: Step, undoable: bool) {
        self.replay.steps.push(step);
        if undoable {
            self.mark();
        }
    }

    pub(super) fn rewind(world: &mut World) -> Result {
        let Some(mut recording) = world.get_resource_mut::<Self>() else {
            return Ok(());
        };
        if let Some(index) = recording.undo.pop() {
            recording.replay.steps.truncate(index);
            recording.replay.answers.retain(|step, _| *step <= index);
        } else {
            // 撤回到了本段起点之前，原路线已不再经过当前进度。
            world.remove_resource::<Self>();
            Self::start(world)?;
        }
        Ok(())
    }
}

/// 采集实际起步、商店选择和楼传目标。
pub struct RecordingPlugin;

impl Plugin for RecordingPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(answer).add_observer(movement).add_systems(
            mota_event::GameTick,
            choices.before(mota_event::AdvanceEvents),
        );
    }
}

fn answer(event: On<Answer>, recording: Option<ResMut<Recording>>) {
    if let Some(mut recording) = recording {
        let step = recording.steps();
        recording
            .replay
            .answers
            .entry(step)
            .or_default()
            .push(*event);
    }
}

fn movement(event: On<Movement>, recording: Option<ResMut<Recording>>) {
    if let Some(mut recording) = recording {
        recording.replay.steps.push(match *event {
            Movement::Step(direction) => Step::Move {
                direction,
                purchase: None,
            },
            Movement::Face(direction) => Step::Face(direction),
        });
    }
}

fn choices(
    mut teleports: MessageReader<Teleport>,
    floors: Query<&MapId>,
    shop: Query<&ShopVisit, With<Hero>>,
    recording: Option<ResMut<Recording>>,
) -> Result {
    let Some(mut recording) = recording else {
        teleports.clear();
        return Ok(());
    };
    let steps = &mut recording.replay.steps;
    for request in teleports.read() {
        steps.push(Step::Teleport(*floors.get(request.0)?));
    }
    if let Ok(&ShopVisit::Buy(index)) = shop.single()
        && let Some(Step::Move { purchase, .. }) = steps.last_mut()
    {
        *purchase = Some(index);
    }
    Ok(())
}
