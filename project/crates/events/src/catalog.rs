use super::{
    actions::*,
    checks::*,
    messages::*,
    state::{self, Adventure},
};
use bevy::prelude::*;
use mota_event::{All, Any, EventBook, Flow, Not};
use mota_project_maps::roles::*;

/// 组装这座塔的流程，只在要展示的事件上声明分组。
pub fn events() -> Result<EventBook> {
    let mut book = EventBook::default();
    book.define::<Interact>(&[], interact)?;
    book.define::<MonsterDefeated>(&[], battle)?;
    book.define::<DoorOpened>(&[], door)?;
    book.define::<SwordFound>(&["主塔剧情"], |f| {
        f.when(Not(HasSword), |f| {
            f.act(Say("祭坛上放着一柄宝剑。"));
            f.wait(DialogueClosed);
            f.act(GiveSword);
        });
    })?;
    // 未分组的事件从一楼中央门进入。
    book.define::<GateWarning>(&[], |f| f.act(Say("前方是红龙的领地。")))?;
    book.define::<DragonSealReleased>(&["红龙封印"], |f| {
        f.parallel(
            |f| f.act(OpenDoor::one(DragonSealDoor)),
            |f| f.act(Say("红龙的封印消散了。")),
        );
        f.wait(DialogueClosed);
    })?;
    book.define::<SealEcho>(&["红龙封印", "主塔剧情"], |f| {
        f.act(Say("门后传来遥远的回声。"));
        f.wait(DialogueClosed);
        f.when(All((HasSword, Any((HealthAbove(100), HasKey)))), |f| {
            f.act(emit::<VaultReleased>())
        });
    })?;
    book.define::<VaultReleased>(&["地下机关"], |f| {
        f.act(OpenDoor::all(VaultDoor));
    })?;
    Ok(book)
}

fn battle(f: &mut Flow<MonsterDefeated>) {
    f.when(Present, |f| {
        f.act(GrantReward);
        f.act(RemoveMonster);
        f.when(All((Source(SealGuardian), HasSword)), |f| {
            f.act(emit::<DragonSealReleased>())
        });
    });
}
fn door(f: &mut Flow<DoorOpened>) {
    f.when(Source(CentralGate), |f| f.act(emit::<GateWarning>()));
    f.when(Source(DragonSealDoor), |f| f.act(emit::<SealEcho>()));
}
fn interact(f: &mut Flow<Interact>) {
    f.act(Collect);
    f.act(Unlock);
    f.when(Source(SwordAltar), |f| f.act(emit::<SwordFound>()));
    f.when(Source(TowerExit), |f| f.act(Travel(TowerEntry)));
    f.when(Source(TowerEntry), |f| f.act(Travel(TowerExit)));
    f.when(Source(PassageExit), |f| f.act(Travel(PassageEntry)));
    f.when(Source(PassageEntry), |f| f.act(Travel(PassageExit)));
    f.when(Source(VaultExit), |f| f.act(Travel(VaultEntry)));
    f.when(Source(VaultEntry), |f| f.act(Travel(VaultExit)));
}

/// 向游戏安装整座塔的消息调度。游戏在收到交互前创建 MapIndex 和地图场景。
pub fn install_events(app: &mut App) -> Result {
    app.init_resource::<Adventure>()
        .add_systems(PostUpdate, state::apply_changes);
    events()?.install(app);
    Ok(())
}
