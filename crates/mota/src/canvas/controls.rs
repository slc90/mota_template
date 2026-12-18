use super::{Art, Desktop, H, W, scale};
use bevy::{prelude::*, window::FileDragAndDrop};

fn pointer(w: &Window) -> (i32, i32) {
    let Some(cursor) = w.cursor_position() else {
        return (-1, -1);
    };
    let center = Vec2::new(w.width(), w.height()) * 0.5;
    let p = (cursor - center) / scale(w) + Vec2::new(W as f32, H as f32) * 0.5;
    (p.x.floor() as i32, p.y.floor() as i32)
}

#[derive(Default)]
pub(super) struct Gesture {
    dragging: bool,
    repeat: Option<(KeyCode, &'static str, f64)>,
}

impl Gesture {
    fn keyboard(&mut self, keys: &ButtonInput<KeyCode>, now: f64) -> Option<&'static str> {
        use KeyCode::*;
        for (key, cmd) in [
            (Escape, "back"),
            (Enter, "ok"),
            (NumpadEnter, "ok"),
            (Space, "wait"),
            (KeyU, "undo"),
            (KeyT, "time"),
            (KeyX, "book"),
            (KeyL, "log"),
            (F1, "help"),
            (PageUp, "prev"),
            (PageDown, "next"),
            (Tab, "tab"),
            (Digit1, "1"),
            (Digit2, "2"),
            (Digit3, "3"),
            (Digit4, "4"),
            (Digit5, "5"),
            (Digit6, "6"),
            (Digit7, "7"),
            (Digit8, "8"),
            (Digit9, "9"),
        ] {
            if keys.just_pressed(key) {
                self.repeat = None;
                return Some(cmd);
            }
        }
        for (key, cmd) in [
            (ArrowUp, "up"),
            (ArrowDown, "down"),
            (ArrowLeft, "left"),
            (ArrowRight, "right"),
            (KeyW, "up"),
            (KeyS, "down"),
            (KeyA, "left"),
            (KeyD, "right"),
        ] {
            if keys.just_pressed(key) {
                self.repeat = Some((key, cmd, now + 0.32));
                return Some(cmd);
            }
        }
        let (key, cmd, due) = self.repeat?;
        if !keys.pressed(key) {
            self.repeat = None;
        } else if now >= due {
            self.repeat = Some((key, cmd, now + 0.13));
            return Some(cmd);
        }
        None
    }
}

pub(super) fn read<D: Desktop>(
    w: Single<&Window>,
    mut art: ResMut<Art>,
    mut game: ResMut<D>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut files: MessageReader<FileDragAndDrop>,
    mut gesture: Local<Gesture>,
) {
    for event in files.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = event {
            game.dropped(path_buf);
            *gesture = Gesture::default();
            art.set_changed();
        }
    }
    let point = pointer(&w);
    if art.pointer != point {
        art.pointer = point;
    }
    if mouse.just_pressed(MouseButton::Right) {
        *gesture = Gesture::default();
        game.input("back");
        art.set_changed();
        return;
    }
    if mouse.just_pressed(MouseButton::Left) {
        gesture.repeat = None;
        gesture.dragging = game.scrub(point);
        if !gesture.dragging
            && let Some(cmd) = art.hit(point)
        {
            game.input(&cmd);
        }
        art.set_changed();
        return;
    }
    // A captured drag stays captured even if the cursor leaves the scrub region.
    if gesture.dragging && mouse.pressed(MouseButton::Left) {
        game.scrub(point);
        return;
    }
    gesture.dragging = false;
    if let Some(cmd) = gesture.keyboard(&keys, time.elapsed_secs_f64()) {
        game.input(cmd);
        art.set_changed();
    }
}
