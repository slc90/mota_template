use super::outline;
use crate::state::OpenMap;
use bevy::{prelude::*, text::FontSize, ui_widgets::ValueChange};
use bevy_widgetry::{
    segmented::{WidgetrySegmented, WidgetrySegmentedColorOverrides, WidgetrySegmentedOption},
    text::WidgetryText,
};
use mota_map::{EventLayer, GridPosition, GridSize, InteractiveLayer, StaticLayer};

#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layer {
    #[default]
    All,
    Static,
    Interactive,
    Event,
}

const OPTIONS: [(Layer, &str); 4] = [
    (Layer::All, "全部"),
    (Layer::Static, "静态"),
    (Layer::Interactive, "交互"),
    (Layer::Event, "事件"),
];

pub(super) fn selector() -> impl Scene {
    let options = OPTIONS.map(|(_, label)| {
        bsn! {
            @WidgetrySegmentedOption Name(label)
            Node { padding: UiRect::horizontal(px(4)) }
            Children [
                Text(label) WidgetryText TextFont {font_size: FontSize::Px(15.)} Pickable::IGNORE
            ]
        }
    });
    bsn! {
        Node {align_items: AlignItems::Center, column_gap: px(12)}
        Children [
            Text("图层") WidgetryText TextFont {font_size: FontSize::Px(16.)}
            Node {flex_shrink: 0.}
            --
            @WidgetrySegmented { @equal_width: true, @colors: {colors()} } Name("MapLayers")
            Node {width: px(248), min_width: px(168), height: px(34)}
            on(select)
            Children [{Vec::from(options)}]
        ]
    }
}

fn colors() -> WidgetrySegmentedColorOverrides {
    let mut colors = WidgetrySegmentedColorOverrides::default();
    for state in [&mut colors.container.normal, &mut colors.container.focused] {
        state.background = Some(Color::srgb_u8(19, 23, 32));
    }
    colors.option.checked.normal.background = Some(Color::srgb_u8(40, 75, 123));
    colors.option.checked.hovered.background = Some(Color::srgb_u8(48, 88, 141));
    colors.option.unchecked.hovered.background = Some(Color::srgb_u8(43, 51, 67));
    colors
}

fn select(event: On<ValueChange<usize>>, mut layer: ResMut<Layer>) {
    if let Some(&(next, label)) = OPTIONS.get(event.value) {
        layer.set_if_neq(next);
        tracing::debug!(layer = label, "切换查看图层");
    }
}

// 保存场景原色，切换时始终从原始透明度计算。
#[derive(Component)]
pub(super) struct OriginalColor(Color);

pub(super) fn apply(
    layer: Res<Layer>,
    map: Option<Res<OpenMap>>,
    children: Query<&Children>,
    mut objects: Query<(
        &GridPosition,
        &GridSize,
        Has<StaticLayer>,
        Has<InteractiveLayer>,
        Has<EventLayer>,
        Option<&mut Sprite>,
        Option<&OriginalColor>,
    )>,
    markers: Single<Entity, With<outline::Markers>>,
    mut commands: Commands,
) {
    let Some(map) = map else { return };
    if !map.is_changed() && !layer.is_changed() {
        return;
    }
    commands.entity(*markers).despawn_children();
    let Ok(children) = children.get(map.root) else {
        return;
    };
    for entity in children.iter() {
        let Ok((cell, size, terrain, interactive, event, sprite, original)) =
            objects.get_mut(entity)
        else {
            continue;
        };
        if *layer == Layer::Event && event {
            outline::mark(&mut commands, *markers, cell, *size);
        }
        let Some(mut sprite) = sprite else { continue };
        let focused = match *layer {
            Layer::All => true,
            Layer::Static => terrain,
            Layer::Interactive => interactive,
            Layer::Event => event,
        };
        let color = original.map_or(sprite.color, |original| original.0);
        if !focused && original.is_none() {
            commands.entity(entity).insert(OriginalColor(color));
        }
        let target = if focused {
            color
        } else {
            color.with_alpha(color.alpha() * 0.26)
        };
        if sprite.color != target {
            sprite.color = target;
        }
    }
}
