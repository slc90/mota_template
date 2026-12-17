//! Optional pressure plates and latching switches. State is on the room objects.
use crate::{rules::*, world::*};
use bevy::prelude::App;
pub fn mechanisms<S: State>(app: &mut App) {
    app.world_mut().resource_mut::<Rules<S>>().after(
        RuleInfo::new(
            "latch",
            "机关",
            "开关触碰或推入压板",
            "激活标记并解除本图屏障；不可重复发奖",
            &[],
        ),
        latch,
    );
}
fn latch<S>(_: &Project, r: &mut Run, _: &mut S, f: &Fact) -> Result<(), String> {
    let room = &mut r.rooms[r.floor];
    match *f {
        Fact::Interact { tile: 9, at } => room.objects[at] = 46,
        Fact::Pushed { to } if room.ground[to] == 8 => {
            room.ground[to] = 46;
            room.objects[to] = 0;
        }
        Fact::Pushed { .. } => {
            r.log("推动了一格");
            return Ok(());
        }
        _ => return Ok(()),
    }
    for tile in &mut room.objects {
        if *tile == 45 {
            *tile = 0;
        }
    }
    r.log("机关已激活 · 本层屏障已解除");
    Ok(())
}
