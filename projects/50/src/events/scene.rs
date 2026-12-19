//! A presentation-only timeline between two inputs. Logical actions finish
//! immediately. To paint an earlier frame, undo the few visible edits after
//! that instant, then draw transient sprites. No State is retained by a clip.
use super::{delta, list, num, stride, text};
use crate::{
    model::{Data, State},
    visual::{MAP_X, MAP_Y, Visual},
};
use mota::paint::Art;
use serde_json::Value;
use std::sync::Arc;

type Point = (i32, i32);

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Scene {
    cursor: u32,
    end: u32,
    clips: Option<Arc<Vec<Clip>>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Clip {
    start: u32,
    end: u32,
    effect: Effect,
}

#[derive(Clone, Debug, PartialEq)]
struct Hero {
    floor: usize,
    pos: Point,
    dir: String,
    stats: [i64; 4],
    weapon: Value,
    shield: Value,
}

#[derive(Clone, Debug, PartialEq)]
enum Effect {
    Tile(usize, Point, u16, Layer),
    Hero(Box<Hero>),
    Sound(String),
    Slide(u16, Vec<Point>),
    Fade(Point, u16, bool),
    Door(Point, u16, bool),
    Strike(Point),
    Spin(Point),
    Curtain(bool),
    Lift(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Back,
    Map,
    Front,
}

impl Scene {
    pub(crate) fn duration(&self) -> f32 {
        self.end as f32 / 1000.
    }
    pub(super) fn now(&self) -> u32 {
        self.cursor
    }
    pub(super) fn sleep(&mut self, ms: u32) {
        self.cursor += ms;
        self.end = self.end.max(self.cursor);
    }
    pub(super) fn wait(&mut self) {
        self.cursor = self.end;
    }

    fn clips(&self) -> &[Clip] {
        self.clips.as_deref().map_or(&[], Vec::as_slice)
    }

    fn put(&mut self, start: u32, ms: u32, effect: Effect) {
        let end = start + ms;
        self.end = self.end.max(end);
        Arc::make_mut(self.clips.get_or_insert_with(Arc::default)).push(Clip {
            start,
            end,
            effect,
        });
    }

    // Async effects move the end marker only. All coordinates in a single
    // action use the same start, even when that action is blocking.
    fn finish(&mut self, a: &Value) {
        if a["async"] != true
            && let Some(last) = self.clips().last()
        {
            self.cursor = self.cursor.max(last.end);
        }
    }

    pub(super) fn sound(&mut self, name: &str) {
        self.put(self.cursor, 0, Effect::Sound(name.into()));
    }

    /// The first frame uses a negative `from` to include sounds at zero.
    pub(crate) fn cue(&self, from: f32, to: f32) -> Option<String> {
        self.clips().iter().rev().find_map(|clip| {
            let t = clip.start as f32 / 1000.;
            if let Effect::Sound(name) = &clip.effect
                && t > from
                && t <= to
            {
                Some(name.clone())
            } else {
                None
            }
        })
    }

    pub(super) fn lift(&mut self, floor: usize) {
        self.put(self.cursor, 80, Effect::Lift(floor));
    }

    // Rewind in reverse script order: several consecutive arrivals and fights
    // can share the same target cell on 40F.
    pub(super) fn rewind(&self, s: &mut State, ms: u32) -> f32 {
        let mut darkness = if s.has("__curtain__") { 1. } else { 0. };
        for clip in self.clips().iter().rev() {
            if ms < clip.start {
                match &clip.effect {
                    Effect::Tile(f, (x, y), n, layer) => match layer {
                        Layer::Map => s.set_tile(*f, *x, *y, *n),
                        Layer::Back => s.set_bg(*f, *x, *y, *n),
                        Layer::Front => s.set_fg(*f, *x, *y, *n),
                    },
                    Effect::Hero(h) => {
                        s.f = h.floor;
                        (s.x, s.y) = h.pos;
                        s.dir.clone_from(&h.dir);
                        [s.hp, s.atk, s.def, s.money] = h.stats;
                        s.set_flag("nowWeapon", h.weapon.clone());
                        s.set_flag("nowShield", h.shield.clone());
                    }
                    Effect::Curtain(close) => darkness = if *close { 0. } else { 1. },
                    _ => (),
                }
            } else if ms < clip.end {
                match clip.effect {
                    Effect::Curtain(close) => {
                        let p = clip.progress(ms);
                        darkness = if close { p } else { 1. - p };
                    }
                    Effect::Lift(f) => s.f = f,
                    Effect::Door((x, y), ..) | Effect::Fade((x, y), _, true) => {
                        s.set_tile(s.f, x, y, 0)
                    }
                    _ => (),
                }
            }
        }
        darkness
    }

    pub(crate) fn draw(
        &self,
        a: &mut Art,
        v: &Visual,
        s: &State,
        d: &Data,
        tick: usize,
        elapsed: f32,
    ) {
        let ms = (elapsed * 1000.).round() as u32;
        let mut frame = s.clone();
        let darkness = self.rewind(&mut frame, ms);
        v.game(a, &frame, d, tick, (0, 0));
        for clip in self.clips().iter().filter(|c| c.start <= ms && ms < c.end) {
            let p = clip.progress(ms);
            match &clip.effect {
                Effect::Slide(n, path) => {
                    let q = p * (path.len() - 1) as f32;
                    let i = (q as usize).min(path.len() - 2);
                    let (x, y) = pixel(path[i]);
                    let (tx, ty) = pixel(path[i + 1]);
                    let lerp =
                        |a: i32, b: i32| a + ((b - a) as f32 * (q - i as f32)).round() as i32;
                    v.icon(a, d, d.id(*n), lerp(x, tx), lerp(y, ty), 32, tick);
                }
                Effect::Fade(pos, n, show) => {
                    let (x, y) = pixel(*pos);
                    let alpha = if *show { p } else { 1. - p };
                    fade(a, x, y, alpha, |a| v.icon(a, d, d.id(*n), x, y, 32, tick));
                }
                Effect::Door(pos, n, open) => {
                    let (x, y) = pixel(*pos);
                    let index = (4. * p) as i32;
                    let id = match d.id(*n) {
                        "unbreakableWall" => "yellowWall",
                        "fakeWall" | "fakeWall2" if !s.has("额外功能开关") => "yellowWall",
                        id => id,
                    };
                    v.door_frame(a, d, id, x, y, if *open { index } else { 3 - index });
                }
                Effect::Strike(pos) => {
                    let (x, y) = pixel(*pos);
                    v.strike(a, x, y);
                }
                Effect::Spin(pos) => {
                    let (x, y) = pixel(*pos);
                    for i in 0..4 {
                        let angle = std::f32::consts::PI * (p + i as f32 * 0.5);
                        let dx = (angle.sin() * 8.).round() as i32;
                        let dy = (angle.cos() * 8.).round() as i32;
                        v.spark(a, x + 8 + dx, y + 8 - dy, angle);
                    }
                }
                _ => (),
            }
        }
        if darkness > 0. {
            a.shade(
                [MAP_X, MAP_Y, 352, 352],
                0,
                (255. * darkness).round() as u32,
            );
        }
    }
}

impl Clip {
    fn progress(&self, ms: u32) -> f32 {
        (ms - self.start) as f32 / (self.end - self.start) as f32
    }
}

fn pixel((x, y): Point) -> Point {
    (MAP_X + (x - 1) * 32, MAP_Y + (y - 1) * 32)
}

// The renderer already handles transparent pixels. Blend only the affected
// square back into the captured background rather than copying a second frame.
fn fade(a: &mut Art, x: i32, y: i32, p: f32, draw: impl FnOnce(&mut Art)) {
    let (w, h) = a.dimensions();
    if x < 0 || y < 0 || x + 32 > w || y + 32 > h {
        return;
    }
    let row = |dy: usize| {
        let start = ((y as usize + dy) * w as usize + x as usize) * 4;
        start..start + 128
    };
    let mut before = [[0u8; 128]; 32];
    for (i, b) in before.iter_mut().enumerate() {
        b.copy_from_slice(&a.pixels[row(i)]);
    }
    draw(a);
    let alpha = (255. * p).round() as u16;
    for (i, b) in before.iter().enumerate() {
        for (dst, src) in a.pixels[row(i)].iter_mut().zip(b) {
            *dst = ((u16::from(*dst) * alpha + u16::from(*src) * (255 - alpha)) / 255) as u8;
        }
    }
}

pub(super) fn save_hero(s: &mut State, delay: u32) {
    let hero = Hero {
        floor: s.f,
        pos: s.pos(),
        dir: s.dir.clone(),
        stats: [s.hp, s.atk, s.def, s.money],
        weapon: s.flag("nowWeapon").clone(),
        shield: s.flag("nowShield").clone(),
    };
    let scene = &mut s.script.scene;
    scene.put(scene.cursor + delay, 0, Effect::Hero(Box::new(hero)));
}

pub(super) fn curtain(s: &mut State, a: &Value) {
    let close = a["color"].is_array();
    s.set_flag(
        "__curtain__",
        if close {
            Value::Bool(true)
        } else {
            Value::Null
        },
    );
    let scene = &mut s.script.scene;
    scene.put(scene.cursor, num(&a["time"]) as u32, Effect::Curtain(close));
    scene.finish(a);
}

pub(super) fn spin(s: &mut State) {
    let pos = s.pos();
    let scene = &mut s.script.scene;
    scene.put(scene.cursor, 500, Effect::Spin(pos));
}

pub(super) fn flash(s: &mut State, pos: Point) {
    let scene = &mut s.script.scene;
    scene.put(scene.cursor, 100, Effect::Strike(pos));
}

pub(super) fn strike(s: &mut State, pos: Point, remove: bool) {
    save_hero(s, 100);
    if remove {
        let old = s.tile(s.f, pos.0, pos.1);
        let scene = &mut s.script.scene;
        scene.put(
            scene.cursor + 100,
            0,
            Effect::Tile(s.f, pos, old, Layer::Map),
        );
    }
    flash(s, pos);
    s.script.scene.sound("attack");
    s.script.scene.sleep(100);
}

pub(super) fn travel(s: &mut State, a: &Value, from: Point, n: u16) -> Point {
    let mut path = vec![from];
    let (mut x, mut y) = from;
    for step in list(&a["steps"]) {
        let (dir, count) = stride(step);
        let (dx, dy) = match dir {
            "leftup" => (-1, -1),
            "rightup" => (1, -1),
            "leftdown" => (-1, 1),
            "rightdown" => (1, 1),
            other => delta(other),
        };
        for _ in 0..count {
            x += dx;
            y += dy;
            path.push((x, y));
        }
    }
    let step = a["time"].as_u64().unwrap_or(500) as u32;
    let travel = step * (path.len() - 1) as u32;
    let fade_in = num(&a["fadeInTime"]) as u32;
    let old = s.tile(s.f, x, y);
    let scene = &mut s.script.scene;
    let t = scene.cursor;
    if a["type"] == "move" {
        scene.put(t, 0, Effect::Tile(s.f, from, n, Layer::Map));
    }
    if fade_in > 0 {
        scene.put(t, fade_in, Effect::Fade(from, n, true));
    }
    scene.put(t + fade_in, travel, Effect::Slide(n, path));
    let end = t + fade_in + travel;
    if a["keep"] == true {
        scene.put(end, 0, Effect::Tile(s.f, (x, y), old, Layer::Map));
    } else {
        // The original fades by 0.06 every 1/16 of a step after arriving.
        scene.put(end, step * 17 / 16, Effect::Fade((x, y), n, false));
    }
    scene.finish(a);
    (x, y)
}

pub(super) fn tile(s: &mut State, d: &Data, a: &Value, start: u32, pos: Point, old: u16) {
    let (x, y) = pos;
    let (layer, new) = match text(&a["name"]) {
        "bg" => (Layer::Back, s.bg(s.f, x, y)),
        "fg" => (Layer::Front, s.fg(s.f, x, y)),
        _ => (Layer::Map, s.tile(s.f, x, y)),
    };
    let kind = text(&a["type"]);
    let scene = &mut s.script.scene;
    if new != old {
        scene.put(start, 0, Effect::Tile(s.f, pos, old, layer));
    }
    let n = if new == 0 { old } else { new };
    if n == 0 {
        return;
    }
    if matches!(kind, "openDoor" | "closeDoor") {
        let ms = num(&d.maps[n.to_string()]["doorInfo"]["time"]) as u32;
        scene.put(start, 0, Effect::Sound(s.cue.clone()));
        scene.put(start, ms, Effect::Door(pos, n, kind == "openDoor"));
    } else if let Some(ms) = a["time"].as_u64().filter(|t| *t > 0) {
        scene.put(start, ms as u32, Effect::Fade(pos, n, new != 0));
    } else {
        return;
    }
    scene.finish(a);
}
