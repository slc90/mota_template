use super::objects::Object;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::button::WidgetryButton;
use bevy_widgetry::{
    collapsible::{WidgetryCollapsible, WidgetryCollapsibleColorOverrides},
    text::WidgetryText,
};
use viewer_event_catalog::ShowEvent;

pub(super) fn field(label: &'static str, value: String) -> impl Scene {
    bsn! {
        Node {justify_content: JustifyContent::SpaceBetween, column_gap: px(12),
            padding: UiRect::axes(px(10), px(6)), flex_shrink: 0.}
        Children [
            Text(label) WidgetryText TextFont {font_size: FontSize::Px(15.)}
            TextColor(Color::srgb_u8(165, 181, 205)) Node {flex_shrink: 0.}
            --
            Text(value) WidgetryText TextFont {font_size: FontSize::Px(15.)}
        ]
    }
}

pub(super) fn object(item: Object, expanded: bool) -> Box<dyn Scene> {
    if item.fields.is_empty() && item.links.is_empty() {
        return Box::new(bsn! {
            Name({format!("ObjectDetails({})", item.entity)})
            Text({item.name}) WidgetryText TextFont {font_size: FontSize::Px(16.)}
            Node {margin: UiRect::axes(px(12), px(10)), flex_shrink: 0.}
        });
    }
    let mut fields: Vec<Box<dyn Scene>> = Vec::new();
    for (link, title) in item.links {
        let role = if link.node == 0 {
            "触发"
        } else {
            "受影响"
        };
        let label = format!("{role} · {title}");
        fields.push(Box::new(bsn! {
            @WidgetryButton { @children: bsn_list! {
                Text(label) WidgetryText TextFont {font_size: FontSize::Px(15.)} Pickable::IGNORE
            }}
            Node {min_height: px(34), margin: UiRect::axes(px(6), px(3))}
            template(move |_| Ok(link)) on(open)
        }));
    }
    for (key, value) in item.fields {
        fields.push(Box::new(field(key, value)));
    }
    let header: Option<Box<dyn Scene>> = Some(Box::new(bsn! {
        Node {width: percent(100), align_items: AlignItems::Center}
        on(toggle)
        Children [
            Text({item.name}) WidgetryText TextFont {font_size: FontSize::Px(16.)} Pickable::IGNORE
        ]
    }));
    let children: Option<Box<dyn SceneList>> = Some(Box::new(fields));
    let colors = WidgetryCollapsibleColorOverrides {
        header_background: Some(Color::srgb_u8(43, 51, 67)),
        content_background: Some(Color::srgb_u8(23, 28, 38)),
        border: Some(Color::srgb_u8(54, 64, 82)),
        separator: Some(Color::srgb_u8(54, 64, 82)),
        ..default()
    };
    Box::new(bsn! {
        @WidgetryCollapsible { @expanded: expanded, @header: header, @children: children, @colors: colors }
        Name({format!("ObjectDetails({})", item.entity)})
    })
}

fn open(
    event: On<bevy::ui_widgets::Activate>,
    links: Query<&ShowEvent>,
    mut commands: Commands,
) -> Result {
    commands.trigger(*links.get(event.entity)?);
    Ok(())
}

fn toggle(
    event: On<PointerClick>,
    parents: Query<&ChildOf>,
    cards: Query<(), With<WidgetryCollapsible>>,
    mut commands: Commands,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    if let Some(card) = parents
        .iter_ancestors(event.entity)
        .find(|&id| cards.contains(id))
    {
        commands.queue(move |world: &mut World| -> Result {
            let expanded =
                WidgetryCollapsible::expanded(world, card).map_err(|e| e.into_bevy_error())?;
            WidgetryCollapsible::set_expanded_in_world(world, card, !expanded)
                .map_err(|e| e.into_bevy_error())?;
            Ok(())
        });
    }
}
