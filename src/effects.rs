use crate::{
    art::*,
    board::board_position,
    game::{Game, Page},
};

// Playback is cosmetic: state changes are immediate so a new input can cut it short.
#[derive(Default)]
pub struct Feedback {
    previous: Option<(usize, usize, i32)>,
    from: (i32, i32),
    damage: i32,
    kind: &'static str,
    started: f32,
    phase: usize,
}
impl Feedback {
    pub fn advance(&mut self, g: &Game, time: f32, changed: bool) -> bool {
        if changed {
            if let Some((floor, pos, hp)) = self.previous {
                if g.page == Page::Play && !g.cue.is_empty() {
                    self.kind = g.cue;
                    self.damage = (hp - g.run.hero.hp).max(0);
                    self.started = time;
                    self.from = board_position(if floor == g.run.floor { pos } else { g.run.pos });
                    self.phase = 0;
                }
            }
            self.previous = Some((g.run.floor, g.run.pos, g.run.hero.hp));
            if g.page != Page::Play {
                self.kind = "";
            }
        }
        if self.kind.is_empty() {
            return false;
        }
        let ticks = ((time - self.started) * 25.) as usize;
        if ticks
            >= match self.kind {
                "step" => 3,
                "hit" | "key" | "pick" | "bell" => 10,
                _ => 6,
            }
        {
            self.kind = "";
            return true;
        }
        let paint = ticks != self.phase;
        self.phase = ticks;
        paint
    }
    pub fn shift(&self, x: i32, y: i32) -> (i32, i32) {
        if self.kind == "step" && ((self.from.0 - x).abs() + (self.from.1 - y).abs()) == 64 {
            let k = 3 - self.phase as i32;
            (
                x + (self.from.0 - x) * k / 4,
                y + (self.from.1 - y) * k / 4 - 3,
            )
        } else if self.kind == "deny" {
            (x + if self.phase % 2 == 0 { 4 } else { -4 }, y)
        } else {
            (x, y)
        }
    }
}

impl Art {
    pub fn flashes(&mut self, g: &Game) {
        let (x, y) = board_position(g.run.pos);
        let p = self.fx.phase as i32;
        match self.fx.kind {
            "hit" => {
                if p < 4 {
                    for n in 0..24 {
                        self.rect(
                            [x + 6 + 2 * n, y + 55 - 2 * n, (n / 5).max(2), 3],
                            if p < 2 { PAPER } else { ROSE },
                        )
                    }
                }
                let hp = self.fx.damage;
                let text = if hp == 0 {
                    "无伤".into()
                } else {
                    format!("−{hp}")
                };
                self.center(x + 33, y - 5 - p * 3, 19, INK, &text);
                self.center(
                    x + 32,
                    y - 7 - p * 3,
                    19,
                    if hp == 0 { MINT } else { ROSE },
                    &text,
                );
            }
            "pick" | "key" | "door" | "bell" => {
                for n in 0..6 {
                    let a = n as f32 * std::f32::consts::TAU / 6.;
                    self.gem(
                        x + 32 + (a.cos() * (18 + p * 2) as f32) as i32,
                        y + 28 + (a.sin() * 23.) as i32 - 2 * p,
                        3 - p / 4,
                        if n % 2 == 0 { PAPER } else { GOLD },
                    );
                }
            }
            "stairs" => self.shade([X, Y, 704, 704], 0x8b9ade, (6 - p) as u32 * 14),
            _ => {}
        }
    }
}
