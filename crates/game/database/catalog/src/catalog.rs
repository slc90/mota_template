use crate::animations::ANIMATIONS;
use mota_animation::Animation;
use mota_atlas::{ATLASES, AtlasInfo};
use mota_characters::{CharacterDefinition, Maiden, Warrior};
use mota_items::*;
use mota_monsters::*;
use mota_object::DatabaseObject;
use mota_shops::{GoldShop, Merchant, RedMerchant, ShopDefinition};
use mota_terrains::*;

/// 保留每个分类的定义类型和条目顺序。
pub enum Section {
    /// 地形。
    Terrain(Category<TerrainDefinition>),
    /// 怪物。
    Monster(Category<MonsterDefinition>),
    /// 道具。
    Item(Category<ItemDefinition>),
    /// 角色。
    Character(Category<CharacterDefinition>),
    /// 剧情人物。
    Npc(Category<mota_characters::Npc>),
    /// 商店。
    Shop(Category<ShopDefinition>),
    /// 物品商店。
    Merchant(Category<Merchant>),
    /// 图集。
    Atlas(Category<AtlasInfo>),
    /// 动画。
    Animation(Category<Animation>),
}

/// 工程按浏览顺序排列的分类。
pub type Database = Vec<Section>;

/// 一组可按相同方式读取的定义。
pub struct Category<D> {
    /// 分类名称。
    pub name: &'static str,
    /// 分类中的定义。
    pub definitions: Vec<D>,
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
}

/// 按制作者指定的顺序提供所有分类，包括未在地图中使用的对象。
pub fn database() -> Database {
    vec![
        Section::Terrain(
            Category::new("地形", [])
                .object::<Floor>()
                .object::<Wall>()
                .object::<DarkWall>()
                .object::<IceWall>()
                .object::<DarkIce>()
                .object::<Lava>()
                .object::<DarkLava>()
                .object::<PortalWall>()
                .object::<Net>()
                .object::<BlueDoor>()
                .object::<RedDoor>()
                .object::<GreenDoor>()
                .object::<IronDoor>()
                .object::<Plate>()
                .object::<Switch>()
                .object::<Gate>()
                .object::<CorridorSpikes>()
                .object::<Stairs>()
                .object::<YellowDoor>()
                .object::<StoryTrigger>(),
        ),
        Section::Monster(
            Category::new("怪物", [])
                .object::<GreenSlime>()
                .object::<SturdyGreenSlime>()
                .object::<MaskedSlime>()
                .object::<ToxicSlime>()
                .object::<WatcherSlime>()
                .object::<WardSlime>()
                .object::<TwinSlime>()
                .object::<PhoenixSlime>()
                .object::<ShiftingSlime>()
                .object::<RockSlime>()
                .object::<MirrorSlime>()
                .object::<BloodSlime>()
                .object::<HexSlime>()
                .object::<BlastSlime>()
                .object::<FlameSlime>()
                .object::<Bat>()
                .object::<Dragon>()
                .object::<SealDragon>(),
        ),
        Section::Item(
            Category::new("道具", [])
                .object::<YellowKey>()
                .object::<RedPotion>()
                .object::<IronSword>()
                .object::<FrostSword>()
                .object::<IronShield>()
                .object::<Pickaxe>()
                .object::<IcePick>()
                .object::<FrostBadge>()
                .object::<Earthquake>()
                .object::<DoorWand>()
                .object::<MasterKey>()
                .object::<Bomb>()
                .object::<HolyHammer>()
                .object::<DivineSword>()
                .object::<SymmetryFlyer>()
                .object::<Ascender>()
                .object::<Descender>()
                .object::<Antidote>()
                .object::<WeaknessCure>()
                .object::<SlownessCure>()
                .object::<CurseCure>()
                .object::<BlueGem>()
                .object::<Detector>()
                .object::<HolyCross>()
                .object::<LuckyCoin>()
                .object::<DragonDagger>()
                .object::<Teleporter>(),
        ),
        Section::Character(
            Category::new("角色", [])
                .object::<Warrior>()
                .object::<Maiden>(),
        ),
        Section::Npc(Category::new("剧情人物", []).object::<mota_characters::Guard>()),
        Section::Shop(Category::new("商店", []).object::<GoldShop>()),
        Section::Merchant(Category::new("物品商店", []).object::<RedMerchant>()),
        Section::Atlas(Category::new("图集", ATLASES.iter().copied())),
        Section::Animation(Category::new("动画", ANIMATIONS.iter().copied())),
    ]
}
