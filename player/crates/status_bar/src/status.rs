mod ailments;
mod attributes;
mod equipment;
mod skills;

use bevy::{prelude::*, text::FontSize};
use mota_ailments::{Curse, Poison, Slowness, Weakness};
use mota_attributes::*;
use mota_battle::BattleSkills;
use mota_characters::Hero;
use mota_grid::MapSize;
use mota_inventory::{Equipped, Gear, Inventory, Slot};
use mota_map_index::CurrentMap;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

// 两种画面从各自世界的勇士读取同一组显示值。
#[derive(Clone, PartialEq)]
pub(super) struct Values {
    portrait: Handle<Image>,
    level: u32,
    health: u32,
    attack: u32,
    defense: u32,
    shield: u32,
    experience: u32,
    gold: u32,
    keys: u32,
    equipment: [Option<Gear>; Slot::ALL.len()],
    poison: Option<u32>,
    weakness: Option<u32>,
    slow: Option<u32>,
    cursed: bool,
}

impl Values {
    fn read(hero: EntityRef, images: &mota_image::LoadedImages) -> Option<Self> {
        let equipped = hero.get::<Equipped>()?;
        let stats = equipped.stats(hero);
        Some(Self {
            portrait: images
                .image(hero.get::<mota_characters::CharacterDefinition>()?.image)?
                .clone(),
            equipment: Slot::ALL.map(|slot| equipped.get(slot)),
            level: hero.get::<Level>()?.0,
            health: hero.get::<Health>()?.0,
            attack: stats.attack,
            defense: stats.defense,
            shield: stats.shield,
            experience: hero.get::<Experience>()?.0,
            gold: hero.get::<Gold>()?.0,
            keys: hero.get::<Inventory>()?.yellow_keys,
            slow: hero.get::<Slowness>().map(|v| v.0.get()),
            cursed: hero.contains::<Curse>(),
            poison: hero.get::<Poison>().map(|v| v.0.get()),
            weakness: hero.get::<Weakness>().map(|v| v.0.get()),
        })
    }
}

/// 用于选档的只读状态栏，离开预览后恢复显示本局勇士。
#[derive(Resource)]
pub struct PreviewStatus {
    floor: Name,
    values: Values,
    skills: BattleSkills,
}

impl PreviewStatus {
    /// 从独立世界读取楼层名和勇士的显示值。
    pub fn new(floor: &Name, hero: EntityRef, images: &mota_image::LoadedImages) -> Result<Self> {
        Ok(Self {
            floor: floor.clone(),
            skills: hero.components::<&BattleSkills>().clone(),
            values: Values::read(hero, images).ok_or("存档中勇士的属性不完整")?,
        })
    }
}

#[derive(Component)]
pub(super) struct LiveBar;

pub(super) fn sync(
    mut commands: Commands,
    canvas: Res<GameCanvas>,
    images: Res<mota_image::LoadedImages>,
    screen: Res<player_lifecycle::Screen>,
    current: Option<Res<CurrentMap>>,
    floors: Query<&Name, With<MapSize>>,
    hero: Query<EntityRef, With<Hero>>,
    preview: Option<Res<PreviewStatus>>,
    mut previous: Local<Option<PreviewStatus>>,
    bars: Query<Entity, With<LiveBar>>,
) -> Result {
    let live;
    let display = if let Some(preview) = preview.as_deref() {
        Some((&preview.floor, &preview.values, &preview.skills))
    } else if let Some(current) = current {
        let hero = hero.single()?;
        live = Values::read(hero, &images).ok_or("勇士的属性不完整")?;
        Some((
            floors.get(current.0)?,
            &live,
            hero.components::<&BattleSkills>(),
        ))
    } else {
        None
    };
    if previous
        .as_ref()
        .map(|last| (&last.floor, &last.values, &last.skills))
        == display
    {
        return Ok(());
    }
    for bar in &bars {
        commands.entity(bar).despawn();
    }
    *previous = match display {
        Some((floor, values, skills)) => {
            let bar = draw(
                &mut commands,
                canvas.root,
                &images,
                floor.as_str(),
                values,
                skills.energy(),
                *screen == player_lifecycle::Screen::Replay,
            )?;
            commands.entity(bar).insert(LiveBar);
            let right = equipment::spawn(&mut commands, canvas.root, &images, values)?;
            skills::spawn(&mut commands, right, &images, skills)?;
            Some(PreviewStatus {
                floor: floor.clone(),
                values: values.clone(),
                skills: skills.clone(),
            })
        }
        None => None,
    };
    Ok(())
}

fn draw(
    commands: &mut Commands,
    parent: Entity,
    images: &mota_image::LoadedImages,
    floor: &str,
    values: &Values,
    energy: (u32, u32),
    replay: bool,
) -> Result<Entity> {
    let gold = Color::srgb_u8(255, 214, 129);
    let bar = commands
        .spawn((
            Name::new("StatusBar"),
            ChildOf(parent),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                left: px(0),
                width: px(SIDEBAR_WIDTH),
                height: percent(100),
                padding: UiRect::bottom(px(if replay { 242. } else { 0. })),
                flex_direction: FlexDirection::Column,
                border: UiRect::right(px(2)),
                ..default()
            },
            BorderColor::all(gold.with_alpha(0.55)),
            BackgroundColor(Color::srgb_u8(17, 24, 48)),
        ))
        .id();
    let header = commands
        .spawn((
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                height: px(112),
                margin: UiRect::horizontal(px(20)),
                align_items: AlignItems::Center,
                column_gap: px(20),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BorderColor::all(gold.with_alpha(0.55)),
        ))
        .id();
    commands.spawn((
        ChildOf(header),
        Pickable::IGNORE,
        ImageNode::new(values.portrait.clone()),
        Node {
            width: px(64),
            flex_shrink: 0.,
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(header),
        Pickable::IGNORE,
        Text::new(floor),
        TextFont {
            font_size: FontSize::Px(28.),
            ..default()
        },
        TextColor(gold),
    ));
    attributes::spawn(commands, bar, values, energy, images)?;
    ailments::spawn(commands, bar, values);
    Ok(bar)
}

pub(super) fn label(text: &str, color: Color) -> impl Bundle + use<> {
    (
        Pickable::IGNORE,
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(26.),
            ..default()
        },
        TextColor(color),
    )
}
