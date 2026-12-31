use bevy::prelude::*;
use mota_characters::{Hero, StepDuration};
use mota_control::HeroControl;
use mota_dialogue::DialogueQueue;
use mota_game_world::{Route, Step};
use mota_map_index::{CurrentMap, MapId};
use mota_movement::MoveInput;
use mota_shop_rules::ShopVisit;
use mota_travel::{PendingTravel, Teleport};
use std::time::Duration;

const SPEEDS: [f32; 6] = [0.5, 1., 2., 4., 8., 16.];

#[derive(Default)]
enum Phase {
    #[default]
    Ready,
    Acting,
    Dialogue,
    Shop,
}

#[derive(Resource, Default)]
pub(super) struct Playback {
    pub paused: bool,
    pub dragging: bool,
    speed: usize,
    phase: Phase,
    answered: usize,
    remaining: Duration,
    single: bool,
    pub seek: Option<usize>,
    catching_up: Option<usize>,
}

#[derive(Component, Clone, Copy)]
pub(super) enum ButtonAction {
    Previous,
    Toggle,
    Next,
    Speed,
    Close,
}

impl Playback {
    pub fn new() -> Self {
        Self {
            speed: 1,
            ..default()
        }
    }

    pub fn speed(&self) -> f32 {
        SPEEDS[self.speed]
    }

    pub fn click(&mut self, action: ButtonAction, route: &Route) {
        let step = route.completed();
        match action {
            ButtonAction::Previous if self.paused => {
                self.seek = Some(if matches!(self.phase, Phase::Ready) {
                    step.saturating_sub(1)
                } else {
                    step
                });
            }
            ButtonAction::Next if self.paused && step < route.total() => {
                self.paused = false;
                self.single = true;
            }
            ButtonAction::Toggle => {
                if step == route.total() {
                    self.seek = Some(0);
                }
                self.single = false;
                self.paused = !self.paused;
            }
            ButtonAction::Speed => self.speed = (self.speed + 1) % SPEEDS.len(),
            _ => {}
        }
    }

    pub fn update(&mut self, world: &mut World) -> Result {
        if let Some(target) = self.seek.take() {
            self.seek_to(world, target)?;
        }
        if let Some(target) = self.catching_up {
            // 首次跳转需要补算从未播放过的步骤。长路线分帧处理，拖动时可随时改选目标。
            for _ in 0..128 {
                if world.resource::<Route>().completed() >= target {
                    self.catching_up = None;
                    break;
                }
                self.advance(world, Duration::from_secs(1), true)?;
            }
            player_map_scene::clear_impacts(world);
        } else if !self.paused && !self.dragging {
            let mut budget = world.resource::<Time>().delta();
            while !budget.is_zero() && !self.paused {
                // 以短时间片推进，倍速播放时一帧可以完成多步。
                let delta = budget.min(Duration::from_micros(12500));
                self.advance(world, delta, false)?;
                budget -= delta;
            }
        }
        if world.resource::<Route>().next_step().is_none() {
            self.paused = true;
        }
        Ok(())
    }

    fn seek_to(&mut self, world: &mut World, target: usize) -> Result {
        let previous = world.resource::<CurrentMap>().0;
        world.insert_resource(mota_cutscene::Stage::default());
        Route::restore(world, target)?;
        let current = world.resource::<CurrentMap>().0;
        if previous != current {
            mota_map_render::hide_map(world, previous);
        }
        mota_map_render::show_map(world, current)?;
        self.single = false;
        self.phase = Phase::Ready;
        self.catching_up = Some(target);
        Ok(())
    }

