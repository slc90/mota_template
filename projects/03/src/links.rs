use super::story::{Local, phase};
use mota::{
    rules::{RuleInfo, Rules},
    world::*,
};
pub fn install(rules: &mut Rules<Local>) {
    rules.after(
        RuleInfo::new(
            "links",
            "联动",
            "区域条件改变",
            "依次更新对应房间对象，保护占用格与回程",
            &[],
        ),
        update,
    );
}
fn update(p: &Project, r: &mut Run, s: &mut Local, f: &Fact) -> Result<(), String> {
    // Only this project reserves cleared objective cells against pushed objects.
    if let Fact::Pushed { to } = *f
        && p.maps[r.floor].initial.tile(to) == 47
    {
        return Err("换个方向再推".into());
    }
    if let Fact::Interact { tile: 47, .. } = f {
        return Err(format!("{} · {}", p.label(47), r.hint));
    }
    if !matches!(
        f,
        Fact::Enter { .. } | Fact::Interact { tile: 44, .. } | Fact::Choice { .. }
    ) {
        return Ok(());
    }
    // A consumed shortcut is left open. Returning players can never be stranded.
    for (index, room) in r.rooms.iter_mut().enumerate() {
        let initial = &p.maps[index].initial;
        if phase(s, index) == 0 {
            for (at, marker) in initial.objects.iter().enumerate() {
                if *marker == 47 && room.objects[at] == 47 {
                    room.objects[at] = 0;
                }
            }
        }
    }
    Ok(())
}
