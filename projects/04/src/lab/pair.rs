use super::*;
use crate::duet::Duet;

impl Lab {
    pub(super) fn pair(&mut self) {
        let v = &mut self.view;
        if v.tab == 2 || v.busy || v.selected >= v.rows.len() {
            return;
        }
        let target = (v.tab, v.selected);
        if v.pin == Some(target) {
            v.pin = None;
            v.notice = "已取消对照".into();
            return;
        }
        let Some((tab, n)) = v.pin else {
            v.pin = Some(target);
            v.notice = format!(
                "A：{}  ·  再选一条成绩，点「与 A 对照」",
                v.rows[v.selected].title
            );
            return;
        };
        let Some(results) = &self.results else { return };
        let routes = &results.report;
        let (Some(a), Some(b)) = (
            archive::route(routes, tab, n),
            archive::route(routes, target.0, target.1),
        ) else {
            return;
        };
        match Duet::align(&self.book.scenes[v.scene], v.scene, &a.actions, &b.actions) {
            Ok(pair) => {
                v.notice = pair.note.replace('\n', " / ");
                self.duet = Some(pair)
            }
            Err(e) => v.notice = e,
        }
    }
}