    fn advance(&mut self, world: &mut World, delta: Duration, seeking: bool) -> Result {
        let Some(step) = world.resource::<Route>().next_step() else {
            self.paused = true;
            return Ok(());
        };
        let mut hero = world.query_filtered::<Entity, With<Hero>>().single(world)?;
        match self.phase {
            Phase::Ready => {
                self.answered = 0;
                hero = begin(world, hero, step)?;
                self.phase = Phase::Acting;
                let millis = world.get::<StepDuration>(hero).ok_or("勇士缺少步长")?.0;
                self.remaining = Duration::from_millis(millis.get().into());
            }
            Phase::Dialogue | Phase::Shop => {
                self.remaining = self.remaining.saturating_sub(delta);
                if !seeking && !self.remaining.is_zero() {
                    // 台词停留期间，和它同时开始的过场动作仍按回放速度推进。
                    if matches!(self.phase, Phase::Dialogue)
                        && world.resource::<mota_cutscene::Stage>().clip().is_some()
                    {
                        tick(world, delta);
                    }
                    return Ok(());
                }
                if matches!(self.phase, Phase::Dialogue) {
                    world.resource_scope(|world, mut queue: Mut<DialogueQueue>| {
                        queue.advance(&mut world.resource_mut::<mota_dialogue::Journal>());
                    });
                } else if world.get::<mota_shop_rules::TradeVisit>(hero).is_some() {
                    if matches!(step, Step::Trade { .. }) && !mota_game_world::trade(world, hero)? {
                        return Err("录像中购买物品的金币不足".into());
                    }
                    mota_game_world::leave_merchant(world, hero);
                } else {
                    let answer = match step {
                        Step::Move {
                            purchase: Some(i), ..
                        } => ShopVisit::Buy(i),
                        _ => ShopVisit::Leave,
                    };
                    world.entity_mut(hero).insert(answer);
                }
                self.phase = Phase::Acting;
            }
            Phase::Acting => {}
        }
        self.remaining = self.remaining.saturating_sub(delta);
        if seeking {
            world.resource_mut::<mota_cutscene::Stage>().skip(None);
        }
        tick(world, delta);
        let control = *world.get::<HeroControl>(hero).ok_or("录像中找不到勇士")?;
        let dialogue = world.resource::<DialogueQueue>();
        if control == HeroControl::Defeated {
            return Err("回放中勇士战败，无法继续".into());
        } else if let Some(prompt) = dialogue.pending.front() {
            if !prompt.answers.is_empty() {
                let answer = world.resource::<Route>().answer(self.answered)?;
                let selected = prompt
                    .answers
                    .iter()
                    .position(|&a| a == answer)
                    .ok_or("录像中的回答不在当前选项中")?;
                world.resource_mut::<DialogueQueue>().pending[0].selected = selected;
                self.answered += 1;
            }
            self.phase = Phase::Dialogue;
            self.remaining = Duration::from_millis(1800);
        } else if control == HeroControl::Shopping {
            if let Step::Move {
                purchase: Some(index),
                ..
            } = step
            {
                world.entity_mut(hero).insert(ShopVisit::Choosing(index));
            }
            self.phase = Phase::Shop;
            self.remaining = Duration::from_millis(900);
        } else if (seeking || self.remaining.is_zero())
            && mota_movement::can_act(control, dialogue, world.resource::<PendingTravel>())
        {
            Route::complete(world)?;
            self.phase = Phase::Ready;
            if self.single {
                self.paused = true;
                self.single = false;
            }
        }
        Ok(())
    }
}

fn tick(world: &mut World, delta: Duration) {
    let mut time = Time::<()>::default();
    time.advance_by(delta);
    world.insert_resource(time);
    world.run_schedule(mota_event::GameTick);
}

fn begin(world: &mut World, hero: Entity, step: Step) -> Result<Entity> {
    match step {
        Step::Move { direction, .. } => {
            world.write_message(MoveInput::Start(direction));
            player_movement::apply_movement(world)?;
            world.write_message(MoveInput::Release(direction));
            player_movement::apply_movement(world)?;
        }
        Step::SwitchHero(id) => return mota_game_world::switch_hero(world, id),
        Step::Face(facing) => {
            world.entity_mut(hero).insert(facing);
        }
        Step::ToggleSkill(skill) => {
            let mut skills = world
                .get_mut::<mota_battle::BattleSkills>(hero)
                .ok_or("录像中找不到勇士技能")?;
            if !skills.toggle(skill) {
                return Err(format!("录像中无法切换{}", skill.info().icon.name).into());
            }
        }
        Step::Trade {
            merchant,
            side,
            row,
        } => mota_game_world::replay_trade(world, hero, merchant, side, row)?,
        Step::ChangeGear(change) => mota_game_world::change_gear(world, hero, change)?,
        Step::UseTool(kind) => {
            let action = mota_game_world::ToolUse::prepare(world, hero, kind)
                .map_err(|reason| format!("录像中无法使用{}，{reason}", kind.image().name))?;
            mota_game_world::use_tool(world, action)?;
        }
        Step::UseRemedy(kind) => {
            if !mota_game_world::use_remedy(world, hero, kind)? {
                return Err(format!("录像中无法使用{}", kind.image().name).into());
            }
        }
        Step::Teleport(map) => {
            let target = world
                .query::<(Entity, &MapId)>()
                .iter(world)
                .find_map(|(entity, id)| (*id == map).then_some(entity))
                .ok_or("录像中的楼传目标不存在")?;
            world.entity_mut(hero).insert(HeroControl::Travel);
            world.write_message(Teleport(target));
        }
    }
    Ok(hero)
}
