use bevy::prelude::Resource;

/// 将调用方 crate 的 `assets/images/` 下的图片嵌入程序，同时保留相对路径。
///
/// 例如 `embed_image!("items/yellow_key.png")`。
#[macro_export]
macro_rules! embed_image {
    ($path:literal $(,)?) => {
        $crate::EmbeddedImage {
            path: $path,
            bytes: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/images/",
                $path
            )),
        }
    };
}

/// 编译期嵌入的原始文件。相对路径是图片在工程内的唯一标识。
#[derive(Clone, Copy)]
pub struct EmbeddedImage {
    /// 相对于工程 `assets/images/` 的路径，例如 `items/yellow_key.png`。
    pub path: &'static str,
    /// 编译期嵌入的文件原始字节，启动时解码为图片。
    pub bytes: &'static [u8],
}

/// 静态图片。名称只用于展示，可以重名。
#[derive(Clone, Copy)]
pub struct ImageInfo {
    /// 素材树中显示的图片名称。
    pub name: &'static str,
    /// 作为静态外观整张显示的图片。
    pub image: EmbeddedImage,
}

impl AsRef<EmbeddedImage> for ImageInfo {
    fn as_ref(&self) -> &EmbeddedImage {
        &self.image
    }
}

/// 无间距的规则图集，帧从左到右、从上到下排列。
///
/// 例如，128 × 64 像素的图片按 32 × 32 像素切分，得到 4 列、2 行，共 8 帧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasLayout {
    /// 单帧宽度，单位为像素。
    pub frame_width: u32,
    /// 单帧高度，单位为像素。
    pub frame_height: u32,
    /// 图集的列数，即每行包含的帧数。
    pub columns: u32,
    /// 图集的行数，即每列包含的帧数。
    pub rows: u32,
}

/// 图集作为场景使用时显示第一帧。用 [`AtlasInfo::frame`] 指定其他帧。
#[derive(Clone, Copy)]
pub struct AtlasInfo {
    /// 素材树中显示的图集名称。
    pub name: &'static str,
    /// 包含全部帧的原图。
    pub image: EmbeddedImage,
    /// 切分规则。所有帧拼成的矩形必须恰好覆盖原图。
    pub layout: AtlasLayout,
}

impl AsRef<EmbeddedImage> for AtlasInfo {
    fn as_ref(&self) -> &EmbeddedImage {
        &self.image
    }
}

/// 图片素材树。根分组作为资源注册，条目顺序即浏览顺序。
#[derive(Resource, Default)]
pub struct ImageGroup {
    /// 素材树中显示的分组名称，与磁盘目录无关。
    pub name: &'static str,
    /// 当前分组的直接子项，按显示顺序排列。
    pub entries: Vec<ImageEntry>,
}

/// 分组与素材可以在同一层混排。
pub enum ImageEntry {
    /// 独立显示的静态图片。
    Image(ImageInfo),
    /// 按规则网格切分为多帧的图片。
    Atlas(AtlasInfo),
    /// 可继续包含图片、图集和子分组的分组。
    Group(ImageGroup),
}
