use bevy::{ecs::system::SystemParam, prelude::*};
use mota_map::DatabaseType;
use mota_map_index::CurrentMap;
use mota_project::{
    Monster, MonsterInfo, Reward,
    attributes::{Attack, Defense, Health},
    battle::Combatant,
};
use player_keyboard::MenuAction;
use player_lifecycle::{GameMenuChoice, Screen};
use std::collections::HashMap;

/// 按当前楼层的父子关系读取怪物。标题画面还没有当前地图。
#[derive(SystemParam)]
pub struct Handbook<'w, 's> {
    current: Option<Res<'w, CurrentMap>>,
    floors: Query<'w, 's, (&'static Name, &'static Children)>,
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
        ),
        With<Monster>,
    >,
}

// 只在处理当前按键或绘制菜单时借用本局数据。
pub(super) struct Entry<'a> {
    pub entity: Entity,
    pub name: &'a str,
    pub stats: Combatant,
    pub reward: &'a Reward,
    pub info: Option<&'a MonsterInfo>,
    pub count: usize,
}

const MENU: Screen = Screen::GameMenu(Some(GameMenuChoice::MonsterHandbook));

impl Handbook<'_, '_> {
    pub(super) fn entries(&self) -> (&str, Vec<Entry<'_>>) {
        let Some((floor, children)) = self
            .current
            .as_ref()
            .and_then(|map| self.floors.get(map.0).ok())
        else {
            return ("", Vec::new());
        };
        // 首次出现的顺序决定条目顺序，坐标和机关角色不参与分组。
        let mut indices = HashMap::new();
        let mut entries: Vec<Entry> = Vec::new();
        for (entity, kind, name, &health, &attack, &defense, reward, info) in
            self.monsters.iter_many(children.iter()).flatten()
        {
            let name = name.as_str();
            let key = (kind, name, health.0, attack.0, defense.0, reward, info);
            let index = indices.entry(key).or_insert_with(|| {
                entries.push(Entry {
                    entity,
                    name,
                    stats: Combatant {
                        health,
                        attack,
                        defense,
                    },
                    reward,
                    info,
                    count: 0,
                });
                entries.len() - 1
            });
            entries[*index].count += 1;
        }
        (floor.as_str(), entries)
    }

    /// 本层有怪物时，确认后将键盘焦点交给第一条。
    pub fn open(&self) -> Screen {
        if self.entries().1.is_empty() {
            MENU
        } else {
            Screen::MonsterHandbook(0)
        }
    }

    /// 在手册中循环选择，确认回到左栏，关闭菜单直接返回地图。
    pub fn navigate(&self, index: usize, action: MenuAction) -> Screen {
        match action {
            MenuAction::ToggleMenu => Screen::Playing,
            MenuAction::Confirm => MENU,
            MenuAction::Previous | MenuAction::Next => {
                let len = self.entries().1.len();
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
