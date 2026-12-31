use mota_event::{All, EventRegistry, Flow, Not};
use mota_interaction::{
    AllActive, CheckPlate, FinishInteraction, Interact, SetMechanism, Source, ToggleSwitch,
};
use mota_maps::roles::{HallSpikes, SpikeSwitch, WestGate, WestPlate};

pub(super) fn contact(f: &mut Flow<Interact>) {
    f.when(
        "勇士站上或离开一楼西侧踏板",
        Source(WestPlate),
        |f| f.act(CheckPlate),
    );
    f.when("勇士拨动一楼东侧开关", Source(SpikeSwitch), |f| {
        f.act(ToggleSwitch)
    });
}

pub(super) fn register(registry: &mut EventRegistry) -> bevy::prelude::Result {
    registry.define::<mota_interaction::PlateChanged>(&["地图机关"], |f| {
        f.when(
            "西侧踏板被勇士压住",
            All((Source(WestPlate), AllActive(WestPlate))),
            |f| {
                f.act(SetMechanism::new(WestGate, true, "升起"));
            },
        );
        f.when(
            "最后一名勇士离开西侧踏板",
            All((Source(WestPlate), Not(AllActive(WestPlate)))),
            |f| {
                f.act(SetMechanism::new(WestGate, false, "落下"));
            },
        );
        f.act(FinishInteraction);
    })?;
    registry.define::<mota_interaction::SwitchChanged>(&["地图机关"], |f| {
        f.when(
            "东侧开关已打开",
            All((Source(SpikeSwitch), AllActive(SpikeSwitch))),
            |f| {
                f.act(SetMechanism::new(HallSpikes, false, "收起"));
            },
        );
        f.when(
            "东侧开关已关闭",
            All((Source(SpikeSwitch), Not(AllActive(SpikeSwitch)))),
            |f| {
                f.act(SetMechanism::new(HallSpikes, true, "伸出"));
            },
        );
        f.act(FinishInteraction);
    })?;
    Ok(())
}
