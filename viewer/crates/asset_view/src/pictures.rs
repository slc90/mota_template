use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::{
    text::WidgetryText,
    tree::{
        TreeViewFailure, WidgetryTreeAppExt, WidgetryTreeEvent, WidgetryTreeEventKind,
        WidgetryTreeModel, WidgetryTreeNode, WidgetryTreePlugin, WidgetryTreeRenderer,
        WidgetryTreeView,
    },
};
use mota_group::GroupEntry;
use mota_image::{ImageGroup, ImageInfo};
use std::path::Path;
use viewer_widgets as ui;

#[derive(Component)]
struct Tree;
#[derive(Component)]
enum Item {
    Folder(&'static str),
    Picture(ImageInfo),
}
#[derive(Resource, Default, PartialEq)]
struct Selection(Option<Entity>);
#[derive(Component)]
struct Info;
#[derive(Component)]
struct Canvas;
#[derive(Component)]
struct Original;

pub(super) fn install(app: &mut App) {
    if !app.is_plugin_added::<WidgetryTreePlugin>() {
        app.add_plugins(WidgetryTreePlugin);
    }
    let renderer = WidgetryTreeRenderer::new(|_, item: &Item| {
        let (name, size): (&str, f32) = match item {
            Item::Folder(name) => (*name, 16.),
            Item::Picture(info) => (info.name, 15.),
        };
        bsn_list! {
            Node { align_items:AlignItems::Center }
            Pickable::IGNORE
            Children [
                Text(name) WidgetryText TextFont{font_size:FontSize::Px(size)} Pickable::IGNORE
            ]
        }
    });
    if let Err(error) = app.register_renderer::<Item>(renderer) {
        app.world_mut()
            .commands()
            .queue(move |_: &mut World| -> Result { Err(error.into_bevy_error()) });
    }
    app.init_resource::<Selection>()
        .add_observer(choose)
        .add_systems(Update, refresh);
}

pub(super) fn model(world: &mut World) -> (Entity, Option<Entity>) {
    let root = world.spawn(Name::new("ImageCatalog")).id();
    let mut first = None;
    world.resource_scope(|world, images: Mut<ImageGroup>| append(world, root, &images, &mut first));
    (world.spawn(WidgetryTreeModel::new(root)).id(), first)
}

fn append(world: &mut World, parent: Entity, group: &ImageGroup, first: &mut Option<Entity>) {
    for entry in &group.entries {
        let mut row = world.spawn((WidgetryTreeNode, ChildOf(parent)));
        match entry {
            GroupEntry::Group(child) => {
                let id = row
                    .insert((Name::new(child.name), Item::Folder(child.name)))
                    .id();
                append(world, id, child, first);
            }
            GroupEntry::Item(info) => {
                first.get_or_insert(
                    row.insert((Name::new(info.name), Item::Picture(*info)))
                        .id(),
                );
            }
        }
    }
}

pub(super) fn page(model: Entity) -> impl Scene {
    bsn! {
        Name("PicturePage") Node {width:percent(100),height:percent(100),min_width:px(0)}
        BackgroundColor(Color::srgb_u8(19,23,32))
        Children [
            Node {width:px(252),flex_shrink:0.,padding:UiRect::all(px(8))}
            BackgroundColor({ui::PANEL})
            Children[
                @WidgetryTreeView { @source:model, @item_height:34. }
                Name("PictureTree") template(|_|Ok(Tree))
                Node {width:percent(100),height:percent(100)}
            ]
            --
            Node {flex_grow:1., flex_basis:px(0),min_width:px(0),flex_direction:FlexDirection::Column}
            Children[
                Name("ImageDetails") template(|_|Ok(Info))
                Node {flex_shrink:0., min_height:px(52),padding:UiRect::axes(px(18),px(10)),
                      align_items:AlignItems::Center,column_gap:px(24),flex_wrap:FlexWrap::Wrap}
                BackgroundColor(Color::srgb_u8(25,30,41))
                --
                Name("ImageCanvas") template(|_|Ok(Canvas))
                Node {flex_grow:1.,flex_basis:px(0),min_height:px(0),overflow:Overflow::clip(),
                      align_items:AlignItems::Center,justify_content:JustifyContent::Center}
                Children[
                    Name("OriginalImage") template(|_|Ok(Original))
                    ImageNode Node {display:Display::None,flex_shrink:0.}
                ]
            ]
        ]
    }
}

pub(super) fn open(world: &mut World, first: Option<Entity>) -> Result {
    let tree = world.query_filtered::<Entity, With<Tree>>().single(world)?;
    WidgetryTreeView::expand_all(world, tree).map_err(TreeViewFailure::into_bevy_error)?;
    if let Some(first) = first {
        WidgetryTreeView::select(world, tree, Some(first))
            .map_err(TreeViewFailure::into_bevy_error)?;
    }
    Ok(())
}

fn choose(
    event: On<WidgetryTreeEvent>,
    trees: Query<(), With<Tree>>,
    items: Query<&Item>,
    mut selected: ResMut<Selection>,
    mut commands: Commands,
) {
    let WidgetryTreeEventKind::SelectionChanged {
        selected: rows,
        added,
        ..
    } = &event.kind
    else {
        return;
    };
    if !trees.contains(event.entity) {
        return;
    }
    if let Some(&id) = added
        .iter()
        .find(|&&id| matches!(items.get(id), Ok(Item::Picture(_))))
    {
        selected.set_if_neq(Selection(Some(id)));
    }
    if rows.len() != selected.0.iter().count() || selected.0.is_some_and(|id| !rows.contains(&id)) {
        WidgetryTreeView::queue_replace_selection(&mut commands, event.entity, selected.0);
    }
}

fn refresh(
    mut c: Commands,
    selected: Res<Selection>,
    items: Query<&Item>,
    header: Single<Entity, With<Info>>,
    canvas: Single<Ref<ComputedNode>, With<Canvas>>,
    original: Single<(&mut Node, &mut ImageNode), With<Original>>,
    server: Res<AssetServer>,
    mut pending: Local<bool>,
    images: Res<Assets<Image>>,
) {
    if !selected.is_changed() && !canvas.is_changed() && !*pending {
        return;
    }
    let (mut node, mut picture) = original.into_inner();
    if selected.is_changed() || *pending {
        let Some(Item::Picture(info)) = selected.0.and_then(|id| items.get(id).ok()) else {
            c.entity(*header).despawn_children();
            ui::text(&mut c, *header, "暂无图片", 16., ui::MUTED);
            return;
        };
        if selected.is_changed() {
            node.display = Display::None;
            picture.image = info.load(&server);
            c.entity(*header).despawn_children();
            ui::text(&mut c, *header, info.name, 18., ui::INK);
            *pending = true;
        }
        if let Some(image) = images.get(&picture.image) {
            node.display = Display::Flex;
            ui::text(
                &mut c,
                *header,
                format!("{} × {}", image.width(), image.height()),
                15.,
                ui::BLUE,
            );
        } else if matches!(
            server.load_state(picture.image.id()),
            bevy::asset::LoadState::Failed(_)
        ) {
            ui::text(&mut c, *header, "无法加载图片", 15., ui::MUTED);
        } else {
            return;
        }
        *pending = false;
        let format = Path::new(info.path)
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_uppercase();
        ui::text(&mut c, *header, format, 15., ui::MUTED);
        if let Ok(meta) = info.file().and_then(std::fs::metadata) {
            ui::text(
                &mut c,
                *header,
                format!("{:.1} KB", meta.len() as f64 / 1024.),
                15.,
                ui::MUTED,
            );
        }
    }
    if node.display == Display::None || canvas.size().min_element() <= 0. {
        return;
    }
    if let Some(image) = images.get(&picture.image) {
        // 先按物理像素限制放大，再将显示尺寸换回 UI 布局单位。
        let size = image.size().as_vec2();
        let fit = (canvas.size() / size).min_element().min(1.);
        let display = size * fit * canvas.inverse_scale_factor();
        node.width = px(display.x);
        node.height = px(display.y);
    }
}
