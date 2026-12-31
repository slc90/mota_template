use super::{BookSelection, BookTab, Journal, PER_PAGE, body};
use crate::{
    list::{column, label},
    view::{FOCUS_COLOR, RightPanel},
};
use bevy::prelude::*;
use bevy_widgetry::theme::WidgetryTheme;
use player_lifecycle::{GameMenuChoice, Screen};

pub(crate) fn show(
    mut c: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<RightPanel>>,
    book: Option<Res<Journal>>,
) -> Result {
    if !screen.is_changed() && !theme.is_changed() {
        return Ok(());
    }
    let (pos, active) = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::DialogueBook)) => (BookSelection::default(), false),
        Screen::DialogueBook(pos) => (pos, true),
        _ => return Ok(()),
    };
    let Some(book) = book else { return Ok(()) };
    let root = panel.single()?;
    c.entity(root).despawn_children();
    let normal = theme.list_view.container.normal;
    let text = normal.foreground;
    let tabs = c
        .spawn((
            ChildOf(root),
            Node {
                height: px(72),
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(2)),
                ..default()
            },
            BorderColor::all(normal.border),
        ))
        .id();
    for (tab, name) in [(BookTab::Talks, "对话记录"), (BookTab::Clues, "重要线索")] {
        let color = if tab == pos.tab { FOCUS_COLOR } else { text };
        c.spawn((
            ChildOf(tabs),
            Node {
                padding: UiRect::axes(px(32), px(14)),
                border: UiRect::bottom(px(3)),
                ..default()
            },
            BorderColor::all(if tab == pos.tab { color } else { Color::NONE }),
            children![label(name, 26., color)],
        ));
    }
    let content = c
        .spawn((
            ChildOf(root),
            Node {
                flex_grow: 1.,
                min_height: px(0),
                ..default()
            },
        ))
        .id();
    let list = column(&mut c, content, 370., "目录", &theme);
    let count = match pos.tab {
        BookTab::Talks => book.talks.len(),
        BookTab::Clues => book.clues.len(),
    };
    if count == 0 {
        let empty = match pos.tab {
            BookTab::Talks => "暂无对话记录",
            BookTab::Clues => "尚未获得线索",
        };
        c.spawn((
            ChildOf(content),
            Node {
                margin: UiRect::all(Val::Auto),
                ..default()
            },
            label(empty, 26., text),
        ));
        return Ok(());
    }
    let title = |i: usize| match pos.tab {
        BookTab::Talks => book.talks[count - 1 - i].title.as_str(),
        BookTab::Clues => book.clues[count - 1 - i].title.as_str(),
    };
    let first = (pos.entry / 8) * 8;
    for i in first..count.min(first + 8) {
        let selected = pos.entry == i;
        let style = if selected {
            theme.list_view.item.selected
        } else {
            theme.list_view.item.normal
        };
        let focused = selected && active && pos.line.is_none();
        let item = c
            .spawn((
                ChildOf(list),
                Node {
                    height: px(92),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(5),
                    padding: UiRect::horizontal(px(22)),
                    border: UiRect::left(px(4)),
                    ..default()
                },
                BackgroundColor(style.background),
                BorderColor::all(if focused { FOCUS_COLOR } else { Color::NONE }),
            ))
            .id();
        c.spawn((
            ChildOf(item),
            label(
                title(i),
                24.,
                if focused {
                    FOCUS_COLOR
                } else {
                    style.foreground
                },
            ),
        ));
        if pos.tab == BookTab::Talks {
            let talk = &book.talks[count - 1 - i];
            let mut names = vec![];
            for speaker in talk.lines.iter().filter_map(|l| l.speaker) {
                let name = speaker.profile().name;
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            if names.is_empty() {
                names.push("旁白");
            }
            c.spawn((
                ChildOf(item),
                label(
                    format!("{} · {}", talk.floor, names.join("、")),
                    18.,
                    style.foreground.with_alpha(0.74),
                ),
            ));
        }
    }
    let detail = column(&mut c, content, 0., title(pos.entry), &theme);
    let parts = body(&book, pos);
    for (i, part) in parts
        .iter()
        .skip(pos.page * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
    {
        let chosen = pos.line == Some(i);
        let line = c
            .spawn((
                ChildOf(detail),
                Node {
                    padding: UiRect::axes(px(25), px(14)),
                    row_gap: px(6),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::left(px(4)),
                    ..default()
                },
                BorderColor::all(if chosen { FOCUS_COLOR } else { Color::NONE }),
                BackgroundColor(if chosen {
                    theme.list_view.item.selected.background
                } else {
                    Color::NONE
                }),
            ))
            .id();
        if let Some(entry) = part.line {
            let head = c
                .spawn((
                    ChildOf(line),
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        ..default()
                    },
                ))
                .id();
            let (name, color) = entry
                .speaker
                .map_or(("旁白", text.with_alpha(0.68)), |who| {
                    let profile = who.profile();
                    let [r, g, b] = profile.ink;
                    (profile.name, Color::srgb_u8(r, g, b))
                });
            c.spawn((ChildOf(head), label(name, 21., color)));
            if entry.voice.is_some() {
                speaker(&mut c, head, color);
            }
        }
        c.spawn((ChildOf(line), label(&part.text, 24., text)));
        if part.last
            && let Some(answer) = part.line.and_then(|l| l.answer)
        {
            c.spawn((
                ChildOf(line),
                label(format!("选择  {}", answer.text()), 22., FOCUS_COLOR),
            ));
        }
    }
    if pos.tab == BookTab::Clues {
        let clue = &book.clues[count - 1 - pos.entry];
        c.spawn((
            ChildOf(detail),
            Node {
                margin: UiRect::all(px(26)),
                ..default()
            },
            label(format!("来自「{}」", clue.source), 21., FOCUS_COLOR),
        ));
    }
    let pages = parts.len().div_ceil(PER_PAGE);
    let footer = c
        .spawn((
            ChildOf(detail),
            Node {
                margin: UiRect::top(Val::Auto),
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(px(24)),
                ..default()
            },
        ))
        .id();
    let hint = match (pos.tab, pos.line) {
        (_, _) if !active => "Enter 浏览",
        (BookTab::Clues, _) => "← → 切换标签    ↑ ↓ 选择线索",
        (_, Some(_)) => "↑ ↓ 选择台词    Enter 回听    Esc 返回目录",
        _ => "← → 切换标签    ↑ ↓ 选择对话    Enter 进入正文",
    };
    c.spawn((ChildOf(footer), label(hint, 18., text.with_alpha(0.8))));
    if pages > 1 {
        c.spawn((
            ChildOf(footer),
            label(
                format!("PageUp / PageDown     {} / {pages}", pos.page + 1),
                18.,
                FOCUS_COLOR,
            ),
        ));
    }
    Ok(())
}

// 用短竖条绘制喇叭和声波，避免依赖字体是否包含彩色表情。
fn speaker(c: &mut Commands, parent: Entity, color: Color) {
    let icon = c
        .spawn((
            ChildOf(parent),
            Name::new("语音"),
            Node {
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    for (width, height, gap) in [
        (5, 8, 0),
        (2, 11, 0),
        (2, 14, 0),
        (2, 18, 0),
        (2, 7, 3),
        (2, 13, 3),
    ] {
        c.spawn((
            ChildOf(icon),
            Node {
                width: px(width),
                height: px(height),
                margin: UiRect::left(px(gap)),
                ..default()
            },
            BackgroundColor(color),
        ));
    }
}
