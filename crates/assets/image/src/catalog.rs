use mota_group::{Group, GroupEntry};

/// 静态图片。名称只用于展示，可以重名。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ImageInfo {
    /// 素材树中显示的图片名称。
    pub name: &'static str,
    /// 相对于 assets/images 的原图路径。
    pub path: &'static str,
}

/// 按工程定义的浏览顺序组织所有原图。
pub type ImageGroup = Group<ImageInfo>;

impl From<ImageInfo> for GroupEntry<ImageInfo> {
    fn from(info: ImageInfo) -> Self {
        Self::Item(info)
    }
}
