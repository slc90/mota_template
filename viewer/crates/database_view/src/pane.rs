use bevy::{prelude::*, ui::ScrollPosition};
use bevy_widgetry::scroll_area::{
    WidgetryScrollArea, WidgetryScrollAreaContent, WidgetryScrollAreaViewport,
};
use viewer_widgets as ui;

pub(super) struct Pane {
    pub root: Entity,
    pub body: Entity,
    pub viewport: Entity,
}

/// 隐藏时保留上次有效的视口位置，重新布局后恢复。
#[derive(Component, Default)]
pub(super) struct Offset {
    y: f32,
    visible: bool,
}

pub(super) fn remember(
    mut panes: Query<
        (&ComputedNode, &mut ScrollPosition, &mut Offset),
        Or<(Changed<ComputedNode>, Changed<ScrollPosition>)>,
    >,
) {
    for (node, mut scroll, mut offset) in &mut panes {
        if node.size().min_element() <= 0. {
            offset.visible = false;
            continue;
        }
        let limit = (node.content_size().y - node.size().y).max(0.) * node.inverse_scale_factor();
        if !offset.visible {
            scroll.0.y = offset.y.min(limit);
            offset.visible = true;
        }
        offset.y = scroll.0.y.clamp(0., limit);
    }
}

fn child<T: Component>(world: &World, parent: Entity) -> Option<Entity> {
    world
        .get::<Children>(parent)?
        .iter()
        .find(|&id| world.get::<T>(id).is_some())
}

pub(super) fn create(
    world: &mut World,
    parent: Entity,
    name: &str,
    width: Val,
    background: Color,
) -> Result<Pane> {
    let root = world
        .spawn((
            Name::new(name.to_owned()),
            ChildOf(parent),
            Node {
                width,
                height: percent(100),
                min_width: px(0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(10)),
                row_gap: px(8),
                ..default()
            },
            BackgroundColor(background),
        ))
        .id();
    let area = world
        .spawn_scene(bsn! {
            @WidgetryScrollArea
            Node {flex_grow:1.,flex_basis:px(0),min_width:px(0),min_height:px(0)}
        })?
        .id();
    world.entity_mut(root).add_child(area);
    let viewport =
        child::<WidgetryScrollAreaViewport>(world, area).ok_or("数据库滚动区未创建视口")?;
    let body =
        child::<WidgetryScrollAreaContent>(world, viewport).ok_or("数据库滚动区未创建内容")?;
    world.entity_mut(viewport).insert(Offset::default());
    let mut node = world.get_mut::<Node>(body).ok_or("数据库列表缺少布局")?;
    node.row_gap = px(5);
    node.flex_direction = FlexDirection::Column;
    Ok(Pane {
        root,
        body,
        viewport,
    })
}

pub(super) fn heading(c: &mut Commands, pane: &Pane, label: &str) {
    let title = ui::text(c, pane.root, label, 16., ui::MUTED);
    c.entity(title).insert(Node {
        margin: UiRect::axes(px(10), px(6)),
        flex_shrink: 0.,
        ..default()
    });
    c.entity(pane.root).insert_child(0, title);
}
