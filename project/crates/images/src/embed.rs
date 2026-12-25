// 图片目录由整个魔塔工程共享，素材标识只保留图片目录内的相对路径。
macro_rules! embed_image {
    ($path:literal) => {
        mota_image::embed_image!(root = "../../assets/images", $path)
    };
}

pub(crate) use embed_image;
