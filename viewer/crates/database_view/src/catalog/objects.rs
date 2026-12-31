use super::Detail;
use super::pictures;
use mota_characters::CharacterDefinition;
use mota_details::{Details, ViewerDetails};
use mota_items::ItemDefinition;
use mota_monsters::{MonsterDefinition, MonsterPhase};
use mota_shops::ShopDefinition;
use mota_terrains::TerrainDefinition;

fn fields(value: &impl ViewerDetails) -> Vec<Detail> {
    let mut fields = Details::new();
    value.append(&mut fields);
    fields
        .into_iter()
        .map(|(name, value)| Detail::Field(name, value))
        .collect()
}

pub(super) fn terrain(d: &TerrainDefinition) -> Vec<Detail> {
    if let TerrainDefinition::Device(kind, active) = *d {
        let mut details = pictures::original(kind.image(active));
        if let mota_terrains::Mechanism::Spikes(damage) = kind {
            details.push(Detail::Field("踩中伤害", damage.to_string()));
        }
        details.push(Detail::Group(
            "切换后".into(),
            pictures::original(kind.image(!active)),
        ));
        return details;
    }
    d.image()
        .map(pictures::original)
        .unwrap_or_else(|| vec![Detail::Field("外观", "无图片".into())])
}

pub(super) fn monster(d: &MonsterDefinition) -> Vec<Detail> {
    let mut details = if d.following.is_empty() {
        phase(&d.first)
    } else {
        std::iter::once(&d.first)
            .chain(d.following)
            .enumerate()
            .map(|(i, value)| Detail::Group(format!("第 {} 阶段", i + 1), phase(value)))
            .collect()
    };
    details.push(Detail::Group("击败奖励".into(), fields(&d.reward)));
    details
}

fn phase(d: &MonsterPhase) -> Vec<Detail> {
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
    if let Some(info) = d.info {
        for special in info.specials {
            details.push(Detail::Field(special.name(), special.effect(&info)));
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
    for (level, reward) in d.progression() {
        let mut entries = vec![Detail::Field("累计经验", reward.required.0.to_string())];
        for (name, gain) in [
            ("生命", reward.health.0),
            ("攻击", reward.attack.0),
            ("防御", reward.defense.0),
            ("护盾", reward.shield.0),
        ] {
            if gain > 0 {
                entries.push(Detail::Field(name, format!("+{gain}")));
            }
        }
        details.push(Detail::Group(format!("升到 {} 级", level.0), entries));
    }
    details
}

pub(super) fn item(d: &ItemDefinition) -> Vec<Detail> {
    let mut details = pictures::original(d.image);
    details.extend(fields(&d.effect));
    details
}

pub(super) fn shop(d: &ShopDefinition) -> Vec<Detail> {
    let mut details = pictures::frame(d.appearance);
    details.extend([
        Detail::Field("首次购买", format!("{} 金币", d.first_price)),
        Detail::Field("每次购买后", format!("全塔涨价 {} 金币", d.price_step)),
    ]);
    details.extend(
        d.offers
            .map(|offer| Detail::Field("可选提升", offer.to_string())),
    );
    details
}

pub(super) fn merchant(d: &mota_shops::Merchant) -> Vec<Detail> {
    let mut details = pictures::frame(d.appearance);
    for goods in d.goods {
        for (label, price) in [("玩家买入", goods.buy), ("玩家卖出", goods.sell)] {
            if let Some(price) = price {
                details.push(Detail::Field(
                    label,
                    format!("{}  {price} 金币", goods.item.image.name),
                ));
            }
        }
    }
    details
}
