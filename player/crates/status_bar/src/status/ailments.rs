use bevy::prelude::*;
pub(super) fn spawn(commands: &mut Commands, bar: Entity, values: &super::Values) {
    let bottom = commands
        .spawn((
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                margin: UiRect {
                    top: Val::Auto,
                    bottom: px(24),
                    left: px(24),
                    right: px(24),
                },
                row_gap: px(12),
                ..default()
            },
        ))
        .id();
    for (name, stacks, color) in [
        ("中毒", values.poison, Color::srgb_u8(156, 226, 131)),
        ("迟缓", values.slow, Color::srgb_u8(170, 195, 255)),
        ("衰弱", values.weakness, Color::srgb_u8(255, 154, 126)),
    ] {
        if let Some(stacks) = stacks {
            commands.spawn((
                ChildOf(bottom),
                super::label(&format!("{name}  {stacks} 层"), color),
            ));
        }
    }
    if values.cursed {
        commands.spawn((
            ChildOf(bottom),
            super::label("诅咒", Color::srgb_u8(218, 166, 255)),
        ));
    }
}
