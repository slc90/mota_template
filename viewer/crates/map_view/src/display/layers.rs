use super::outline;
use crate::state::OpenMap;
use bevy::{prelude::*, text::FontSize, ui_widgets::ValueChange};
use bevy_widgetry::{
    segmented::{WidgetrySegmented, WidgetrySegmentedColorOverrides, WidgetrySegmentedOption},
    text::WidgetryText,
};
use mota_grid::GridPosition;
use mota_grid::GridSize;
use mota_object::EventLayer;
use mota_object::InteractiveLayer;
use mota_object::StaticLayer;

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
    objects: Query<(
        &GridPosition,
        &GridSize,
        Has<StaticLayer>,
        Has<InteractiveLayer>,
        Has<EventLayer>,
    )>,
    mut sprites: Query<(&mut Sprite, Option<&OriginalColor>), With<mota_map_render::MapSprite>>,
    markers: Single<Entity, With<outline::Markers>>,
    mut commands: Commands,
) {
    let Some(map) = map else { return };
    if !map.is_changed() && !layer.is_changed() {
        return;
    }
    commands.entity(*markers).despawn_children();
    let Ok(objects_on_map) = children.get(map.root) else {
        return;
    };
    for entity in objects_on_map.iter() {
        let Ok((cell, size, terrain, interactive, event)) = objects.get(entity) else {
            continue;
        };
        if *layer == Layer::Event && event {
            outline::mark(&mut commands, *markers, cell, *size);
        }
        let Ok(visuals) = children.get(entity) else {
            continue;
        };
        for visual in visuals.iter() {
            let Ok((mut sprite, original)) = sprites.get_mut(visual) else {
                continue;
            };
            let focused = match *layer {
                Layer::All => true,
                Layer::Static => terrain,
                Layer::Interactive => interactive,
                Layer::Event => event,
            };
            let color = original.map_or(sprite.color, |original| original.0);
            if !focused && original.is_none() {
                commands.entity(visual).insert(OriginalColor(color));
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
}
