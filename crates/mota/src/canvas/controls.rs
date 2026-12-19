use super::{Art, Desktop, viewport};
use bevy::{prelude::*, window::FileDragAndDrop};

fn pointer(w: &Window, dimensions: (i32, i32), pixel_perfect: bool) -> (i32, i32) {
    let Some(cursor) = w.cursor_position() else {
        return (-1, -1);
    };
    let view = viewport(w.size(), dimensions, pixel_perfect);
    let p = (cursor - view.origin) / view.scale;
    (p.x.floor() as i32, p.y.floor() as i32)
}

#[derive(Default)]
pub(super) struct Gesture {
    dragging: bool,
    repeat: Option<(KeyCode, &'static str, f64)>,
}

impl Gesture {
    fn keyboard(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        now: f64,
        shortcut: impl Fn(KeyCode) -> Option<&'static str>,
    ) -> Option<&'static str> {
        use KeyCode::*;
        if let Some(cmd) = keys.get_just_pressed().copied().find_map(shortcut) {
            self.repeat = None;
            return Some(cmd);
        }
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
    let point = pointer(&w, art.dimensions(), game.pixel_perfect());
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
    if let Some(cmd) = gesture.keyboard(&keys, time.elapsed_secs_f64(), |code| game.key(code)) {
        game.input(cmd);
        art.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_pixels_and_picking_share_the_same_origin() {
        let mut window = Window::default();
        window.resolution.set_physical_resolution(1301, 901);
        let dims = (640, 422);
        let view = viewport(window.size(), dims, true);
        assert_eq!(view.scale, 2.);
        assert_eq!(view.translation, Vec3::new(-0.5, 0.5, 0.));
        for (x, y, expected) in [
            (9., 27., (-1, -1)),
            (10., 28., (0, 0)),
            (11., 29., (0, 0)),
            (650., 450., (320, 211)),
            (1289., 871., (639, 421)),
            (1290., 872., (640, 422)),
        ] {
            window.set_cursor_position(Some(Vec2::new(x, y)));
            assert_eq!(pointer(&window, dims, true), expected);
        }
        window.resolution.set_physical_resolution(320, 231);
        window.set_cursor_position(Some(Vec2::new(160., 115.5)));
        assert_eq!(pointer(&window, dims, true), (320, 211));
        let legacy = viewport(Vec2::new(1920., 1200.), (1280, 800), false);
        assert_eq!(legacy.scale, 1.5);
        assert_eq!(legacy.origin, Vec2::ZERO);
    }

    #[test]
    fn custom_shortcuts_override_without_repeating() {
        let mut gesture = Gesture::default();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        assert_eq!(gesture.keyboard(&keys, 0., |_| None), Some("up"));
        keys.clear();
        assert_eq!(gesture.keyboard(&keys, 0.4, |_| None), Some("up"));
        keys.press(KeyCode::KeyS);
        let shortcut = |key| (key == KeyCode::KeyS).then_some("save");
        assert_eq!(gesture.keyboard(&keys, 0.5, shortcut), Some("save"));
        keys.clear();
        assert_eq!(gesture.keyboard(&keys, 1., shortcut), None);
    }
}
