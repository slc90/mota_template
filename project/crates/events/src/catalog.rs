use super::{
    actions::*,
    checks::*,
    messages::*,
    state::{self, Adventure},
};
use bevy::prelude::*;
use mota_event::{All, Any, ConditionText, EventRegistry, Flow, Not};
use mota_project_maps::roles::*;

/// 组装这座塔的流程，只在要展示的事件上声明分组。
pub fn events() -> Result<EventRegistry> {
    let mut registry = EventRegistry::default();
    registry.define::<Interact>(&[], interact)?;
    registry.define::<MonsterDefeated>(&[], battle)?;
    registry.define::<DoorOpened>(&[], door)?;
    registry.define::<SwordFound>(&["主塔剧情"], |f| {
        f.when("勇士还没有宝剑", Not(HasSword), |f| {
            f.act(Say("祭坛上放着一柄宝剑。"));
            f.wait("对话结束", DialogueClosed);
            f.act(GiveSword);
        });
    })?;
    // 未分组的事件从一楼中央门进入。
    registry.define::<GateWarning>(&[], |f| f.act(Say("前方是红龙的领地。")))?;
    registry.define::<DragonSealReleased>(&["红龙封印"], |f| {
        f.parallel(
            |f| f.act(OpenDoor::one(DragonSealDoor)),
            |f| f.act(Say("红龙的封印消散了。")),
        );
        f.wait("对话结束", DialogueClosed);
    })?;
    registry.define::<SealEcho>(&["红龙封印", "主塔剧情"], |f| {
        f.act(Say("门后传来遥远的回声。"));
        f.wait("对话结束", DialogueClosed);
        let threshold = 100;
        f.when(
            ConditionText::explained(
                "能否开启宝库",
                format!("勇士必须持有宝剑。如果生命值不超过 {threshold}，还需要一把黄钥匙。"),
            ),
            All((HasSword, Any((HealthAbove(threshold), HasKey)))),
            |f| f.act(emit::<VaultReleased>()),
        );
    })?;
    registry.define::<VaultReleased>(&["地下机关"], |f| {
        f.act(OpenDoor::all(VaultDoor));
    })?;
    Ok(registry)
}

fn battle(f: &mut Flow<MonsterDefeated>) {
    f.when("这是第一次击败这只怪物", Present, |f| {
        f.act(GrantReward);
        f.act(RemoveMonster);
        f.when(
            "勇士击败红龙时持有宝剑",
            All((Source(SealGuardian), HasSword)),
            |f| f.act(emit::<DragonSealReleased>()),
        );
    });
}
fn door(f: &mut Flow<DoorOpened>) {
    f.when("主塔中央的门打开了", Source(CentralGate), |f| {
        f.act(emit::<GateWarning>())
    });
    f.when("红龙封印之门打开了", Source(DragonSealDoor), |f| {
        f.act(emit::<SealEcho>())
    });
}
fn interact(f: &mut Flow<Interact>) {
    f.act(Collect);
    f.act(Unlock);
    f.when("勇士来到走廊的祭坛", Source(SwordAltar), |f| {
        f.act(emit::<SwordFound>())
    });
    f.when("勇士走上一楼的楼梯", Source(TowerExit), |f| {
        f.act(Travel(TowerEntry))
    });
    f.when("勇士走到二楼入口", Source(TowerEntry), |f| {
        f.act(Travel(TowerExit))
    });
    f.when("勇士进入地下通道", Source(PassageExit), |f| {
        f.act(Travel(PassageEntry))
    });
    f.when(
        "勇士走到地下一层入口",
        Source(PassageEntry),
        |f| f.act(Travel(PassageExit)),
    );
    f.when("勇士进入宝库通道", Source(VaultExit), |f| {
        f.act(Travel(VaultEntry))
    });
    f.when("勇士走到宝库入口", Source(VaultEntry), |f| {
        f.act(Travel(VaultExit))
    });
}

/// 注册事件调度。开始新游戏时再创建本局的 Adventure、MapIndex 和地图场景。
pub fn install_events(app: &mut App) -> Result {
    app.add_systems(
        // 在渲染系统为新精灵创建网格前，移除本局已消失的实例。
        Update,
        state::apply_changes
            .after(mota_event::AdvanceEvents)
            .run_if(resource_exists::<Adventure>),
    );
    events()?.install(app);
    Ok(())
}
