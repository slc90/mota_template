mod view;

use bevy::prelude::*;
use mota_inventory::{Inventory, Possession};
use player_lifecycle::{ItemFocus, ItemSelection, Screen};
pub(super) use view::show;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    All,
    Treasure,
    Tools,
    Keys,
    Story,
    Equipment,
    Remedies,
}

impl Category {
    fn title(self) -> &'static str {
        match self {
            Self::All => "全部",
            Self::Treasure => "宝物",
            Self::Tools => "道具",
            Self::Keys => "钥匙",
            Self::Story => "剧情物品",
            Self::Equipment => "装备",
            Self::Remedies => "解药",
        }
    }

    fn includes(self, item: Possession) -> bool {
        self == Self::All
            || self
                == match item {
                    Possession::Detector | Possession::HolyCross | Possession::Teleporter => {
                        Self::Treasure
                    }
                    Possession::Tool(..) => Self::Tools,
                    Possession::YellowKeys(_) => Self::Keys,
                    Possession::Sword => Self::Story,
                    Possession::Gear(..) => Self::Equipment,
                    Possession::Remedy(..) => Self::Remedies,
                }
    }
}

// 分类和物品均从当前背包筛选，导航与画面使用相同的顺序。
fn categories(bag: &Inventory) -> impl Iterator<Item = Category> {
    [
        Category::All,
        Category::Treasure,
        Category::Tools,
        Category::Keys,
        Category::Story,
        Category::Equipment,
        Category::Remedies,
    ]
    .into_iter()
    .filter(|category| bag.items().any(|item| category.includes(item)))
}

fn entries(bag: &Inventory, category: Category) -> impl Iterator<Item = Possession> {
    bag.items().filter(move |&item| category.includes(item))
}

// 地图在菜单期间暂停。焦点切换与重绘不改变选中道具的目标。
#[derive(Resource)]
pub(super) struct Preview {
    item: Possession,
    action: Result<mota_game_world::ToolUse, &'static str>,
}

pub(super) fn preview(
    world: &World,
    screen: Res<Screen>,
    hero: Query<(Entity, Ref<Inventory>), With<mota_characters::Hero>>,
    current: Option<Res<Preview>>,
    mut commands: Commands,
) {
    if let Screen::Items(selection) = *screen
        && let Ok((id, bag)) = hero.single()
        && let Some(group) = categories(&bag).nth(selection.category)
        && let Some(item @ Possession::Tool(kind, _)) = entries(&bag, group).nth(selection.index)
    {
        if !bag.is_changed() && current.is_some_and(|old| old.item == item) {
            return;
        }
        commands.insert_resource(Preview {
            item,
            action: mota_game_world::ToolUse::prepare(world, id, kind),
        });
    } else if current.is_some() {
        commands.remove_resource::<Preview>();
    }
}

pub(super) fn browse_items(
    mut selection: ItemSelection,
    key: KeyCode,
    (hero, bag): (Entity, &Inventory),
    open_teleporter: impl FnOnce() -> Option<Screen>,
    commands: &mut Commands,
) -> Screen {
    let ItemSelection {
        focus,
        category,
        index,
    } = selection;
    let Some(group) = categories(bag).nth(category) else {
        return Screen::Items(selection);
    };
    match (focus, key) {
        (ItemFocus::Sidebar, KeyCode::Enter) => selection.focus = ItemFocus::List,
        (ItemFocus::List, KeyCode::Escape | KeyCode::KeyX) => selection.focus = ItemFocus::Sidebar,
        (ItemFocus::List, KeyCode::ArrowLeft | KeyCode::ArrowRight) => {
            let groups = categories(bag).count();
            selection.category = if key == KeyCode::ArrowLeft {
                (category + groups - 1) % groups
            } else {
                (category + 1) % groups
            };
            selection.index = 0;
        }
        (ItemFocus::List, KeyCode::ArrowUp | KeyCode::ArrowDown) => {
            let count = entries(bag, group).count();
            selection.index = if key == KeyCode::ArrowUp {
                (index + count - 1) % count
            } else {
                (index + 1) % count
            };
        }
        (ItemFocus::List, KeyCode::Enter) => match entries(bag, group).nth(index) {
            Some(Possession::Tool(..)) => {
                commands.queue(|world: &mut World| -> Result {
                    if world.resource::<Preview>().action.is_ok()
                        && let Some(Preview {
                            action: Ok(action), ..
                        }) = world.remove_resource::<Preview>()
                    {
                        mota_game_world::use_tool(world, action)?;
                        *world.resource_mut::<Screen>() = Screen::Playing;
                    }
                    Ok(())
                });
            }
            Some(Possession::Teleporter) => {
                return open_teleporter().unwrap_or(Screen::Items(selection));
            }
            Some(Possession::Remedy(kind, _)) => {
                commands.queue(move |world: &mut World| -> Result {
                    if mota_game_world::use_remedy(world, hero, kind)? {
                        let bag = world.entity(hero).components::<&Inventory>();
                        let next = after_use(bag, group, index);
                        world.resource_mut::<Screen>().set_if_neq(next);
                    }
                    Ok(())
                });
            }
            _ => {}
        },
        _ => {}
    }
    Screen::Items(selection)
}

// 用完最后一份时优先留在原行，分类消失时回到「全部」。
fn after_use(bag: &Inventory, group: Category, index: usize) -> Screen {
    if let Some(category) = categories(bag).position(|item| item == group) {
        Screen::Items(ItemSelection {
            focus: ItemFocus::List,
            category,
            index: index.min(entries(bag, group).count() - 1),
        })
    } else if bag.items().next().is_some() {
        Screen::Items(ItemSelection {
            focus: ItemFocus::List,
            category: 0,
            index: 0,
        })
    } else {
        Screen::Items(default())
    }
}
