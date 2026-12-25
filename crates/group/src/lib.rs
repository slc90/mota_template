//! 按显示顺序组织条目和子分组。根分组可以直接注册为 Bevy 资源。

use bevy_ecs::prelude::Resource;

/// 可嵌套的分组。`T` 是分组中单个条目的类型。
///
/// 展示树形结构时读取 [`entries`](Self::entries)，只需要条目时使用
/// [`items`](Self::items) 遍历整棵树。
#[derive(Resource)]
pub struct Group<T> {
    /// 分组的显示名称。
    pub name: &'static str,
    /// 当前分组的直接子项，按显示顺序排列。
    pub entries: Vec<GroupEntry<T>>,
}

/// 同一层可以混排条目和子分组。
pub enum GroupEntry<T> {
    /// 当前分组中的一个条目。
    Item(T),
    /// 可以继续嵌套的子分组。
    Group(Group<T>),
}

impl<T> From<Group<T>> for GroupEntry<T> {
    fn from(group: Group<T>) -> Self {
        Self::Group(group)
    }
}

// 空分组不需要 T 实现 Default。
impl<T> Default for Group<T> {
    fn default() -> Self {
        Self {
            name: "",
            entries: Vec::new(),
        }
    }
}

impl<T> Group<T> {
    /// 按显示顺序遍历所有条目。遇到子分组时，先遍历其中的条目，再继续当前层。
    pub fn items(&self) -> impl Iterator<Item = &T> {
        let mut stack = vec![self.entries.iter()];
        std::iter::from_fn(move || {
            loop {
                match stack.last_mut()?.next() {
                    Some(GroupEntry::Item(item)) => return Some(item),
                    Some(GroupEntry::Group(child)) => stack.push(child.entries.iter()),
                    None => {
                        stack.pop();
                    }
                }
            }
        })
    }
}
