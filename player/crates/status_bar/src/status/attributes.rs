use bevy::prelude::*;
const VALUE: Color = Color::srgb_u8(255, 247, 221);
const WEAKENED: Color = Color::srgb_u8(255, 91, 91);

pub(super) fn spawn(commands: &mut Commands, bar: Entity, values: &super::Values) {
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
        ("黄钥匙", values.keys, Color::srgb_u8(255, 214, 129)),
    ] {
        commands.spawn((
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                height: px(60),
                margin: UiRect::horizontal(px(24)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            children![
                super::label(name, Color::srgb_u8(188, 207, 239)),
                super::label(&value.to_string(), color),
            ],
        ));
    }
}
