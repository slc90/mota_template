//! Only this project knows what it means to carry a letter.
use bevy::prelude::*;
use mota::{
    rules::{self, RuleInfo, Rules},
    world::{Fact, Project, Run},
};
use serde::Serialize;

#[derive(Default, Debug, Clone, PartialEq, Serialize)]
struct Post {
    carrying: bool,
}

fn deliver(_: &Project, r: &mut Run, post: &mut Post, fact: &Fact) -> Result<(), String> {
    match fact {
        Fact::Interact { tile: 13, .. } => {
            r.scene = Some(if post.carrying { "again" } else { "offer" }.into());
        }
        Fact::Choice { scene, option: 0 } if scene == "offer" => {
            post.carrying = true;
            r.badge = "信件 × 1".into();
            r.log("接过了信");
        }
        Fact::Interact { tile: 47, .. } => {
            if !post.carrying {
                return Err("先去找魔女取信吧。".into());
            }
            post.carrying = false;
            r.badge.clear();
            r.log("信已送达");
            r.end = Some("finish".into());
        }
        _ => {}
    }
    Ok(())
}

fn compose(app: &mut App) -> Result<(), String> {
    app.add_plugins((
        rules::core::<Post>,
        rules::combat::<Post>,
        rules::inventory::<Post>,
    ));
    let mut rules = app.world_mut().resource_mut::<Rules<Post>>();
    rules.after(
        RuleInfo::new(
            "post",
            "送信",
            "与魔女、公主交谈或接信",
            "记录信件去向，送达后结束",
            &[0],
        ),
        deliver,
    );
    Ok(())
}

pub fn boot(studio: bool) {
    mota::launch::<Post>(
        studio,
        compose,
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_PKG_NAME"),
    )
}
