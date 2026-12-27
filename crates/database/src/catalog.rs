use crate::DatabaseObject;
use bevy::prelude::*;
use mota_animation::{Animation, Layer};
use mota_image::ImageInfo;

/// 工程按浏览顺序排列的分类。
pub type Database = Vec<Section>;

/// 一组可按相同方式读取的定义。
pub struct Category<D> {
    name: &'static str,
    definitions: Vec<D>,
}

impl<D: Send + Sync + 'static> Category<D> {
    /// 创建分类，保留传入的条目顺序。
    pub fn new(name: &'static str, definitions: impl IntoIterator<Item = D>) -> Self {
        Self {
            name,
            definitions: definitions.into_iter().collect(),
        }
    }

    /// 添加一个与分类的定义类型相符的对象。
    pub fn object<T: DatabaseObject<Definition = D>>(mut self) -> Self {
        self.definitions.push(T::DEFINITION);
        self
    }

    /// 绑定同一类型的名称与详情读取函数，选中条目时再展开详情。
    pub fn browse(self, name: fn(&D) -> String, read: fn(&D) -> Vec<Detail>) -> Section {
        Section {
            name: self.name,
            entries: self
                .definitions
                .into_iter()
                .map(|definition| Entry {
                    name: name(&definition),
                    read: Box::new(move || read(&definition)),
                })
                .collect(),
        }
    }
}

/// 供浏览的分类。空分类也保留自己的位置。
pub struct Section {
    /// 分类名称。
    pub name: &'static str,
    /// 该分类的全部条目。
    pub entries: Vec<Entry>,
}

/// 在同一目录中容纳不同类型的条目。
pub struct Entry {
    /// 列表及详情标题。
    pub name: String,
    read: Box<dyn Fn() -> Vec<Detail> + Send + Sync>,
}

impl Entry {
    /// 从定义读取工程指定的展示内容。
    pub fn details(&self) -> Vec<Detail> {
        (self.read)()
    }
}

/// 由工程选择和排列的详情内容。
pub enum Detail {
    /// 属性名称和值。
    Field(&'static str, String),
    /// 原图，或指定像素范围内的一帧。
    Picture(ImageInfo, Option<URect>),
    /// 一组相关的信息，例如动画中的一帧。
    Group(String, Vec<Detail>),
    /// 可播放的动画和工程指定的逐帧详情。
    Animation {
        /// 预览与逐帧查看共用的动画。
        clip: Animation,
        /// 从当前帧的图层读取展示字段。
        describe: fn(&[Layer]) -> Vec<Detail>,
    },
}
