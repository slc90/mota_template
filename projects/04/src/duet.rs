//! Align two real routes at a shared landing. The two snapshots are not merged:
//! the time machine must retain the distinct costs of reaching that position.
use crate::project::{History, Mission};
use mota_sim::{Action, State};

pub struct Duet {
    pub scene: usize,
    pub tape: History,
    pub stops: [usize; 2],
    pub note: String,
}

fn mark(m: &Mission, s: &State) -> String {
    let w = m.w();
    let p = w.player_at(s);
    format!("{}F {}", w.floor(p) + 1, w.grid.name(w.cell(p)))
}
fn receipt(s: &State) -> String {
    format!(
        "{}步 · {}血 · {}金 · {}",
        s.turn,
        s.hp,
        s.gold,
        if s.alarm { "警报" } else { "安静" }
    )
}
fn snapshot(t: &mut History, branch: usize, step: usize) -> State {
    t.switch(branch);
    t.seek(step);
    t.state().clone()
}
impl Duet {
    pub fn align(m: &Mission, scene: usize, a: &[Action], b: &[Action]) -> Result<Self, String> {
        let common = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        if common == a.len().min(b.len()) {
            return Err("两条记录一致或一条是另一条的前缀，请换一条。".into());
        }
        let mut tape = m.initial();
        let mut positions = [vec![], vec![]];
        for (slot, actions) in [a, b].into_iter().enumerate() {
            tape.seek(0);
            for &action in actions {
                let s = m.step(tape.state(), action)?.0;
                positions[slot].push(m.w().player_at(&s));
                tape.try_push(action, s)?;
            }
        }
        // Ignore waiting at the fork. Prefer a shared portal over the nearest
        // shared walk tile. Either route may take longer to get there.
        let mut best = None;
        for (i, x) in a.iter().enumerate().skip(common) {
            for (j, y) in b.iter().enumerate().skip(common) {
                let rank = match (x, y) {
                    (Action::Cross(_), Action::Cross(_)) => 0,
                    (Action::Walk(_), Action::Walk(_)) => 1,
                    _ => continue,
                };
                if positions[0][i] == positions[1][j] {
                    let key = (rank, i + j, i + 1, j + 1);
                    if best.is_none_or(|old| key < old) {
                        best = Some(key)
                    }
                }
            }
        }
        let (_, _, i, j) = best.unwrap_or((2, 0, a.len(), b.len()));
        let x = snapshot(&mut tape, 0, i);
        let y = snapshot(&mut tape, 1, j);
        let spot = if m.w().player_at(&x) == m.w().player_at(&y) {
            format!("同格 {}", mark(m, &x))
        } else {
            "各自终点".into()
        };
        let changes = x
            .bodies
            .iter()
            .zip(&y.bodies)
            .filter(|(a, b)| a != b)
            .count();
        let note = format!(
            "第{}步分岔 · {spot}\nA  {}\nB  {}\n有{}个物件状态不同",
            common + 1,
            receipt(&x),
            receipt(&y),
            changes
        );
        Ok(Self {
            scene,
            tape,
            stops: [i, j],
            note,
        })
    }
}
