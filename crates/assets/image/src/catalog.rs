use mota_group::{Group, GroupEntry};

/// 将工作区根目录的 `assets/images/` 下的图片嵌入程序，同时保留相对路径。
///
/// 例如 `embed_image!("items/yellow_key.png")`。可用 `root` 指定相对于 crate 的图片目录，
/// 例如 `embed_image!(root = "../../assets/images", "items/yellow_key.png")`。
#[macro_export]
macro_rules! embed_image {
    ($path:literal $(,)?) => {
        $crate::embed_image!(root = "../../../assets/images", $path)
    };
    (root = $root:literal, $path:literal $(,)?) => {
        $crate::EmbeddedImage {
            path: $path,
            bytes: include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $root, "/", $path)),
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

/// 按工程定义的浏览顺序组织所有原图。
pub type ImageGroup = Group<ImageInfo>;

impl From<ImageInfo> for GroupEntry<ImageInfo> {
    fn from(info: ImageInfo) -> Self {
        Self::Item(info)
    }
}
