use mota::{
    rules::{RuleInfo, Rules},
    world::{Fact, Project, Run},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
enum Load {
    Upper,
    #[default]
    Even,
    Lower,
}

impl Load {
    fn cycle(self) -> Self {
        match self {
            Self::Even => Self::Upper,
            Self::Upper => Self::Lower,
            Self::Lower => Self::Even,
        }
    }

    fn lower(self) -> u8 {
        match self {
            Self::Upper => 0,
            Self::Even => 1,
            Self::Lower => 2,
        }
    }

    fn here(self, floor: usize) -> u8 {
        match floor {
            0 | 1 | 7 => self.lower(),
            3..=5 => 2 - self.lower(),
            _ => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
enum Valve {
    #[default]
    Missing,
    Ready,
    Tested,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Local {
    load: Load,
    ferry: bool,
    valve: Valve,
    released: bool,
    wheels: bool,
}

pub fn install(rules: &mut Rules<Local>) {
    rules.after(
        RuleInfo::new(
            "story",
            "两岸水尺",
            "初访、交谈、分流、击破或选择",
            "记录船工与试压状态，按当地负荷结算回收，核验分界台的决定。",
            &[0, 1, 2, 3, 4, 5, 6, 7],
        ),
        react,
    );
}

fn choose(r: &mut Run, s: &mut Local, scene: &str, option: usize) {
    match (r.floor, scene, option) {
        (1, "npc2", 0) => {
            s.ferry = true;
            s.load = Load::Even;
            r.log("船工去备渡船。两岸平压。");
        }
        (1, "npc2", 1) => {
            s.ferry = false;
            s.load = Load::Upper;
            r.log("船工留下箍井。下城卸压。");
        }
        (4, "npc5", 0) => match s.valve {
            Valve::Missing => r.log("缺回流阀。从白仓去旧渡口找阮婆。"),
            Valve::Ready | Valve::Tested => {
                s.load = Load::Upper;
                s.valve = Valve::Tested;
                r.log("第一轮，焊缝渗出一颗水珠。第二轮，它没再变大。Lumi 点了头。");
            }
        },
        (4, "npc5", 1) => {
            if matches!(s.valve, Valve::Tested) {
                s.valve = Valve::Ready;
            }
            s.load = Load::Lower;
            r.log("船坞已排空。留城前需重新试压。");
        }
        (6, "npc7", 0) if s.released => {
            r.end = Some(if s.ferry { "end2" } else { "end1" }.to_owned());
        }
        (6, "npc7", 1) if s.released => match s.valve {
            Valve::Missing => r.log("还不能锁钳。经白仓去旧渡口取阀，再到干船坞试压。"),
            Valve::Ready => r.log("还不能锁钳。回干船坞找 Lumi 试压。"),
            Valve::Tested => {
                s.load = Load::Upper;
                r.end = Some("end3".into());
            }
        },
        _ => {}
    }
}

fn display(r: &mut Run, s: &Local) {
    let lower = s.load.lower();
    let crew = if s.ferry { "备船" } else { "守井" };
    let status = match s.valve {
        Valve::Missing => "缺阀",
        Valve::Ready => "待验",
        Valve::Tested => "已验",
    };
    r.badge = format!("下{lower}上{} · {crew} {status}", 2 - lower);
    r.hint = match (r.floor, s.valve) {
        (6, _) if !s.released => "击停合城机，再去见 Lumi。",
        (6, Valve::Missing) => "松钳可分城；锁钳需从白仓绕去旧渡口取阀，再到干船坞试压。",
        (6, Valve::Ready) => "松钳可分城；锁钳还需回干船坞试压。",
        (6, Valve::Tested) => "可分城或留城。与 Lumi 交谈前，仍可回井架调派船工。",
        (4, Valve::Missing) => "试压需回流阀。从白仓绕去旧渡口找阮婆。",
        (4, Valve::Ready) => "回流阀已到手，找 Lumi 向船坞试压。",
        (7, Valve::Missing) => "找阮婆取回流阀，交谈后可原路返回。",
        (7 | 3, Valve::Ready) => "回流阀已到手，去干船坞找 Lumi 试压。",
        (2, _) => "夹层不随水尺升降。下城减轻的负荷，都由上城接住。",
        _ if s.wheels && s.load.here(r.floor) == 0 => "当地已卸压。击破普通机具，额外回收 1 金币。",
        _ if s.wheels => "触碰分流轮调节两岸负荷；当地为零时普通战额外回收 1 金币。",
        _ => "在井架和干船坞与 Lumi 交谈，可随时调整先前的安排。",
    }
    .into();
}

fn react(_: &Project, r: &mut Run, s: &mut Local, f: &Fact) -> Result<(), String> {
    if r.end.is_some() {
        return Ok(());
    }
    match f {
        Fact::Enter { first } => {
            s.wheels = r.rooms.iter().any(|room| room.objects.contains(&44));
            if *first {
                r.scene = Some(format!("in{}", r.floor + 1));
            }
        }
        Fact::Interact { tile: 13, .. } => {
            if r.floor == 6 && !s.released {
                r.log("合城机还在运转，接钳无法松动。");
            } else {
                if r.floor == 7 && matches!(s.valve, Valve::Missing) {
                    s.valve = Valve::Ready;
                    r.log("获得回流阀。可去干船坞试压。");
                }
                r.scene = Some(format!("npc{}", r.floor + 1));
            }
        }
        Fact::Interact { tile: 44, .. } => {
            s.load = s.load.cycle();
            r.log(match s.load {
                Load::Upper => "下城卸压。下城与旧渡口的普通战额外回收 1 金币。",
                Load::Lower => "上城卸压。白仓至咬合室的普通战额外回收 1 金币。",
                Load::Even => "两岸平压。再转一次，替下城卸压。",
            });
        }
        Fact::Defeated { tile: 43, .. } if r.floor == 6 => {
            s.released = true;
            r.log("机齿停住了。与 Lumi 交谈前，还能回去更改安排。");
        }
        Fact::Defeated { tile: 32..=39, .. } if s.wheels && s.load.here(r.floor) == 0 => {
            r.hero.gold = r.hero.gold.saturating_add(1);
            r.log("低水线回收：金币 +1。");
        }
        Fact::Choice { scene, option } => choose(r, s, scene, *option),
        _ => return Ok(()),
    }
    display(r, s);
    Ok(())
}

pub fn phase(s: &Local, f: usize) -> u8 {
    s.load.here(f)
}
