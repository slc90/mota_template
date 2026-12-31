use crate::actions::{EndStory, emit, story};
use bevy::prelude::*;
use mota_battle::{HealthAbove, InPhase, MonsterDefeated, PhaseCleared};
use mota_dialogue::{DialogueClosed, Say, Speak};
use mota_doors::{DoorOpened, OpenDoor};
use mota_event::{All, Any, Condition, ConditionText, EventRegistry, Flow};
use mota_game_audio::{BackgroundMusic, Track};
use mota_interaction::{Source, message};
use mota_inventory::{HasKey, HasStory, StoryItem::Sword};
use mota_maps::roles::{CentralGate, DragonSealDoor, SealGuardian, VaultDoor};

message!(
    DragonSealReleased,
    "红龙倒下时勇士携带宝剑。",
    "红龙封印解除"
);
message!(DragonAwakened, "封印红龙苏醒，开始先攻。", "红龙苏醒");
message!(GateWarning, "主塔中央门打开。", "守卫的警告");
message!(SealEcho, "二楼的封印门打开。", "封印门的回响");
message!(VaultReleased, "地下封印解除。", "开启宝库");

struct Sealed;
impl Condition<DragonSealReleased> for Sealed {
    fn check(&self, _: &DragonSealReleased, w: &World) -> bool {
        w.try_query_filtered::<(), With<DragonSealDoor>>()
            .is_some_and(|mut q| q.single(w).is_ok())
    }
}

pub(super) fn phase(f: &mut Flow<PhaseCleared>) {
    let awakening = 3;
    f.when(
        format!("封印红龙进入第 {awakening} 阶段"),
        All((Source(SealGuardian), InPhase(awakening))),
        |f| f.act(story::<DragonAwakened>()),
    );
}

pub(super) fn victory(f: &mut Flow<MonsterDefeated>) {
    f.when(
        "勇士击败红龙时持有宝剑",
        All((Source(SealGuardian), HasStory(Sword))),
        |f| f.act(story::<DragonSealReleased>()),
    );
}

pub(super) fn door(f: &mut Flow<DoorOpened>) {
    f.when("主塔中央的门打开了", Source(CentralGate), |f| {
        f.act(story::<GateWarning>())
    });
    f.when("红龙封印之门打开了", Source(DragonSealDoor), |f| {
        f.act(story::<SealEcho>().alongside::<DragonSealReleased>())
    });
}

pub(super) fn register(registry: &mut EventRegistry) -> Result {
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
        f.when("二楼的封印门还没有打开", Sealed, |f| {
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
        });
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
            All((HasStory(Sword), Any((HealthAbove(threshold), HasKey)))),
            |f| f.act(emit::<VaultReleased>()),
        );
        f.act(EndStory);
    })?;
    registry.define::<VaultReleased>(&["地下机关"], |f| {
        f.act(OpenDoor::all(VaultDoor));
    })?;
    Ok(())
}
