use crate::{actions::*, conditions::CanInteract, messages::*};
use bevy::prelude::*;
use mota_battle::{
    AdvancePhase, ApplyVictory, FinishBattle, GrantRewards, HealthAbove, InPhase, MonsterDefeated,
    PhaseCleared, PresentMonster, RemoveMonster, ResolveBattle,
};
use mota_dialogue::{DialogueClosed, Say};
use mota_doors::{DoorOpened, OpenDoor, Unlock};
use mota_event::{All, Any, ConditionText, EventRegistry, Flow, Not};
use mota_game_audio::{BackgroundMusic, PlaySound, Track};
use mota_interaction::{
    AllActive, CheckPlate, FinishInteraction, Interact, OnCurrentMap, SetMechanism, Source,
    ToggleSwitch,
};
use mota_inventory::{GiveSword, HasKey, HasSword};
use mota_maps::roles::*;
use mota_pickup::Collect;
use mota_shop_rules::{AtGoldShop, CloseShop, OpenShop, ShopAnswered};
use mota_travel::{Teleport, Travel, UseTeleporter};

/// 组装这座塔的流程，只在要展示的事件上声明分组。
pub fn events() -> Result<EventRegistry> {
    let mut registry = EventRegistry::default();
    registry.define::<Teleport>(&[], |f| f.act(UseTeleporter))?;
    registry.define::<Interact>(&[], interact)?;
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
    registry.define::<PhaseCleared>(&[], phase_cleared)?;
    registry.define::<MonsterDefeated>(&[], victory)?;
    registry.define::<DoorOpened>(&[], door)?;
    crate::quest::register(&mut registry)?;
    registry.define::<SwordFound>(&["主塔剧情"], |f| {
        f.when("勇士还没有宝剑", Not(HasSword), |f| {
            f.act(mota_cutscene::Play(&crate::scenes::ALTAR));
            f.act(mota_cutscene::Direct::hero(&[mota_cutscene::Cue::Turn(
                mota_characters::Facing::Up,
            )]));
            f.act(Say::narrate("祭坛上放着一柄宝剑。"));
            f.wait("对话结束", DialogueClosed);
            f.wait("宝剑已在祭坛上显现", mota_cutscene::Finished);
            f.act(mota_cutscene::Play(&crate::scenes::RISE));
            f.wait("金光落到勇士身上", mota_cutscene::Finished);
            f.act(mota_cutscene::Finish);
            f.act(GiveSword);
        });
        f.act(EndStory);
    })?;
    // 未分组的事件从一楼中央门进入。
    registry.define::<GateWarning>(&[], |f| {
        f.act(BackgroundMusic::Playing(Track::Gale));
        f.act(mota_dialogue::Speaker::Guard.say("前方是红龙的领地。"));
        f.wait("对话结束", DialogueClosed);
        f.act(EndStory);
    })?;
    registry.define::<DragonAwakened>(&["红龙封印"], |f| {
        f.act(Say::narrate("红龙张开双翼，下一次交手时它会抢先出击！"));
        f.wait("对话结束", DialogueClosed);
        f.act(EndStory);
    })?;
    registry.define::<DragonSealReleased>(&["红龙封印"], |f| {
        f.act(BackgroundMusic::Stopped);
        f.when(
            "二楼的封印门还没有打开",
            crate::conditions::Sealed,
            |f| {
                f.act(
                    mota_cutscene::Shot::on(DragonSealDoor, &crate::scenes::DOOR)
                        .pan(Vec2::new(-3., 0.), 1.),
                );
                f.wait("镜头移到封印门前", mota_cutscene::Finished);
                f.act(
                    mota_cutscene::Shot::on(DragonSealDoor, &crate::scenes::FLASH)
                        .with_effect(mota_animation::FLASH_STRIKE),
                );
                f.wait("门上的闪光扩散开来", mota_cutscene::Elapsed(0.24));
            },
        );
        f.parallel(
            |f| f.act(OpenDoor::one(DragonSealDoor)),
            |f| f.act(Say::narrate("红龙的封印消散了。")),
        );
        f.wait("对话结束", DialogueClosed);
        f.wait(
            "封印门的回响结束",
            All((
                mota_event::settled::<DoorOpened>(),
                mota_event::settled::<SealEcho>(),
            )),
        );
        f.wait("封印的光芒消散", mota_cutscene::Finished);
        f.act(mota_cutscene::Finish);
        f.act(EndStory);
    })?;
    registry.define::<SealEcho>(&["红龙封印", "主塔剧情"], |f| {
        f.act(Say::narrate("门后传来遥远的回声。"));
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
        f.act(EndStory);
    })?;
    registry.define::<VaultReleased>(&["地下机关"], |f| {
        f.act(OpenDoor::all(VaultDoor));
    })?;
    Ok(registry)
}

fn phase_cleared(f: &mut Flow<PhaseCleared>) {
    f.act(PlaySound(mota_sounds::ACTION));
    f.act(ApplyVictory);
    f.act(AdvancePhase);
    let awakening = 3;
    f.when(
        format!("封印红龙进入第 {awakening} 阶段"),
        All((Source(SealGuardian), InPhase(awakening))),
        |f| f.act(story::<DragonAwakened>()),
    );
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
            f.when(
                "勇士击败红龙时持有宝剑",
                All((Source(SealGuardian), HasSword)),
                |f| f.act(story::<DragonSealReleased>()),
            );
        },
    );
    f.act(FinishBattle);
}

fn door(f: &mut Flow<DoorOpened>) {
    f.act(PlaySound(mota_sounds::ACTION));
    f.when("主塔中央的门打开了", Source(CentralGate), |f| {
        f.act(story::<GateWarning>())
    });
    f.when("红龙封印之门打开了", Source(DragonSealDoor), |f| {
        f.act(story::<SealEcho>().alongside::<DragonSealReleased>())
    });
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
    f.when(
        "勇士站上或离开一楼西侧踏板",
        Source(WestPlate),
        |f| f.act(CheckPlate),
    );
    f.when("勇士拨动一楼东侧开关", Source(SpikeSwitch), |f| {
        f.act(ToggleSwitch)
    });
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
    f.when(
        "勇士来到一楼西侧的祭坛，还没有宝剑",
        All((Source(SwordAltar), Not(HasSword))),
        |f| f.act(story::<SwordFound>()),
    );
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
