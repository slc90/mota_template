use crate::{details, graph, sidebar, ui};
use bevy::prelude::*;
use bevy_widgetry::{scroll_area::WidgetryScrollArea, text::WidgetryText};
use viewer_event_catalog::{EventCatalog, ShowEvent};

/// 只读事件浏览，由入口在挂载前插入 EventCatalog 与 MapIndex。
pub struct EventViewPlugin;
impl Plugin for EventViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selection>()
            .add_observer(open)
            .add_systems(Last, details::stop_hidden)
            .add_systems(
                Update,
                (sidebar::refresh, details::refresh, graph::refresh)
                    .run_if(resource_changed::<Selection>),
            );
        graph::install(app);
    }
}

#[derive(Resource, Default)]
pub(super) struct Selection(pub Option<ShowEvent>);

fn open(
    event: On<ShowEvent>,
    catalog: Res<EventCatalog>,
    mut selection: ResMut<Selection>,
    mut view: ResMut<graph::View>,
) {
    if catalog
        .get(event.event().event)
        .is_some_and(|e| event.node < e.nodes.len())
    {
        selection.0 = Some(*event.event());
        view.focus = Some(event.node);
    }
}

/// 在指定父容器中构建事件视图。
pub fn mount(world: &mut World, parent: Entity) -> Result {
    let root=world.spawn_scene(bsn!{
        Name("EventBrowser") Node{width:percent(100),height:percent(100)}
        Children[
            Name("EventSidebar")
            Node{width:px(240),flex_shrink:0.,flex_direction:FlexDirection::Column,padding:UiRect::all(px(8)),row_gap:px(8)}
            BackgroundColor({ui::PANEL})
            Children[
                Text("事件") WidgetryText TextFont{font_size:bevy::text::FontSize::Px(18.)}
                Node{margin:UiRect::axes(px(10),px(6))}
                --
                @WidgetryScrollArea{
                    @children:bsn_list!{
                        Name("EventTree") template(|_|Ok(sidebar::Tree))
                        Node{width:percent(100),flex_shrink:0.,flex_direction:FlexDirection::Column,row_gap:px(4)}
                    }
                }
                Node{flex_grow:1.,min_height:px(0)}
            ]
            --
            @graph::canvas()
            --
            Name("EventInspector")
            Node{width:px(320),flex_shrink:0.,flex_direction:FlexDirection::Column,padding:UiRect::all(px(14)),row_gap:px(10)}
            BackgroundColor({ui::PANEL})
            Children[
                Text("节点详情") WidgetryText TextFont{font_size:bevy::text::FontSize::Px(18.)}
                Node{margin:UiRect::all(px(4))}
                --
                @WidgetryScrollArea{
                    @children:bsn_list!{
                        template(|_|Ok(details::Body))
                        Node{width:percent(100),flex_direction:FlexDirection::Column,row_gap:px(10),flex_shrink:0.}
                    }
                }
                Node{flex_grow:1.,min_height:px(0)}
            ]
        ]
    })?.id();
    world.entity_mut(parent).add_child(root);
    sidebar::build(world)?;
    let first = world
        .resource::<EventCatalog>()
        .groups
        .iter()
        .flat_map(|(_, ids)| ids)
        .next()
        .copied();
    if let Some(event) = first {
        world.resource_mut::<Selection>().0 = Some(ShowEvent { event, node: 0 })
    }
    Ok(())
}
