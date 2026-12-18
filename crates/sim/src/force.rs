use crate::{Action::*, Fact::*, Place::*, *};

pub const THROW: Rule = Rule {
    name: "throw",
    offer: |w, s, out| {
        let a = w.player_at(s);
        for i in s.held(w.player).filter(|&i| w.specs[i].mass <= 2) {
            for q in w.around(a) {
                let mut p = q;
                for _ in 0..3 {
                    if !w.free(s, p) {
                        break;
                    }
                    out.push(Throw(i, p));
                    let next = p.wrapping_add(q).wrapping_sub(a);
                    if !w.around(p).any(|k| k == next) {
                        break;
                    }
                    p = next;
                }
            }
        }
    },
    react: |t, f| {
        if let Intent(Throw(i, a)) = f {
            if t.w.specs[i].fragile {
                t.move_to(i, Gone);
                t.emit(Broken(i));
                t.emit(Noise(a, 7))
            } else {
                t.move_to(i, Tile(a));
                t.emit(Noise(a, 4))
            }
        }
    },
};

pub const BREACH: Rule = Rule {
    name: "breach",
    offer: |w, s, out| {
        let has_tool = s.held(w.player).any(|k| w.specs[k].tool);
        for p in w.around(w.player_at(s)) {
            for i in s.here(p) {
                let x = &w.specs[i];
                let b = &s.bodies[i];
                if b.down || b.active {
                    continue;
                }
                if x.brittle > 0 && (has_tool || s.hp > x.brittle) {
                    out.push(Break(i))
                }
                if x.damage > 0 && s.hp > x.damage {
                    out.push(Strike(i))
                }
            }
        }
    },
    react: |t, f| match f {
        Intent(Break(i)) => {
            if !t.state.held(t.w.player).any(|k| t.w.specs[k].tool) {
                t.hurt(t.w.specs[i].brittle)
            }
            t.open(i);
            t.emit(Broken(i));
            let at = t.state.bodies[i].at().unwrap();
            t.emit(Offense(at));
            t.emit(Noise(at, 7));
        }
        Intent(Strike(i)) => {
            t.hurt(t.w.specs[i].damage);
            let b = &mut t.state.bodies[i];
            b.down = true;
            b.target = None;
            let a = b.at().unwrap();
            t.emit(Fell(i));
            t.emit(Offense(a));
            t.emit(Noise(a, 6));
        }
        _ => {}
    },
};
