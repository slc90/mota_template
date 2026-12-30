use crate::{
    list::{column, label, row},
    view::{FOCUS_COLOR, RightPanel},
};
use bevy::prelude::*;
use bevy_widgetry::theme::WidgetryTheme;
use mota_characters::Hero;
use mota_image::LoadedImages;
use mota_inventory::{EffectiveStats, Equipped, Gear, GearChange, Inventory, Slot};
use player_lifecycle::{GameMenuChoice, Screen};

pub(crate) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<RightPanel>>,
    hero: Query<EntityRef, With<Hero>>,
    images: Res<LoadedImages>,
) -> Result {
    if !screen.is_changed() && !theme.is_changed() {
        return Ok(());
    }
    let (selection, active) = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::Equipment)) => (default(), false),
        Screen::Equipment(selection) => (selection, true),
        _ => return Ok(()),
    };
    let root = panel.single()?;
    commands.entity(root).despawn_children();
    let hero = hero.single()?;
    let (equipped, bag) = hero.components::<(&Equipped, &Inventory)>();
    let body = commands
        .spawn((
            ChildOf(root),
            Node {
                height: percent(100),
                ..default()
            },
        ))
        .id();
    let slots = column(&mut commands, body, 380., "当前装备", &theme);
    let choices = column(&mut commands, body, 364., "可选装备", &theme);
    let detail = column(&mut commands, body, 0., "属性", &theme);
    let colors = &theme.list_view;
    let text = colors.container.normal.foreground;
    for (index, slot) in Slot::ALL.into_iter().enumerate() {
        let selected = selection.slot == index;
        let style = if selected {
            colors.item.selected
        } else {
            colors.item.normal
        };
        let line = row(&mut commands, slots, style.background);
        if active && selected && selection.choice.is_none() {
            commands.entity(line).insert(BorderColor::all(FOCUS_COLOR));
        }
        commands.spawn((ChildOf(line), label(slot.name(), 24., style.foreground)));
        item(
            &mut commands,
            line,
            &images,
            equipped.get(slot),
            "未装备",
            style.foreground,
        )?;
    }
    let slot = Slot::ALL[selection.slot];
    let mut change = None;
    let mut options = equipped.choices(bag, slot).peekable();
    if options.peek().is_none() {
        let line = row(&mut commands, choices, Color::NONE);
        commands.spawn((ChildOf(line), label("暂无可选装备", 23., text)));
    }
    for (index, option) in options.enumerate() {
        let selected = selection.choice == Some(index);
        let style = if selected {
            colors.item.selected
        } else {
            colors.item.normal
        };
        let line = row(&mut commands, choices, style.background);
        if selected {
            commands.entity(line).insert(BorderColor::all(FOCUS_COLOR));
            change = Some(option);
        }
        let gear = match option {
            GearChange::Wear(gear) => Some(gear),
            GearChange::Remove(_) => None,
        };
        item(&mut commands, line, &images, gear, "卸下", style.foreground)?;
    }

    let current = equipped.get(slot);
    let (caption, bonus) = match change {
        Some(GearChange::Wear(gear)) => (gear.image().name, Some(gear)),
        Some(GearChange::Remove(_)) => ("卸下", None),
        None => (current.map_or("未装备", |gear| gear.image().name), current),
    };
    let heading = row(&mut commands, detail, Color::NONE);
    commands.spawn((ChildOf(heading), label(caption, 28., FOCUS_COLOR)));
    if let Some(gear) = bonus {
        commands.spawn((ChildOf(heading), label(gear.bonus().to_string(), 23., text)));
    }
    stats(
        &mut commands,
        detail,
        text,
        equipped.stats(hero),
        change.map(|action| action.preview(hero)),
    );
    Ok(())
}

fn item(
    commands: &mut Commands,
    line: Entity,
    images: &LoadedImages,
    gear: Option<Gear>,
    empty: &str,
    color: Color,
) -> Result {
    let mut icon = commands.spawn((
        ChildOf(line),
        Node {
            width: px(44),
            height: px(44),
            ..default()
        },
    ));
    let name = if let Some(gear) = gear {
        let info = gear.image();
        icon.insert(ImageNode::new(
            images.image(info).ok_or("装备图片未加载")?.clone(),
        ));
        info.name
    } else {
        empty
    };
    commands.spawn((ChildOf(line), label(name, 25., color)));
    Ok(())
}

fn stats(
    commands: &mut Commands,
    parent: Entity,
    text: Color,
    current: EffectiveStats,
    next: Option<EffectiveStats>,
) {
    for (name, before, after) in [
        ("攻击", current.attack, next.map(|s| s.attack)),
        ("防御", current.defense, next.map(|s| s.defense)),
        ("护盾", current.shield, next.map(|s| s.shield)),
    ] {
        let line = row(commands, parent, Color::NONE);
        commands.spawn((ChildOf(line), label(name, 24., text)));
        commands.spawn((
            ChildOf(line),
            Node {
                width: px(108),
                justify_content: JustifyContent::End,
                ..default()
            },
            children![label(before.to_string(), 26., text)],
        ));
        if let Some(after) = after {
            let color = match after.cmp(&before) {
                std::cmp::Ordering::Greater => Color::srgb_u8(120, 226, 155),
                std::cmp::Ordering::Less => Color::srgb_u8(255, 142, 130),
                _ => text,
            };
            commands.spawn((ChildOf(line), label("→", 24., text)));
            commands.spawn((ChildOf(line), label(after.to_string(), 26., color)));
        }
    }
}
