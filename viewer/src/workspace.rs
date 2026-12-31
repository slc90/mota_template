use bevy::{prelude::*, text::FontSize, ui_widgets::ValueChange};
use bevy_widgetry::{
    segmented::{WidgetrySegmented, WidgetrySegmentedHeadless, WidgetrySegmentedOption},
    text::WidgetryText,
};
use viewer_event_catalog::{ShowEvent, ShowObject};

#[derive(Resource, Default, PartialEq, Eq, Clone, Copy)]
enum Page {
    #[default]
    Maps,
    Events,
    Database,
    Assets,
}

const PAGES: [(Page, &str); 4] = [
    (Page::Maps, "地图查看"),
    (Page::Events, "事件查看"),
    (Page::Database, "数据库查看"),
    (Page::Assets, "素材查看"),
];

#[derive(Component)]
struct Tabs;

#[derive(Resource)]
struct Panels([Entity; PAGES.len()]);

pub(super) fn install(app: &mut App) {
    app.init_resource::<Page>()
        .add_observer(|_: On<ShowEvent>, mut page: ResMut<Page>| {
            page.set_if_neq(Page::Events);
        })
        .add_observer(|_: On<ShowObject>, mut page: ResMut<Page>| {
            page.set_if_neq(Page::Maps);
        })
        .add_systems(Update, show.run_if(resource_changed::<Page>));
}

pub(super) fn mount(world: &mut World, content: Entity) -> Result {
    world
        .get_mut::<Node>(content)
        .ok_or("窗口缺少内容区")?
        .flex_direction = FlexDirection::Column;
    let options = PAGES.map(|(_, label)| {
        bsn! {
            @WidgetrySegmentedOption Name(label)
            Children [
                Text(label) WidgetryText TextFont {font_size: FontSize::Px(16.)} Pickable::IGNORE
            ]
        }
    });
    let bar = world.spawn_scene(bsn! {
        Name("ViewerTabs")
        Node {flex_shrink: 0., padding: UiRect::axes(px(12), px(6)), border: UiRect::bottom(px(1))}
        BackgroundColor(Color::srgb_u8(25, 30, 41))
        template(|_| Ok(BorderColor::all(Color::srgb_u8(51, 60, 78))))
        Children [
            @WidgetrySegmented { @equal_width: true }
            template(|_| Ok(Tabs)) on(change)
            Node {width: px(108 * PAGES.len() as i32), height: px(34)}
            Children [{Vec::from(options)}]
        ]
    })?.id();
    let panels = PAGES.map(|(page, _)| {
        world
            .spawn(Node {
                display: if page == Page::default() {
                    Display::Flex
                } else {
                    Display::None
                },
                width: percent(100),
                flex_grow: 1.,
                flex_basis: px(0),
                min_height: px(0),
                min_width: px(0),
                ..default()
            })
            .id()
    });
    world
        .entity_mut(content)
        .add_child(bar)
        .add_children(&panels);
    world.insert_resource(Panels(panels));
    for ((page, _), parent) in PAGES.into_iter().zip(panels) {
        match page {
            Page::Maps => viewer_map_view::mount(world, parent)?,
            Page::Events => viewer_event_view::mount(world, parent)?,
            Page::Database => viewer_database_view::mount(world, parent)?,
            Page::Assets => viewer_asset_view::mount(
                world,
                parent,
                mota_music::music(),
                mota_sounds::sounds(),
                mota_voices::voices(),
            )?,
        }
    }
    Ok(())
}

fn change(event: On<ValueChange<usize>>, mut page: ResMut<Page>) {
    if let Some(&(target, _)) = PAGES.get(event.value) {
        page.set_if_neq(target);
    }
}

// 只切换可见性，保留各页的选择、展开状态和视口。
fn show(
    page: Res<Page>,
    panels: Res<Panels>,
    tabs: Single<Entity, With<Tabs>>,
    mut nodes: Query<&mut Node>,
    mut commands: Commands,
) -> Result {
    for (index, ((target, _), id)) in PAGES.into_iter().zip(panels.0).enumerate() {
        let visible = target == *page;
        if visible {
            WidgetrySegmentedHeadless::set_selected(&mut commands, *tabs, index);
        }
        nodes.get_mut(id)?.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
    }
    Ok(())
}
