use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::window::WidgetryWindowTitle;
use mota_image::{ImageInfo, LoadedImages, items::YELLOW_KEY};

pub(super) const TITLE: &str = "魔塔";
const INK: Color = Color::srgb_u8(15, 20, 36);
const GOLD: Color = Color::srgb_u8(255, 214, 129);

#[derive(Component)]
pub(super) struct TitleImage(ImageInfo);

/// 装饰节点都忽略拾取，让下方的标题栏继续接收拖动。
pub(super) fn content() -> impl SceneList {
    bsn_list! {
        Node {
            width: percent(100), height: percent(100),
            padding: UiRect::left(px(12)), column_gap: px(8),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::top_left(px(8)),
        }
        BackgroundColor(INK) Pickable::IGNORE
        Children [
            template(|_| Ok(TitleImage(YELLOW_KEY)))
            Node { width: px(24), height: px(24) } Pickable::IGNORE--
            WidgetryWindowTitle TextFont { font_size: FontSize::Px(18.) }
            TextColor(GOLD) Pickable::IGNORE
        ]
    }
}

/// 窗口在 PreStartup 创建，等工程图片加载后再挂上原图句柄。
pub(super) fn load_images(
    mut commands: Commands,
    images: Res<LoadedImages>,
    icons: Query<(Entity, &TitleImage)>,
) -> Result {
    for (entity, icon) in &icons {
        let image = images
            .image(icon.0)
            .ok_or_else(|| format!("标题栏图片未加载：{}", icon.0.image.path))?;
        commands
            .entity(entity)
            .insert(ImageNode::new(image.clone()));
    }
    Ok(())
}
