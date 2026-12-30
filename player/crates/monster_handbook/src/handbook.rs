use bevy::{ecs::system::SystemParam, prelude::*};
use mota_attributes::Attack;
use mota_attributes::Defense;
use mota_attributes::Health;
use mota_battle::Combatant;
use mota_map::DatabaseType;
use mota_map_index::CurrentMap;
use mota_monsters::Monster;
use mota_monsters::MonsterInfo;
use mota_monsters::Reward;
use player_keyboard::MenuAction;
use player_lifecycle::{GameMenuChoice, Screen};
use std::collections::HashSet;

/// 按当前楼层的父子关系读取怪物。标题画面还没有当前地图。
#[derive(SystemParam)]
pub struct Handbook<'w, 's> {
    current: Option<Res<'w, CurrentMap>>,
    floors: Query<'w, 's, &'static Children>,
    monsters: Query<
        'w,
        's,
        (
            Entity,
            &'static DatabaseType,
            &'static Name,
            &'static Health,
            &'static Attack,
            &'static Defense,
            &'static Reward,
            Option<&'static MonsterInfo>,
            Option<&'static mota_battle::MonsterProgress>,
        ),
        With<Monster>,
    >,
}

// 只在处理当前按键或绘制菜单时借用本局数据。
pub(super) struct Entry<'a> {
    pub entity: Entity,
    pub name: &'a str,
    pub stats: Combatant,
    pub reward: Reward,
    pub info: Option<&'a MonsterInfo>,
}

const MENU: Screen = Screen::GameMenu(Some(GameMenuChoice::MonsterHandbook));

impl Handbook<'_, '_> {
    pub(super) fn entries(&self) -> Vec<Entry<'_>> {
        let Some(children) = self
            .current
            .as_ref()
            .and_then(|map| self.floors.get(map.0).ok())
        else {
            return Vec::new();
        };
        // 首次出现的顺序决定条目顺序，坐标和机关角色不参与分组。
        let mut seen = HashSet::new();
        let mut entries = Vec::new();
        for (entity, kind, name, &health, &attack, &defense, reward, info, progress) in
            self.monsters.iter_many(children.iter()).flatten()
        {
            if health.0 == 0 {
                continue;
            }
            let name = name.as_str();
            let phase = progress.copied().unwrap_or_default().cleared();
            let key = (kind, name, phase, health.0, attack.0, defense.0, reward);
            if seen.insert(key) {
                entries.push(Entry {
                    entity,
                    name,
                    stats: Combatant {
                        health,
                        attack,
                        defense,
                    },
                    reward: reward.clone(),
                    info,
                });
            }
        }
        entries
    }

    /// 本层有怪物时，确认后将键盘焦点交给第一条。
    pub fn open(&self) -> Screen {
        if self.entries().is_empty() {
            MENU
        } else {
            Screen::MonsterHandbook(0)
        }
    }

    /// 在手册中循环选择，取消回到左栏。
    pub fn navigate(&self, index: usize, action: MenuAction) -> Screen {
        match action {
            MenuAction::ToggleMenu => MENU,
            MenuAction::Confirm => Screen::MonsterHandbook(index),
            MenuAction::Previous | MenuAction::Next => {
                let len = self.entries().len();
                if len == 0 {
                    return MENU;
                }
                let step = if matches!(action, MenuAction::Previous) {
                    len - 1
                } else {
                    1
                };
                Screen::MonsterHandbook((index + step) % len)
            }
        }
    }
}
