use bevy::{prelude::*, text::FontSize, ui_widgets::ValueChange};
use bevy_widgetry::{
    segmented::{WidgetrySegmented, WidgetrySegmentedHeadless, WidgetrySegmentedOption},
    text::WidgetryText,
};
use viewer_event_catalog::{ShowEvent, ShowObject};

#[derive(Resource, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Maps,
    Events,
}

#[derive(Component)]
struct Tabs;

#[derive(Resource)]
struct Panels {
    maps: Entity,
    events: Entity,
}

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
    let options = ["地图查看", "事件查看"].map(|label| {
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
            Node {width: px(216), height: px(34)}
            Children [{Vec::from(options)}]
        ]
    })?.id();
    let mut panel = |display| {
        world
            .spawn(Node {
                display,
                width: percent(100),
                flex_grow: 1.,
                flex_basis: px(0),
                min_height: px(0),
                min_width: px(0),
                ..default()
            })
            .id()
    };
    let maps = panel(Display::Flex);
    let events = panel(Display::None);
    world.entity_mut(content).add_children(&[bar, maps, events]);
    world.insert_resource(Panels { maps, events });
    viewer_map_view::mount(world, maps)?;
    viewer_event_view::mount(world, events)
}

fn change(event: On<ValueChange<usize>>, mut page: ResMut<Page>) {
    page.set_if_neq(if event.value == 0 {
        Page::Maps
    } else {
        Page::Events
    });
}

// 只切换可见性，保留各页的选择、展开状态和视口。
fn show(
    page: Res<Page>,
    panels: Res<Panels>,
    tabs: Single<Entity, With<Tabs>>,
    mut nodes: Query<&mut Node>,
    mut commands: Commands,
) -> Result {
    let events = *page == Page::Events;
    WidgetrySegmentedHeadless::set_selected(&mut commands, *tabs, usize::from(events));
    for (id, visible) in [(panels.maps, !events), (panels.events, events)] {
        nodes.get_mut(id)?.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
    }
    Ok(())
}
