//! Native equivalents of the supplied `function` actions. Only match known
//! tags; never interpret JavaScript or execute any content from the package.
use super::{num, push, scene};
use crate::{
    combat, expr,
    model::{Data, State},
};
use serde_json::{Value, json};

pub(super) fn invoke(s: &mut State, d: &Data, tag: &str, x: i32, y: i32) {
    if tag.contains("core.afterBattle('yellowKnight'") {
        // 32F flash mode: still receive the reward and continue at zero HP.
        scene::strike(s, (x, y), false);
        s.hp = 0;
        combat::after_battle(s, d, "yellowKnight", -1, -1);
    } else if tag.contains("showGroupPivotRotatingDamage") {
        scene::spin(s);
    } else if tag.contains("core.statusBar.icons.battle") {
        scene::flash(s, (6, 8));
    } else if tag.contains("statusBar._update_props") {
        let floor = num(s.flag("@temp@A")) as usize;
        s.script.scene.lift(floor);
    } else if tag.contains("var targetX = 6") {
        siege(s, tag, x, y);
    } else if tag.contains("searchBlockWithFilter") {
        let mut left = 0;
        for f in 0..d.floors.len() {
            for y in 0..13 {
                for x in 0..13 {
                    if matches!(d.class(s.tile(f, x, y)), "enemys" | "enemy48") {
                        left += 1;
                    }
                }
            }
        }
        s.set_flag("t", left);
    } else if tag.contains("countNonKeyItems") {
        s.hp = s
            .items
            .iter()
            .filter(|(id, _)| !matches!(id.as_str(), "yellowKey" | "blueKey" | "redKey"))
            .map(|(_, count)| *count)
            .sum::<i64>()
            - 1;
    } else if tag.contains("`对话${") {
        let suffix = if s.has("arg4") { "02" } else { "" };
        s.set_flag(&format!("对话{}{suffix}", num(s.flag("arg1"))), true);
    } else if tag.contains("var name = core.status.floorId") {
        let (x, y) = (num(s.flag("arg2")) as i32, num(s.flag("arg3")) as i32);
        s.set_flag(&expr::key(s, x, y, "switch:A"), 1);
    } else if tag.contains("区购买") {
        let r = num(s.flag("ratio"));
        let (stat, amount) = if tag.contains("区购买hp") {
            ("hp", 100 * (num(s.flag("times1")) + 1))
        } else if tag.contains("区购买atk") {
            ("atk", 2 * r)
        } else {
            ("def", 4 * r)
        };
        for (suffix, delta) in [("", amount), ("次数", 1)] {
            let key = format!("{r}区购买{stat}{suffix}");
            s.set_flag(&key, num(s.flag(&key)) + delta);
        }
    } else if tag.contains("showAltarSummary") {
        push(s, &Value::String(summary(s)), x, y);
    } else if tag.contains("flags.__auto__") {
        let mut options = s.flag("__auto__").clone();
        if !options.is_object() {
            options = json!({"battle":false,"item":false,"wall":false});
        }
        for key in ["battle", "item", "wall"] {
            if tag.contains(&format!("__auto__.{key} =")) {
                options[key] = if tag.contains("'nopotion'") {
                    "nopotion".into()
                } else {
                    tag.contains("= true").into()
                };
            }
        }
        s.set_flag("__auto__", options);
    }
    // The remaining hooks only highlight the 1F help button and mark the H5 route.
}

fn summary(s: &State) -> String {
    let mut lines = vec![];
    for r in 1..=5 {
        let mut detail = vec![];
        for (stat, label) in [("hp", "生命"), ("atk", "攻击"), ("def", "防御")] {
            let k = format!("{r}区购买{stat}");
            let times = num(s.flag(&format!("{k}次数")));
            if times > 0 {
                detail.push(format!("{label} +{} ({times}次)", num(s.flag(&k))));
            }
        }
        if !detail.is_empty() {
            lines.push(format!("【第{r}区】\n{}", detail.join("，")));
        }
    }
    let sold = num(s.flag("黄钥匙出售次数"));
    let bought = num(s.flag("times1"));
    if sold > 0 || bought > 0 {
        lines.push(format!(
            "【全局】\n黄钥匙出售 {sold}次\n祭坛总购买次数 {bought}次"
        ));
    }
    if lines.is_empty() {
        "你尚未进行过任何购买或出售。".into()
    } else {
        format!("\t[交易统计]{}", lines.join("\n"))
    }
}

// Build the original fixed order once at the start of the encounter. All
// actions go through the same queue so dialogue checkpoints, defeat and
// afterBattle hooks cannot be skipped by a synchronous loop.
fn siege(s: &mut State, tag: &str, x: i32, y: i32) {
    // The five speeches are embedded in the local 40F action rather than in
    // separate text events. Read only their literal text, never the script.
    let mut speeches = tag.lines().filter_map(|line| {
        let (_, tail) = line.split_once(r"\t[yellowKnight]")?;
        let (body, _) = tail.split_once(['\'', '"'])?;
        Some(Value::String(format!("\t[yellowKnight]{body}")))
    });
    let mut actions = vec![];
    for (i, (sx, sy)) in [
        (5i32, 4),
        (4, 4),
        (3, 4),
        (7, 4),
        (8, 4),
        (9, 4),
        (4, 2),
        (3, 2),
        (2, 2),
        (8, 2),
        (9, 2),
        (10, 2),
        (6, 1),
    ]
    .into_iter()
    .enumerate()
    {
        if s.tile(s.f, sx, sy) != 0 {
            let mut steps = vec![];
            if sx != 6 {
                let dir = if sx < 6 { "right" } else { "left" };
                steps.push(format!("{dir}:{}", (6 - sx).abs()));
            }
            steps.push(format!("down:{}", 7 - sy));
            actions.push(json!({"type":"sleep","time":50}));
            actions.push(json!({"type":"move","time":100,"loc":[sx,sy],"keep":true,"steps":steps}));
            actions.push(json!({"type":"battle","loc":[6,7]}));
        }
        if matches!(i, 2 | 5 | 8 | 11) {
            actions.extend(speeches.next());
        }
    }
    actions.extend([
        json!({"type":"setBlock","number":"upFloor","loc":[6,1]}),
        json!({"type":"setBlock","number":"yellowKnight","loc":[6,7]}),
    ]);
    actions.extend(speeches.next());
    actions.push(json!({"type":"move","loc":[6,7],"time":50,"steps":["up:6"]}));
    push(s, &Value::Array(actions), x, y);
}
