use bevy::prelude::*;
use mota_image::{LoadedImages, items::YELLOW_KEY};

const VALUE: Color = Color::srgb_u8(255, 247, 221);
const WEAKENED: Color = Color::srgb_u8(255, 91, 91);

pub(super) fn spawn(
    commands: &mut Commands,
    bar: Entity,
    values: &super::Values,
    images: &LoadedImages,
) -> Result {
    let effective = if values.weakness.is_some() {
        WEAKENED
    } else {
        VALUE
    };
    for (name, value, color) in [
        ("等级", values.level, VALUE),
        ("生命", values.health, VALUE),
        ("攻击", values.attack, effective),
        ("防御", values.defense, effective),
        ("护盾", values.shield, VALUE),
        ("经验", values.experience, VALUE),
        ("金币", values.gold, VALUE),
    ] {
        commands.spawn(row(
            bar,
            super::label(name, Color::srgb_u8(188, 207, 239)),
            value,
            color,
        ));
    }
    let (energy, capacity) = values.skills.energy();
    commands.spawn(row(
        bar,
        super::label("能量", Color::srgb_u8(188, 207, 239)),
        format!("{energy}/{capacity}"),
        Color::srgb_u8(113, 224, 255),
    ));
    let key = images.image(YELLOW_KEY).ok_or("状态栏黄钥匙图片未加载")?;
    commands.spawn(row(
        bar,
        (
            Pickable::IGNORE,
            ImageNode::new(key.clone()),
            Node {
                width: px(44),
                height: px(44),
                ..default()
            },
        ),
        values.keys,
        Color::srgb_u8(255, 214, 129),
    ));
    Ok(())
}

fn row(bar: Entity, caption: impl Bundle, value: impl ToString, color: Color) -> impl Bundle {
    (
        ChildOf(bar),
        Pickable::IGNORE,
        Node {
            height: px(60),
            margin: UiRect::horizontal(px(24)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        children![caption, super::label(&value.to_string(), color)],
    )
}
