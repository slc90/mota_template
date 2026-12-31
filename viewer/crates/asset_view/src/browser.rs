use crate::{music, pictures, player, sounds};
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::{
    tabs::{WidgetryTab, WidgetryTabs, WidgetryTabsPlugin},
    text::WidgetryText,
};
use mota_audio::{MusicGroup, SoundGroup};

/// 安装素材查看所需的控件和交互。
pub struct AssetViewPlugin;

impl Plugin for AssetViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(WidgetryTabsPlugin);
        pictures::install(app);
        player::install(app);
        sounds::install(app);
    }
}

fn tab(label: &'static str, page: impl Scene) -> Box<dyn Scene> {
    let header: Box<dyn Scene> = Box::new(bsn! {
        Name(label) Node {min_width:px(96),justify_content:JustifyContent::Center}
        Children [Text(label) WidgetryText TextFont {font_size:FontSize::Px(16.)} Pickable::IGNORE]
    });
    let content: Box<dyn Scene> = Box::new(page);
    Box::new(bsn! { @WidgetryTab { @header:{Some(header)}, @content:{Some(content)} } })
}

/// 在工作区挂载素材页，各选项卡保留独立的浏览状态。
pub fn mount(
    world: &mut World,
    parent: Entity,
    music: MusicGroup,
    sounds: SoundGroup,
    voices: SoundGroup,
) -> Result {
    let (model, first) = pictures::model(world);
    let tabs = vec![
        tab("图片", pictures::page(model)),
        tab("音乐", music::page()),
        tab("音效", sounds::page::<sounds::Effects>("SoundPage")),
        tab("语音", sounds::page::<sounds::Voices>("VoicePage")),
    ];
    let root = world
        .spawn_scene(bsn! {
            Name("AssetBrowser")
            @WidgetryTabs { @children:{Some(Box::new(bsn_list!{ {tabs} }) as Box<dyn SceneList>)} }
            Node { width:percent(100),height:percent(100) }
        })?
        .id();
    world.entity_mut(parent).add_child(root);
    pictures::open(world, first)?;
    music::populate(world, music)?;
    sounds::populate::<sounds::Effects>(world, sounds)?;
    sounds::populate::<sounds::Voices>(world, voices)
}
