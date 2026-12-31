mod animation;
mod objects;
mod pictures;
use bevy::prelude::*;
use mota_animation::{Animation, Layer};
use mota_catalog::{Category, Section};
use mota_image::ImageInfo;
pub(super) fn browse() -> Database {
    mota_catalog::database()
        .into_iter()
        .map(|s| match s {
            Section::Terrain(c) => section(c, |d| d.name().into(), objects::terrain),
            Section::Monster(c) => section(c, |d| d.name.into(), objects::monster),
            Section::Item(c) => section(c, |d| d.image.name.into(), objects::item),
            Section::Character(c) => section(c, |d| d.name.into(), objects::character),
            Section::Npc(c) => section(c, |d| d.name.into(), |d| pictures::frame(d.appearance)),
            Section::Shop(c) => section(c, |d| d.name.into(), objects::shop),
            Section::Merchant(c) => section(c, |d| d.name.into(), objects::merchant),
            Section::Atlas(c) => section(c, pictures::atlas_name, pictures::atlas),
            Section::Animation(c) => section(c, |d| d.name.into(), animation::details),
        })
        .collect()
}
pub(crate) type Database = Vec<Page>;

/// 绑定同一类型的名称与详情读取函数，选中条目时再展开详情。
fn section<D: Send + Sync + 'static>(
    category: Category<D>,
    name: fn(&D) -> String,
    read: fn(&D) -> Vec<Detail>,
) -> Page {
    Page {
        name: category.name,
        entries: category
            .definitions
            .into_iter()
            .map(|definition| Entry {
                name: name(&definition),
                read: Box::new(move || read(&definition)),
            })
            .collect(),
    }
}

/// 供浏览的分类。空分类也保留自己的位置。
pub(crate) struct Page {
    /// 分类名称。
    pub name: &'static str,
    /// 该分类的全部条目。
    pub entries: Vec<Entry>,
}

/// 在同一目录中容纳不同类型的条目。
pub(crate) struct Entry {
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
pub(crate) enum Detail {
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
