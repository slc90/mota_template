use crate::{
    actions::{EndStory, story},
    messages::*,
};
use mota_dialogue::{
    Answer::*, Answered, Chose, Conclude, DialogueClosed, Reveal, Say, Speaker::*, Voice,
};
use mota_event::{Any, EventRegistry, Flow, Not};
use mota_interaction::{Interact, Source};
use mota_inventory::HasSword;
use mota_maps::roles::GateWarden;

pub(super) fn meet(f: &mut Flow<Interact>) {
    f.when("勇士遇到一楼守卫", Source(GateWarden), |f| {
        f.when("勇士带着宝剑回来", HasSword, |f| {
            f.act(story::<Departure>())
        });
        f.when("勇士还没有宝剑", Not(HasSword), |f| {
            f.when(
                "守卫还没有问过寻剑的事",
                Not(Any((Chose(Accept), Chose(Decline)))),
                |f| f.act(story::<SwordRequest>()),
            );
            f.when(
                "勇士已经答复过守卫",
                Any((Chose(Accept), Chose(Decline))),
                |f| f.act(story::<SwordReminder>()),
            );
        });
    });
}

pub(super) fn register(events: &mut EventRegistry) -> bevy::prelude::Result {
    events.define::<SwordRequest>(&["主塔剧情"], request)?;
    events.define::<SwordReminder>(&["主塔剧情"], |f| {
        f.when("勇士答应过寻找宝剑", Chose(Accept), |f| {
            f.act(Guard.say("沿西边的走廊走，祭坛就在踏板东边。"))
        });
        f.when("勇士拒绝了委托", Chose(Decline), |f| {
            f.act(Guard.say("路上小心。要是碰巧找到了宝剑，就回来找我。"))
        });
        f.wait("对话结束", DialogueClosed);
        f.act(EndStory);
    })?;
    events.define::<Departure>(&["主塔剧情"], departure)?;
    Ok(())
}

fn request(f: &mut Flow<SwordRequest>) {
    f.act(Say::narrate("守卫抬起头，把手中空荡荡的剑鞘递了过来。"));
    f.act(Guard.voiced(Voice::Request).ask(&[Accept, Decline]));
    f.wait("勇士已作出回答", DialogueClosed);
    f.parallel(
        |f| {
            f.when("勇士答应寻找宝剑", Answered(Accept), |f| {
                f.act(Hero.voiced(Voice::Accept));
                f.act(Guard.voiced(Voice::Directions));
                f.act(Hero.voiced(Voice::Depart));
                f.wait("对话结束", DialogueClosed);
                f.act(Reveal(
                    "遗失的宝剑",
                    "宝剑在一楼西侧的祭坛上，就在踏板东边一格。找到后回到一楼守卫身边。",
                ));
            })
        },
        |f| {
            f.when("勇士拒绝了委托", Answered(Decline), |f| {
                f.act(Guard.say("那就不耽误你了。"));
                f.act(Say::narrate("守卫收起了剑鞘。"));
                f.wait("对话结束", DialogueClosed);
            })
        },
    );
    f.act(EndStory);
}

fn finale(f: &mut Flow<Departure>, clip: &'static mota_cutscene::Clip, ending: &'static str) {
    f.act(mota_game_audio::BackgroundMusic::Stopped);
    f.act(mota_cutscene::Play(clip));
    f.wait("片尾播放完毕", mota_cutscene::Finished);
    f.act(mota_cutscene::Finish);
    f.act(Conclude(ending));
}

fn departure(f: &mut Flow<Departure>) {
    f.act(
        Guard
            .say("是那柄剑！塔门已经打开，你要离开了吗？")
            .ask(&[Stay, Leave]),
    );
    f.wait("勇士决定去留", DialogueClosed);
    f.when("勇士选择离开魔塔", Answered(Leave), |f| {
        f.parallel(
            |f| {
                f.when("勇士曾答应守卫寻找宝剑", Chose(Accept), |f| {
                    f.act(Hero.say("说好了要带它回来。现在，物归原主。"));
                    f.act(Say::narrate("宝剑归鞘，塔门外响起了久违的晨钟。"));
                    f.wait("勇士把剑交还守卫", DialogueClosed);
                    f.act(mota_inventory::ReturnSword);
                    finale(f, &crate::scenes::BELL, "守诺之人");
                })
            },
            |f| {
                f.when(
                    "勇士没有接下守卫的委托",
                    Not(Chose(Accept)),
                    |f| {
                        f.act(Hero.say("这把剑还有用。我会带它走下去。"));
                        f.act(Echo.say("愿它为你照亮下一段路。"));
                        f.act(Say::narrate("守卫让开去路。勇士带着宝剑走进了晨雾。"));
                        f.wait("勇士带剑离开", DialogueClosed);
                        finale(f, &crate::scenes::ROAD, "远行之剑");
                    },
                )
            },
        );
    });
    f.act(EndStory);
}
