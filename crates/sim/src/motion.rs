use crate::{Action::*, Fact::*, Place::*, *};
pub const MOVEMENT: Rule = Rule {
    name: "movement",
    offer: |w, s, out| {
        let a = w.player_at(s);
        for id in s.here(a) {
            if w.specs[id].exit.is_some_and(|p| w.free(s, p)) {
                out.push(Cross(id))
            }
        }
        for p in w.around(a) {
            if w.free(s, p) {
                out.push(Walk(p))
            }
        }
        out.push(Wait);
    },
    react: |t, f| {
        let w = t.w;
        match f {
            Intent(Walk(p)) => t.move_to(w.player, Tile(p)),
            Intent(Cross(id)) => t.move_to(w.player, Tile(w.specs[id].exit.unwrap())),
            Moved(id, _, Tile(at)) if id == w.player => t.state.visited |= 1 << w.floor(at),
            _ => {}
        }
    },
};
fn lift(w: &World, s: &State, id: Id) -> bool {
    let x = &w.specs[id];
    (x.portable || s.bodies[id].down) && x.mass <= w.capacity - w.load(s, w.player)
}
pub const CARRY: Rule = Rule {
    name: "carry",
    offer: |w, s, out| {
        let a = w.player_at(s);
        for p in std::iter::once(a).chain(w.around(a)) {
            for id in s.here(p) {
                let x = &w.specs[id];
                if id == w.player {
                    continue;
                }
                if lift(w, s, id) || x.coins > 0 {
                    out.push(Take(id))
                }
                if x.portable && w.solid(s, id) && x.price == 0 && p != a {
                    let dst = p.wrapping_add(p).wrapping_sub(a);
                    if w.around(p).any(|b| b == dst) && w.free(s, dst) {
                        out.push(Push(id, dst))
                    }
                }
            }
            for id in s.held(w.player) {
                if w.free(s, p) || (p == a && !w.solid(s, id)) {
                    out.push(Drop(id, p))
                }
            }
        }
    },
    react: |t, f| match f {
        Intent(Take(i)) => {
            let n = t.w.specs[i].coins;
            if n > 0 {
                t.state.gold += n;
                t.emit(Spent(-n));
                t.move_to(i, Gone)
            } else {
                t.move_to(i, Held(t.w.player))
            }
        }
        Intent(Drop(i, p) | Push(i, p)) => t.move_to(i, Tile(p)),
        _ => {}
    },
};
/// Asking price is evaluated at acquire time. Subsequent transfers do not
/// manufacture new stock, and opening a lock never asks how a key was obtained.
pub const PROPERTY: Rule = Rule {
    name: "property",
    offer: |w, s, out| {
        let a = w.player_at(s);
        for p in std::iter::once(a).chain(w.around(a)) {
            for i in s.here(p) {
                let x = &w.specs[i];
                if x.price > 0 && !s.bodies[i].claimed && s.gold >= x.price && lift(w, s, i) {
                    out.push(Buy(i))
                }
            }
        }
    },
    react: |t, f| match f {
        Intent(Buy(i)) => {
            let n = t.w.specs[i].price;
            t.state.gold -= n;
            t.emit(Spent(n));
            t.state.bodies[i].claimed = true;
            t.move_to(i, Held(t.w.player));
        }
        Moved(i, Tile(at), Held(_)) if t.w.specs[i].price > 0 && !t.state.bodies[i].claimed => {
            t.state.bodies[i].claimed = true;
            t.emit(Offense(at));
        }
        _ => {}
    },
};
