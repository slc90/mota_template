use crate::conditions::CanInteract;
use bevy::prelude::*;
use mota_battle::{
    AdvancePhase, ApplyVictory, FinishBattle, GrantRewards, MonsterDefeated, PhaseCleared,
    PresentMonster, RemoveMonster, ResolveBattle,
};
use mota_doors::{DoorOpened, Unlock};
use mota_event::{All, EventRegistry, Flow};
use mota_game_audio::PlaySound;
use mota_interaction::{FinishInteraction, Interact, OnCurrentMap};
use mota_pickup::Collect;
use mota_shop_rules::{AtGoldShop, CloseShop, OpenShop, ShopAnswered};
use mota_travel::{Teleport, UseTeleporter};

/// 组装这座塔的流程，只在要展示的事件上声明分组。
pub fn events() -> Result<EventRegistry> {
    let mut registry = EventRegistry::default();
    registry.define::<Teleport>(&[], |f| f.act(UseTeleporter))?;
    registry.define::<Interact>(&[], interact)?;
    crate::mechanisms::register(&mut registry)?;
    registry.define::<PhaseCleared>(&[], phase_cleared)?;
    registry.define::<MonsterDefeated>(&[], victory)?;
    registry.define::<DoorOpened>(&[], door)?;
    crate::quest::register(&mut registry)?;
    crate::seal::register(&mut registry)?;
    Ok(registry)
}

fn phase_cleared(f: &mut Flow<PhaseCleared>) {
    f.act(PlaySound(mota_sounds::ACTION));
    f.act(ApplyVictory);
    f.act(AdvancePhase);
    crate::seal::phase(f);
    f.act(FinishBattle);
}

fn victory(f: &mut Flow<MonsterDefeated>) {
    f.when(
        "本层的这只怪物还没有被击败",
        PresentMonster,
        |f| {
            f.act(PlaySound(mota_sounds::ACTION));
            f.act(GrantRewards);
            f.act(ApplyVictory);
            f.act(RemoveMonster);
            crate::seal::victory(f);
        },
    );
    f.act(FinishBattle);
}

fn door(f: &mut Flow<DoorOpened>) {
    f.act(PlaySound(mota_sounds::ACTION));
    crate::seal::door(f);
    f.act(FinishInteraction);
}

fn interact(f: &mut Flow<Interact>) {
    f.when(
        "勇士能与本层的对象交互",
        All((OnCurrentMap, CanInteract)),
        interact_here,
    );
    f.act(FinishInteraction);
}

fn interact_here(f: &mut Flow<Interact>) {
    crate::mechanisms::contact(f);
    crate::quest::meet(f);
    f.act(Collect);
    f.act(Unlock);
    f.when(
        "勇士面对本层的物品商人",
        mota_shop_rules::AtMerchant,
        |f| f.act(mota_shop_rules::OpenMerchant),
    );
    f.when("勇士面对本层的金币商店", AtGoldShop, |f| {
        f.act(OpenShop);
        f.wait("勇士已选好要提升的属性或决定离开", ShopAnswered);
        f.act(CloseShop);
    });
    f.when("前方的怪物还在本层", PresentMonster, |f| {
        f.act(ResolveBattle)
    });
    crate::quest::altar(f);
    crate::passages::connect(f);
}

/// 注册本塔的事件调度。
pub fn install_events(app: &mut App) -> Result {
    events()?.install(app);
    app.add_observer(crate::music::enter_map);
    app.add_observer(
        |event: On<mota_travel::MapEntered>, mut commands: Commands| {
            let root = event.0;
            commands.trigger(mota_travel::MapFocused(root));
            commands.queue(move |world: &mut World| mota_battle::revive(world, root));
        },
    );
    Ok(())
}
