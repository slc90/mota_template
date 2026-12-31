use mota_event::{EventTarget, Flow};
use mota_interaction::{Interact, Source};
use mota_maps::roles::*;
use mota_travel::Travel;

/// 每对楼梯只登记一次。两端都成为 Viewer 可追踪的事件来源和目标。
pub(super) fn connect(f: &mut Flow<Interact>) {
    passage(f, TowerExit, TowerEntry);
    passage(f, PassageExit, PassageEntry);
    passage(f, VaultExit, VaultEntry);
}

fn passage<A: EventTarget + Clone, B: EventTarget + Clone>(f: &mut Flow<Interact>, a: A, b: B) {
    f.when(format!("勇士走到{a}"), Source(a.clone()), |f| {
        f.act(Travel(b.clone()))
    });
    f.when(format!("勇士走到{b}"), Source(b), |f| f.act(Travel(a)));
}
