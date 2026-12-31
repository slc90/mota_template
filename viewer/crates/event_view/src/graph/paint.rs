use super::{
    layout::{LINK_GAP, LINK_PITCH, LINK_WIDTH, Layout, WIDTH, height},
    select,
};
use crate::ui;
use bevy::{picking::cursor::EntityCursor, prelude::*, window::SystemCursorIcon};
use mota_map_index::MapIndex;
use viewer_event_catalog::{Entry, EventCatalog, Kind, Node as Step, ShowEvent};

const LINE: Color = Color::srgb_u8(103, 130, 165);
const GOLD: Color = Color::srgb_u8(247, 195, 100);
const GREEN: Color = Color::srgb_u8(108, 219, 185);

fn rect(center: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(center.x - size.x * 0.5),
        top: px(center.y - size.y * 0.5),
        width: px(size.x),
        height: px(size.y),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn line(c: &mut Commands, parent: Entity, a: Vec2, b: Vec2, color: Color) {
    let d = b - a;
    if d.length() < 0.5 {
        return;
    }
    c.spawn((
        ChildOf(parent),
        rect((a + b) * 0.5, Vec2::new(d.length() + 1., 1.8)),
        BackgroundColor(color),
        UiTransform::from_rotation(Rot2::radians(d.y.atan2(d.x))),
        Pickable::IGNORE,
    ));
}

fn arrow(c: &mut Commands, parent: Entity, a: Vec2, b: Vec2, color: Color) {
    let mid = ((a.y + b.y) * 0.5).max(b.y - 32.);
    line(c, parent, a, Vec2::new(a.x, mid), color);
    line(c, parent, Vec2::new(a.x, mid), Vec2::new(b.x, mid), color);
    line(c, parent, Vec2::new(b.x, mid), b, color);
    for dx in [-5., 5.] {
        line(c, parent, b + Vec2::new(dx, -6.), b, color);
    }
}

fn caption(c: &mut Commands, parent: Entity, at: Vec2, label: &str, color: Color) {
    let base = c
        .spawn((
            ChildOf(parent),
            rect(at, Vec2::new(54., 24.)),
            Pickable::IGNORE,
            BackgroundColor(Color::srgb_u8(19, 23, 32)),
        ))
        .id();
    ui::text(c, base, label, 13., color);
}

pub(super) fn draw(
    c: &mut Commands,
    root: Entity,
    entry: &Entry,
    selected: ShowEvent,
    maps: &MapIndex,
    layout: &Layout,
    catalog: &EventCatalog,
) {
    let points = &layout.points;
    for (i, item) in entry.nodes.iter().enumerate() {
        let pos = points[i];
        for &p in &item.after {
            let source = points[p] + Vec2::Y * height(entry.nodes[p].kind) * 0.5;
            arrow(
                c,
                root,
                source,
                pos - Vec2::Y * height(item.kind) * 0.5,
                LINE,
            );
        }
        if item.kind == Kind::Check {
            let to = layout.bypass(entry, i);
            let side = layout.bypass_x[i];
            let from = pos + Vec2::X * WIDTH * 0.5;
            line(c, root, from, Vec2::new(side, pos.y), LINE);
            line(
                c,
                root,
                Vec2::new(side, pos.y),
                Vec2::new(side, to.y - 22.),
                LINE,
            );
            line(
                c,
                root,
                Vec2::new(side, to.y - 22.),
                to - Vec2::Y * 22.,
                LINE,
            );
            arrow(c, root, to - Vec2::Y * 22., to, LINE);
            caption(c, root, Vec2::new(side, pos.y + 30.), "不满足", ui::MUTED);
            caption(c, root, pos + Vec2::new(-32., 72.), "满足", GREEN);
        }
    }
    for &id in &layout.exits {
        arrow(
            c,
            root,
            points[id] + Vec2::Y * height(entry.nodes[id].kind) * 0.5,
            layout.end - Vec2::Y * 16.,
            LINE,
        );
    }
    let end = c
        .spawn((
            ChildOf(root),
            Node {
                border_radius: BorderRadius::all(px(20)),
                ..rect(layout.end, Vec2::new(92., 32.))
            },
            BackgroundColor(ui::TILE),
            Pickable::IGNORE,
        ))
        .id();
    ui::text(c, end, "结束", 14., ui::MUTED);
    for (i, item) in entry.nodes.iter().enumerate() {
        let id = ShowEvent {
            event: selected.event,
            node: i,
        };
        card(c, root, item, id, selected.node == i, points[i], maps);
        for (n, &next) in item.links.iter().enumerate() {
            let Some(dest) = catalog.get(next) else {
                continue;
            };
            let source = points[i] - Vec2::X * WIDTH * 0.5;
            let right = source + Vec2::new(-LINK_GAP, n as f32 * LINK_PITCH);
            let center = right - Vec2::X * LINK_WIDTH * 0.5;
            let joint = source - Vec2::X * LINK_GAP * 0.5;
            let corner = Vec2::new(joint.x, right.y);
            line(c, root, source, joint, ui::BLUE);
            line(c, root, joint, corner, ui::BLUE);
            line(c, root, corner, right, ui::BLUE);
            for dy in [-5., 5.] {
                line(c, root, right + Vec2::new(6., dy), right, ui::BLUE);
            }
            let button = c
                .spawn((
                    ChildOf(root),
                    Name::new("LinkedEvent"),
                    Node {
                        border_radius: BorderRadius::all(px(12)),
                        ..rect(center, Vec2::new(LINK_WIDTH, 48.))
                    },
                    BackgroundColor(ui::SELECTED),
                    EntityCursor::System(SystemCursorIcon::Pointer),
                ))
                .observe(move |e: On<PointerClick>, mut c: Commands| {
                    if e.button == PointerButton::Primary {
                        c.trigger(ShowEvent {
                            event: next,
                            node: 0,
                        });
                    }
                })
                .id();
            ui::text(c, button, format!("查看 · {}", dest.title), 15., ui::INK);
        }
    }
}

fn card(
    c: &mut Commands,
    root: Entity,
    item: &Step,
    id: ShowEvent,
    selected: bool,
    pos: Vec2,
    maps: &MapIndex,
) {
    let (kind, tint, fill) = match item.kind {
        Kind::Entry => ("事件入口", ui::BLUE, Color::srgb_u8(29, 55, 85)),
        Kind::Check => ("条件", GOLD, Color::srgb_u8(67, 51, 33)),
        Kind::Action => ("行为", GREEN, Color::srgb_u8(28, 55, 58)),
        Kind::Wait => (
            "等待",
            Color::srgb_u8(198, 172, 255),
            Color::srgb_u8(48, 43, 72),
        ),
    };
    let size = Vec2::new(WIDTH, height(item.kind));
    let edge = if selected {
        Color::WHITE
    } else {
        tint.with_alpha(0.7)
    };
    let stroke = if selected { 2. } else { 1. };
    let mut box_node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        padding: UiRect::horizontal(px(10)),
        ..rect(pos, size)
    };
    if item.kind != Kind::Check {
        box_node.border = UiRect::all(px(stroke));
        box_node.border_radius =
            BorderRadius::all(px(if item.kind == Kind::Entry { 30. } else { 9. }));
    }
    let mut entity = c.spawn((
        ChildOf(root),
        Name::new(format!("FlowNode({})", item.title)),
        id,
        box_node,
        EntityCursor::System(SystemCursorIcon::Pointer),
    ));
    if item.kind != Kind::Check {
        entity.insert((BackgroundColor(fill), BorderColor::all(edge)));
    }
    let body = entity.observe(select).id();
    if item.kind == Kind::Check {
        let diamond = c
            .spawn((
                ChildOf(body),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(0),
                    height: px(0),
                    left: percent(50),
                    top: percent(50),
                    ..default()
                },
                UiTransform::from_scale(Vec2::new(WIDTH / size.y, 1.)),
                Pickable::IGNORE,
            ))
            .id();
        c.spawn((
            ChildOf(diamond),
            Node {
                border: UiRect::all(px(stroke)),
                border_radius: BorderRadius::all(px(4)),
                ..rect(
                    Vec2::ZERO,
                    Vec2::splat(size.y * std::f32::consts::FRAC_1_SQRT_2),
                )
            },
            BackgroundColor(fill),
            BorderColor::all(edge),
            UiTransform::from_rotation(Rot2::degrees(45.)),
            Pickable::IGNORE,
        ));
    }
    let mut areas = Vec::new();
    for id in &item.objects {
        if let Some(path) = maps.path(id.map)
            && !areas.contains(&path)
        {
            areas.push(path);
        }
    }
    let label = if areas.is_empty() {
        kind.to_owned()
    } else {
        format!(
            "{} · {}",
            kind,
            areas
                .iter()
                .map(|p| p.rsplit(" / ").next().unwrap_or(p))
                .collect::<Vec<_>>()
                .join("、")
        )
    };
    let short = if item.kind == Kind::Check { 10 } else { 23 };
    let caption = item.title.lines().next().unwrap_or_default();
    let title = if caption.chars().count() > short {
        format!("{}…", caption.chars().take(short - 1).collect::<String>())
    } else {
        caption.to_owned()
    };
    ui::text(c, body, label, 13., tint);
    let text = ui::text(c, body, title, 16., ui::INK);
    c.entity(text).insert(TextLayout::justify(Justify::Center));
}
