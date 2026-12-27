mod tree;

use crate::state::{MapNode, SelectedMap};

use bevy::prelude::*;
use bevy_widgetry::{
    scroll_area::{ScrollAxis, WidgetryScrollArea, WidgetryScrollAreaViewport},
    tree::{
        TreeViewFailure, WidgetryTreeEvent, WidgetryTreeEventKind, WidgetryTreeModel,
        WidgetryTreeNode, WidgetryTreePlugin, WidgetryTreeView,
    },
};
use mota_group::GroupEntry;
use mota_map::MapGroup;
use mota_map_index::{MapId, MapIndex};
use viewer_event_catalog::ShowObject;

#[derive(Component)]
struct Folder(&'static str);

#[derive(Component)]
struct MapTree;

pub(super) struct Catalog {
    pub source: Entity,
    first: Option<Entity>,
}

pub(super) fn install(app: &mut App) {
    app.add_plugins(WidgetryTreePlugin);
    if let Err(error) = tree::register(app) {
        app.world_mut()
            .commands()
            .queue(move |_: &mut World| -> Result { Err(error.into_bevy_error()) });
    }
    app.add_observer(select_map)
        .add_observer(locate)
        .add_observer(forward_scroll)
        .add_systems(Update, tree::fit_tree);
}

// 内层列表即使没有溢出也会消费滚轮。从树根继续冒泡给外层双轴滚动区。
fn forward_scroll(
    event: On<PointerScroll>,
    viewports: Query<(), With<WidgetryScrollAreaViewport>>,
    parents: Query<&ChildOf>,
    trees: Query<(), With<MapTree>>,
    mut commands: Commands,
) {
    if viewports.contains(event.entity)
        && let Some(tree) = parents
            .iter_ancestors(event.entity)
            .find(|&id| trees.contains(id))
    {
        commands.trigger(PointerScroll {
            entity: tree,
            ..event.event().clone()
        });
    }
}

pub(super) fn build(world: &mut World) -> Result<Catalog> {
    let group = world
        .remove_resource::<MapGroup>()
        .ok_or("缺少工程地图目录")?;
    let root = world.spawn(Name::new(group.name)).id();
    let mut first = None;
    append(world, root, group, &mut first, &mut 0);
    let source = world.spawn(WidgetryTreeModel::new(root)).id();
    Ok(Catalog { source, first })
}

fn append(
    world: &mut World,
    parent: Entity,
    group: MapGroup,
    first: &mut Option<Entity>,
    next: &mut usize,
) {
    for entry in group.entries {
        let mut node = world.spawn((WidgetryTreeNode, ChildOf(parent)));
        match entry {
            GroupEntry::Group(child) => {
                let id = node
                    .insert((Folder(child.name), Name::new(child.name)))
                    .id();
                append(world, id, child, first, next);
            }
            GroupEntry::Item(map) => {
                first.get_or_insert(
                    node.insert((MapNode(map), MapId(*next), Name::new(map.name)))
                        .id(),
                );
                *next += 1;
            }
        }
    }
}

pub(super) fn sidebar(source: Entity) -> impl Scene {
    bsn! {
        Name("MapSidebar")
        Node { width: px(240), flex_shrink: 0.0, flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(8)), row_gap: px(8) }
        BackgroundColor(Color::srgb_u8(28, 33, 44))
        Children [
            @tree::heading()
            --
            @WidgetryScrollArea {
                @axis: ScrollAxis::Both,
                @children: bsn_list! {
                    @WidgetryTreeView { @source: source, @item_height: {tree::HEIGHT}, @colors: {tree::colors()} }
                    template(|_| Ok(MapTree))
                    Name("MapTree")
                    Node {min_width: percent(100), flex_shrink: 0.0}
                }
            }
            Node { flex_grow: 1.0, min_height: px(0), min_width: px(0) }
        ]
    }
}

pub(super) fn select_first(world: &mut World, catalog: Catalog) -> Result {
    let Some(first) = catalog.first else {
        return Ok(());
    };
    select_node(world, first)
}

fn locate(event: On<ShowObject>, mut commands: Commands) {
    let handle = event.event().0;
    commands.queue(move |world: &mut World| -> Result {
        let position = world
            .resource::<MapIndex>()
            .get(handle)
            .ok_or("找不到要定位的地图对象")?
            .position
            .clone();
        let node = world
            .query_filtered::<(Entity, &MapId), With<MapNode>>()
            .iter(world)
            .find_map(|(node, id)| (*id == handle.map).then_some(node))
            .ok_or("目标地图不在目录中")?;
        select_node(world, node)?;
        world.resource_mut::<SelectedMap>().0 = Some(node);
        crate::scene::open_selected(world)?;
        world.insert_resource(crate::state::SelectedCell {
            position: Some(position),
            focus: Some(handle),
        });
        Ok(())
    });
}

fn select_node(world: &mut World, first: Entity) -> Result {
    let tree = world
        .query_filtered::<Entity, With<MapTree>>()
        .single(world)?;
    let parents = world
        .query::<&ChildOf>()
        .query(world)
        .iter_ancestors(first)
        .filter(|&id| world.get::<Folder>(id).is_some())
        .collect::<Vec<_>>();
    for parent in parents.into_iter().rev() {
        WidgetryTreeView::expand(world, tree, parent).map_err(TreeViewFailure::into_bevy_error)?;
    }
    WidgetryTreeView::select(world, tree, Some(first)).map_err(TreeViewFailure::into_bevy_error)?;
    Ok(())
}

// 树控件允许多选。仅接受地图节点，并在用户点到分组时保持原选择。
fn select_map(
    event: On<WidgetryTreeEvent>,
    trees: Query<(), With<MapTree>>,
    maps: Query<(), With<MapNode>>,
    mut current: ResMut<SelectedMap>,
    mut commands: Commands,
) {
    let WidgetryTreeEventKind::SelectionChanged {
        selected, added, ..
    } = &event.kind
    else {
        return;
    };
    let tree = event.entity;
    if !trees.contains(tree) {
        return;
    }
    if let Some(&node) = added.iter().find(|&&node| maps.contains(node)) {
        current.0 = Some(node);
    }
    let target = current.0;
    if selected.len() == target.iter().count() && target.is_none_or(|node| selected.contains(&node))
    {
        return;
    }
    commands.queue(move |world: &mut World| -> Result {
        WidgetryTreeView::replace_selection(world, tree, target)
            .map_err(TreeViewFailure::into_bevy_error)?;
        Ok(())
    });
}
