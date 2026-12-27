use super::{Folder, MapNode, MapTree};
use crate::icons::Icon;
use bevy::{
    prelude::*,
    text::{FontSize, LineBreak},
};
use bevy_widgetry::{
    text::WidgetryText,
    tree::{
        TreeFailure, WidgetryTreeAppExt, WidgetryTreeColorOverrides, WidgetryTreeRenderer,
        WidgetryTreeState,
    },
};

pub(super) const HEIGHT: f32 = 34.0;

#[derive(Component)]
pub(super) struct Label;

pub(super) fn colors() -> WidgetryTreeColorOverrides {
    let mut colors = WidgetryTreeColorOverrides::default();
    for state in [&mut colors.container.normal, &mut colors.container.focused] {
        state.background = Some(Color::NONE);
        state.border = Some(Color::NONE);
    }
    colors.item.selected.background = Some(Color::srgb_u8(40, 75, 123));
    colors.item.selected.foreground = Some(Color::WHITE);
    colors.item.hovered.background = Some(Color::srgb_u8(43, 51, 67));
    colors
}

pub(super) fn register(app: &mut App) -> Result<(), TreeFailure> {
    app.register_renderer::<Folder>(WidgetryTreeRenderer::new(|_, group: &Folder| {
        row(Icon::Folder, group.0)
    }))?;
    app.register_renderer::<MapNode>(WidgetryTreeRenderer::new(|_, node: &MapNode| {
        row(Icon::Map, node.0.name)
    }))?;
    Ok(())
}

pub(super) fn heading() -> impl Scene {
    bsn! {
        Text("地图") WidgetryText TextFont {font_size: FontSize::Px(18.)}
        Node {margin: UiRect::axes(px(10), px(6))}
    }
}

fn row(icon: Icon, name: &'static str) -> impl SceneList {
    bsn_list! {
        Node { align_items: AlignItems::Center, column_gap: px(8), flex_shrink: 0.0 }
        Pickable::IGNORE
        Children [
            @crate::icons::icon(icon)
            --
            Text(name) WidgetryText TextFont {font_size: FontSize::Px(16.)}
            TextLayout {linebreak: LineBreak::NoWrap}
            Node {flex_shrink: 0.0}
            template(|_| Ok(Label)) Pickable::IGNORE
        ]
    }
}

// 由外层双轴滚动区滚动。用排版后的文字右边界计入实际缩进、图标与字宽。
pub(super) fn fit_tree(
    tree: Single<
        (
            &WidgetryTreeState,
            &ComputedNode,
            &UiGlobalTransform,
            &mut Node,
        ),
        With<MapTree>,
    >,
    labels: Query<(&ComputedNode, &UiGlobalTransform), With<Label>>,
) {
    let (state, computed, transform, mut node) = tree.into_inner();
    let left = transform.translation.x - computed.size().x * 0.5;
    let right = labels
        .iter()
        .map(|(n, t)| t.translation.x + n.size().x * 0.5 - left)
        .fold(0.0, f32::max);
    let width = px((right * computed.inverse_scale_factor()).ceil() + 12.);
    let height = px(HEIGHT * state.visible_items().len() as f32 + 2.);
    if node.width != width || node.height != height {
        node.width = width;
        node.height = height;
    }
}
