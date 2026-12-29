use bevy::{ecs::system::SystemParam, prelude::*};
use mota_control::HeroControl;
use mota_map_index::CurrentMap;
use mota_travel::Destinations;
use mota_travel::Teleport;
use player_lifecycle::Screen;

/// 菜单和 G 键共用的楼层传送操作。
#[derive(SystemParam)]
pub struct FloorTravel<'w, 's> {
    current: Option<Res<'w, CurrentMap>>,
    choices: Destinations<'w, 's>,
    requests: MessageWriter<'w, Teleport>,
}

impl FloorTravel<'_, '_> {
    /// 打开时选中勇士所在的楼层。
    pub fn open(&self) -> Option<Screen> {
        let current = self.current.as_ref()?.0;
        self.choices
            .contains(current)
            .then_some(Screen::FloorSelect(current))
    }

    /// 只有确认时才交给换层事件，预览和取消均不占用勇士的行动状态。
    pub fn navigate(
        &mut self,
        selected: Entity,
        key: KeyCode,
        control: &mut HeroControl,
    ) -> Screen {
        if matches!(key, KeyCode::Escape | KeyCode::KeyX) {
            return Screen::Playing;
        }
        let entries = self.choices.list();
        let Some(index) = entries.iter().position(|entry| entry.0 == selected) else {
            return Screen::Playing;
        };
        let tower = entries[index].1.tower;
        let first = entries.partition_point(|entry| entry.1.tower < tower);
        let end = entries.partition_point(|entry| entry.1.tower <= tower);
        let next = match key {
            KeyCode::Enter => {
                *control = HeroControl::Travel;
                self.requests.write(Teleport(selected));
                return Screen::Playing;
            }
            KeyCode::ArrowUp if index == first => end - 1,
            KeyCode::ArrowDown if index + 1 == end => first,
            KeyCode::ArrowUp => index - 1,
            KeyCode::ArrowDown => index + 1,
            KeyCode::ArrowLeft => index.saturating_sub(5).max(first),
            KeyCode::ArrowRight => (index + 5).min(end - 1),
            KeyCode::KeyQ | KeyCode::KeyE if end - first == entries.len() => index,
            KeyCode::KeyQ => {
                let last = if first == 0 {
                    entries.len() - 1
                } else {
                    first - 1
                };
                entries.partition_point(|entry| entry.1.tower < entries[last].1.tower)
            }
            KeyCode::KeyE => end % entries.len(),
            _ => index,
        };
        Screen::FloorSelect(entries[next].0)
    }
}
