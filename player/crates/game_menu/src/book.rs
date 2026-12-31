use bevy::prelude::*;
use mota_dialogue::{Journal, Line};
use player_audio::VoicePlayback;
use player_keyboard::KeyChange;
use player_lifecycle::{BookSelection, BookTab, GameMenuChoice, Screen};

mod view;
pub(super) use view::show;

// 页内每条发言保留姓名、两行台词和一行回答的位置。
const PER_PAGE: usize = 4;
const CHARS: usize = 64;

struct Passage<'a> {
    text: String,
    line: Option<&'a Line>,
    last: bool,
}

fn body(book: &Journal, pos: BookSelection) -> Vec<Passage<'_>> {
    let mut pieces = Vec::new();
    let mut split = |text: &str, line| {
        let letters: Vec<_> = text.chars().collect();
        let mut chunks = letters.chunks(CHARS).peekable();
        while let Some(chars) = chunks.next() {
            pieces.push(Passage {
                text: chars.iter().collect(),
                line,
                last: chunks.peek().is_none(),
            });
        }
    };
    match pos.tab {
        BookTab::Talks => {
            if let Some(talk) = book.talks.iter().rev().nth(pos.entry) {
                for line in &talk.lines {
                    split(&line.text, Some(line));
                }
            }
        }
        BookTab::Clues => {
            if let Some(clue) = book.clues.iter().rev().nth(pos.entry) {
                split(&clue.text, None);
            }
        }
    }
    pieces
}

pub(super) fn input(
    key: Res<KeyChange>,
    mut screen: ResMut<Screen>,
    book: Res<Journal>,
    mut commands: Commands,
) {
    let Screen::DialogueBook(mut pos) = key.screen else {
        return;
    };
    let count = match pos.tab {
        BookTab::Talks => book.talks.len(),
        BookTab::Clues => book.clues.len(),
    };
    let parts = body(&book, pos);
    let start = pos.page * PER_PAGE;
    let pages = parts.len().div_ceil(PER_PAGE);
    match key.key {
        KeyCode::Escape | KeyCode::KeyX => {
            if pos.line.take().is_none() {
                *screen = Screen::GameMenu(Some(GameMenuChoice::DialogueBook));
                return;
            }
            commands.trigger(VoicePlayback(None));
        }
        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
            commands.trigger(VoicePlayback(None));
            pos = BookSelection {
                tab: match pos.tab {
                    BookTab::Talks => BookTab::Clues,
                    BookTab::Clues => BookTab::Talks,
                },
                ..default()
            };
        }
        KeyCode::PageDown | KeyCode::PageUp if pages > 0 => {
            let page = if key.key == KeyCode::PageDown {
                (pos.page + 1).min(pages - 1)
            } else {
                pos.page.saturating_sub(1)
            };
            if pos.page != page {
                pos.page = page;
                pos.line = pos.line.map(|_| 0);
            }
        }
        KeyCode::ArrowUp | KeyCode::ArrowDown if count > 0 => {
            let down = key.key == KeyCode::ArrowDown;
            if let Some(line) = pos.line {
                let at = start + line;
                let next = if down {
                    (at + 1).min(parts.len() - 1)
                } else {
                    at.saturating_sub(1)
                };
                pos.page = next / PER_PAGE;
                pos.line = Some(next % PER_PAGE);
            } else {
                pos.entry = (pos.entry + if down { 1 } else { count - 1 }) % count;
                pos.page = 0;
            }
        }
        KeyCode::Enter if pos.tab == BookTab::Talks && !parts.is_empty() => {
            if let Some(i) = pos.line {
                if let Some(clip) = parts[start + i].line.and_then(|line| line.voice) {
                    commands.trigger(VoicePlayback(Some(clip)));
                }
            } else {
                pos.line = Some(0);
            }
        }
        _ => return,
    }
    screen.set_if_neq(Screen::DialogueBook(pos));
}
