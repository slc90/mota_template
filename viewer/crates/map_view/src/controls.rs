use crate::{
    camera::View,
    icons::{Icon, icon},
};
use bevy::{prelude::*, text::FontSize, ui_widgets::Activate};
use bevy_widgetry::{button::WidgetryButton, text::WidgetryText};

#[derive(Component)]
pub(super) struct Percentage;

#[derive(Component, Clone, Copy)]
enum Action {
    ZoomOut,
    ActualSize,
    ZoomIn,
    Center,
}

pub(super) fn toolbar() -> impl Scene {
    bsn! {
        Name("MapControls")
        Node { position_type: PositionType::Absolute, right: px(16), bottom: px(16),
            column_gap: px(4), padding: UiRect::all(px(5)), border_radius: BorderRadius::all(px(10)) }
        BackgroundColor(Color::srgb_u8(28, 33, 44))
        Children [
            @button(Action::ZoomOut) --
            @button(Action::ActualSize) --
            @button(Action::ZoomIn) --
            @button(Action::Center)
        ]
    }
}

fn button(action: Action) -> impl Scene {
    let (name, symbol) = match action {
        Action::ZoomOut => ("缩小", Some(Icon::ZoomOut)),
        Action::ActualSize => ("恢复原比例", None),
        Action::ZoomIn => ("放大", Some(Icon::ZoomIn)),
        Action::Center => ("居中", Some(Icon::Center)),
    };
    let width = if symbol.is_some() { 34.0 } else { 64.0 };
    let content: Box<dyn SceneList> = match symbol {
        Some(id) => Box::new(bsn_list! { @icon(id) }),
        None => Box::new(bsn_list! {
            Text("100%") WidgetryText TextFont {font_size: FontSize::Px(15.)}
            template(|_| Ok(Percentage)) Pickable::IGNORE
        }),
    };
    bsn! {
        @WidgetryButton { @children: {Some(content)} }
        Name(name) template(move |_| Ok(action))
        Node {width: px(width), height: px(34), padding: UiRect::ZERO}
        on(activate)
    }
}

fn activate(event: On<Activate>, actions: Query<&Action>, mut view: ResMut<View>) {
    let Ok(action) = actions.get(event.entity) else {
        return;
    };
    match action {
        Action::ZoomOut => view.zoom_by(-1., Vec2::ZERO),
        Action::ZoomIn => view.zoom_by(1., Vec2::ZERO),
        Action::ActualSize => view.zoom = 1.,
        Action::Center => view.reset(),
    }
}

pub(super) fn sync_label(view: Res<View>, mut label: Single<&mut Text, With<Percentage>>) {
    if view.is_changed() {
        label.0 = format!("{:.0}%", view.zoom * 100.);
    }
}
