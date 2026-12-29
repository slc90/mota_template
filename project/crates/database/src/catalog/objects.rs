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
    details.push(Detail::Group(
        "战斗属性".into(),
        fields(&d.health)
            .into_iter()
            .chain(fields(&d.attack))
            .chain(fields(&d.defense))
            .collect(),
    ));
    details.push(Detail::Group("击败奖励".into(), fields(&d.reward)));
    if let Some(info) = d.info {
        for special in info.specials {
            details.push(Detail::Field(special.name, special.effect.into()));
        }
        if let Some(description) = info.description {
            details.push(Detail::Field("描述", description.into()));
        }
    }
    details
}

pub(super) fn character(d: &CharacterDefinition) -> Vec<Detail> {
    let mut details = pictures::original(d.image);
    details.push(Detail::Field("每格耗时", format!("{} 毫秒", d.duration.0)));
    details.extend(fields(&d.level));
    details.extend(fields(&d.health));
    details.extend(fields(&d.attack));
    details.extend(fields(&d.defense));
    details.extend(fields(&d.shield));
    details.extend(fields(&d.experience));
    details.extend(fields(&d.gold));
    details
}

pub(super) fn item(d: &ItemDefinition) -> Vec<Detail> {
    let mut details = pictures::original(d.image);
    details.extend(fields(&d.effect));
    details
}
