use super::pictures;
use crate::{
    characters::CharacterDefinition, items::ItemDefinition, monsters::MonsterDefinition,
    terrains::TerrainDefinition,
};
use mota_database::Detail;
use mota_details::{Details, ViewerDetails};

fn fields(value: &impl ViewerDetails) -> Vec<Detail> {
    let mut fields = Details::new();
    value.append(&mut fields);
    fields
        .into_iter()
        .map(|(name, value)| Detail::Field(name, value))
        .collect()
}

pub(super) fn terrain(d: &TerrainDefinition) -> Vec<Detail> {
    d.image()
        .map(pictures::original)
        .unwrap_or_else(|| vec![Detail::Field("外观", "无图片".into())])
}

pub(super) fn monster(d: &MonsterDefinition) -> Vec<Detail> {
    let mut details = pictures::frame(d.appearance);
    if let Some(clip) = d.idle {
        details.push(Detail::Field("待机动画", clip.name.into()));
    }
    details.push(Detail::Group("战斗属性".into(), fields(&d.stats)));
    details.push(Detail::Group("击败奖励".into(), fields(&d.reward)));
    details
}

pub(super) fn character(d: &CharacterDefinition) -> Vec<Detail> {
    let mut details = pictures::original(d.image);
    details.extend(fields(&d.stats));
    details
}

pub(super) fn item(d: &ItemDefinition) -> Vec<Detail> {
    let mut details = pictures::original(d.image);
    details.extend(fields(&d.effect));
    details
}
