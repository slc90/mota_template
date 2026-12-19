use super::*;

/// Short, non-blocking feedback for ordinary map interactions. Scripted events
/// have a separate timeline and pause the command queue until it finishes.
pub(super) struct Effect {
    x: i32,
    y: i32,
    tile: u16,
    elapsed: f32,
}

impl Effect {
    pub(super) fn for_step(h: &History, d: &Data) -> Option<Self> {
        let (before, action) = h.previous()?;
        let after = h.state();
        let (dx, dy) = crate::model::delta(action.direction()?);
        let (x, y) = (before.x + dx, before.y + dy);
        if before.f != after.f || !crate::model::inside(x, y) {
            return None;
        }
        let tile = before.tile(before.f, x, y);
        if tile == 0
            || after.tile(before.f, x, y) != 0
            || !(d.class(tile) == "enemys" || d.id(tile).ends_with("Door"))
        {
            return None;
        }
        Some(Self {
            x: MAP_X + (x - 1) * 32,
            y: MAP_Y + (y - 1) * 32,
            tile,
            elapsed: 0.,
        })
    }
    pub(super) fn draw(&self, a: &mut Art, v: &Visual, d: &Data) {
        if d.class(self.tile) == "enemys" {
            v.strike(a, self.x, self.y);
        } else {
            v.door_frame(
                a,
                d,
                d.id(self.tile),
                self.x,
                self.y,
                (self.elapsed * 30.) as i32,
            );
        }
    }
}

impl Game {
    fn remaining_steps(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.pending
            .iter()
            .filter_map(Action::direction)
            .map(crate::model::delta)
    }
    pub(super) fn route_end(&self) -> (i32, i32) {
        self.remaining_steps()
            .fold(self.h.state().pos(), |(x, y), (dx, dy)| (x + dx, y + dy))
    }

    // Original `_setAutomaticRoute_drawRoute`: 8 px strokes extending 11 px
    // on either side of the tile center and a 12 px destination square.
    pub(super) fn draw_route(&self, a: &mut Art) {
        const GRAY: u32 = 0xbfbfbf;
        let (mut x, mut y) = self.h.state().pos();
        let mut steps = self.remaining_steps().peekable();
        while let Some((dx, dy)) = steps.next() {
            x += dx;
            y += dy;
            let cx = MAP_X + x * 32 - 16;
            let cy = MAP_Y + y * 32 - 16;
            if let Some(&next) = steps.peek() {
                for (u, v) in [(-dx, -dy), next] {
                    if u == 0 {
                        a.rect([cx - 4, cy + (v * 11).min(0), 8, 11], GRAY);
                    } else {
                        a.rect([cx + (u * 11).min(0), cy - 4, 11, 8], GRAY);
                    }
                }
                a.rect([cx - 4, cy - 4, 8, 8], GRAY);
            } else {
                a.rect([cx - 6, cy - 6, 12, 12], GRAY);
            }
        }
    }

    pub(super) fn animate(&mut self, dt: f32) -> bool {
        let elapsed = if self.playing {
            dt * RATES[self.rate]
        } else {
            dt
        };
        self.animation = (self.animation - elapsed).max(0.);
        if let Some(effect) = &mut self.effect {
            effect.elapsed += elapsed;
            if effect.elapsed >= 4. / 30. {
                self.effect = None;
            }
        }
        let Some(from) = self.scene_elapsed else {
            self.toast_time = (self.toast_time - dt).max(0.);
            return false;
        };
        let scene = &self.h.state().script.scene;
        let to = from + elapsed;
        if let Some(cue) = scene.cue(from, to) {
            self.cue = cue;
        }
        self.scene_elapsed = (to < scene.duration()).then_some(to);
        true
    }
}
