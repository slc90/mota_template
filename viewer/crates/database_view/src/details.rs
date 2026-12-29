use crate::catalog::Detail;
use crate::{
    animation, pane,
    selection::{EntryRow, Selection},
};
use bevy::{prelude::*, ui::ScrollPosition};
use mota_image::{ImageInfo, LoadedImages};
use viewer_widgets as ui;

#[derive(Resource)]
pub(super) struct Panel {
    pub pane: pane::Pane,
    pub header: Entity,
}

pub(super) fn refresh(
    current: Res<Selection>,
    panel: Res<Panel>,
    entries: Query<&EntryRow>,
    mut offsets: Query<(&mut ScrollPosition, &mut pane::Offset)>,
    loaded: Res<LoadedImages>,
    images: Res<Assets<Image>>,
    mut c: Commands,
) -> Result {
    let pane = &panel.pane;
    c.entity(panel.header).despawn_children();
    c.entity(pane.body).despawn_children();
    let (mut scroll, mut offset) = offsets.get_mut(pane.viewport)?;
    *scroll = default();
    *offset = default();
    let Some(id) = current.entry else {
        return Ok(());
    };
    let entry = &entries.get(id)?.0;
    let title = ui::text(&mut c, panel.header, &entry.name, 21., ui::INK);
    c.entity(title).insert(Node {
        margin: UiRect::all(px(10)),
        flex_shrink: 0.,
        ..default()
    });
    let preview = Preview {
        header: panel.header,
        loaded: &loaded,
        images: &images,
    };
    let details = entry.details();
    for group in
        details.chunk_by(|a, b| !matches!(a, Detail::Group(..)) && !matches!(b, Detail::Group(..)))
    {
        match group {
            [Detail::Group(label, children)] => {
                block(&mut c, pane.body, Some(label), children, &preview);
            }
            fields => {
                block(&mut c, pane.body, None, fields, &preview);
            }
        }
    }
    Ok(())
}

fn block(
    c: &mut Commands,
    parent: Entity,
    label: Option<&str>,
    details: &[Detail],
    preview: &Preview,
) -> Entity {
    let card = ui::column(c, parent);
    if let Some(label) = label {
        ui::text(c, card, label, 16., ui::BLUE);
    }
    // 小图与相邻的属性并排放置，整张宽图允许换行。
    let mut fields = card;
    for detail in details {
        match detail {
            Detail::Animation { clip, describe } => {
                let Some(playback) = mota_animation::Playback::new(*clip) else {
                    ui::text(c, card, "没有可播放的帧", 15., ui::MUTED);
                    continue;
                };
                let cards = playback
                    .frames()
                    .enumerate()
                    .map(|(index, (duration, layers))| {
                        let label = format!("第 {} 帧 · {} ms", index + 1, duration.as_millis());
                        block(c, card, Some(&label), &describe(layers), preview)
                    })
                    .collect();
                animation::mount(
                    c,
                    preview.header,
                    playback,
                    cards,
                    preview.loaded,
                    preview.images,
                );
            }
            Detail::Picture(info, region) => {
                let row = c
                    .spawn((
                        ChildOf(card),
                        Node {
                            flex_shrink: 0.,
                            flex_wrap: FlexWrap::Wrap,
                            align_items: AlignItems::Center,
                            column_gap: px(20),
                            row_gap: px(8),
                            ..default()
                        },
                    ))
                    .id();
                preview.draw(c, row, *info, *region);
                fields = c
                    .spawn((
                        ChildOf(row),
                        Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(6),
                            flex_grow: 1.,
                            flex_basis: px(320),
                            min_width: px(0),
                            ..default()
                        },
                    ))
                    .id();
            }
            Detail::Field(key, value) => field(c, fields, key, value),
            Detail::Group(title, children) => {
                block(c, card, Some(title), children, preview);
                fields = card;
            }
        }
    }
    card
}

fn field(c: &mut Commands, parent: Entity, key: &str, value: &str) {
    let row = c
        .spawn((
            ChildOf(parent),
            Node {
                column_gap: px(12),
                flex_shrink: 0.,
                ..default()
            },
        ))
        .id();
    let label = ui::text(c, row, key, 15., ui::MUTED);
    c.entity(label).insert(Node {
        width: px(92),
        flex_shrink: 0.,
        ..default()
    });
    ui::text(c, row, value, 15., ui::INK);
}

struct Preview<'a> {
    header: Entity,
    loaded: &'a LoadedImages,
    images: &'a Assets<Image>,
}

impl Preview<'_> {
    fn draw(&self, c: &mut Commands, parent: Entity, info: ImageInfo, region: Option<URect>) {
        let Some((handle, image)) = self
            .loaded
            .image(info)
            .and_then(|h| Some((h, self.images.get(h)?)))
        else {
            ui::text(c, parent, "无法加载图片", 15., ui::MUTED);
            return;
        };
        let rect = region.map(|r| Rect::from_corners(r.min.as_vec2(), r.max.as_vec2()));
        let size = rect.map_or_else(|| image.size().as_vec2(), |r| r.size());
        if size.min_element() <= 0. {
            return;
        }
        let canvas = c
            .spawn((
                ChildOf(parent),
                Node {
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.,
                    width: px(size.x.max(80.) + 20.),
                    max_width: percent(100),
                    padding: UiRect::all(px(10)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(ui::PANEL),
            ))
            .id();
        c.spawn((
            ChildOf(canvas),
            ImageNode {
                image: handle.clone(),
                rect,
                ..default()
            },
            Node {
                width: px(size.x),
                max_width: percent(100),
                aspect_ratio: Some(size.x / size.y),
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
}
