use crate::{Action::*, Fact::*, Place::*, *};
pub const LOCKS: Rule = Rule {
    name: "locks",
    offer: |w, s, out| {
        for a in w.around(w.player_at(s)) {
            for i in s.here(a) {
                let n = w.specs[i].lock;
                if n > 0 && !s.bodies[i].active && s.held(w.player).any(|k| w.specs[k].key == n) {
                    out.push(Unlock(i))
                }
            }
        }
    },
    react: |t, f| {
        if let Intent(Unlock(i)) = f {
            t.open(i)
        }
    },
};

/// A scale is a one-way latch. The source of its load is deliberately unknown.
pub const SCALES: Rule = Rule {
    name: "scales",
    offer: |_, _, _| {},
    react: |t, f| {
        let w = t.w;
        match f {
            Moved(_, _, dest) => {
                let a = match dest {
                    Tile(at) => at,
                    Held(owner) => t.state.bodies[owner].at().unwrap(),
                    Gone => return,
                };
                for (i, x) in w.specs.iter().enumerate() {
                    if x.pressure > 0
                        && !t.state.bodies[i].active
                        && t.state.bodies[i].at() == Some(a)
                    {
                        t.emit(Pressure(i, w.pressure(&t.state, a)))
                    }
                }
            }
            Pressure(i, n) if n >= w.specs[i].pressure && !t.state.bodies[i].active => {
                t.state.bodies[i].active = true;
                t.emit(Pulse(w.specs[i].channel));
            }
            _ => {}
        }
    },
};
pub const RELAYS: Rule = Rule {
    name: "relays",
    offer: |_, _, _| {},
    react: |t, f| {
        if let Pulse(n) = f {
            for (id, x) in t.w.specs.iter().enumerate() {
                if n != 0 && x.channel == n && x.pressure == 0 && !t.state.bodies[id].active {
                    t.open(id)
                }
            }
        }
    },
};
