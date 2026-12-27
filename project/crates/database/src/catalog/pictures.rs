use mota_atlas::{AtlasFrame, AtlasInfo};
use mota_database::Detail;
use mota_image::ImageInfo;

pub(super) fn original(image: ImageInfo) -> Vec<Detail> {
    vec![
        Detail::Picture(image, None),
        Detail::Field("图片素材", image.name.into()),
    ]
}

pub(super) fn atlas_name(info: &AtlasInfo) -> String {
    let layout = info.layout;
    format!(
        "{}（{} 行 {} 列）",
        info.image.name, layout.rows, layout.columns
    )
}

pub(super) fn atlas(info: &AtlasInfo) -> Vec<Detail> {
    let layout = info.layout;
    let mut details = original(info.image);
    details.extend([
        Detail::Field(
            "单帧尺寸",
            format!("{} × {} px", layout.frame_width, layout.frame_height),
        ),
        Detail::Field(
            "切分网格",
            format!("{} 行 {} 列", layout.rows, layout.columns),
        ),
    ]);
    details
}

pub(super) fn frame(frame: AtlasFrame) -> Vec<Detail> {
    let mut details = cell(frame);
    details.push(Detail::Field("图集", atlas_name(&frame.atlas)));
    details
}

pub(super) fn cell(frame: AtlasFrame) -> Vec<Detail> {
    match (frame.cell(), frame.region()) {
        (Some(cell), Some(rect)) => vec![
            Detail::Picture(frame.atlas.image, Some(rect)),
            Detail::Field(
                "取帧位置",
                format!("第 {} 行第 {} 列", cell.y + 1, cell.x + 1),
            ),
        ],
        _ => vec![Detail::Field(
            "取帧位置",
            format!("帧索引 {} 越界", frame.index),
        )],
    }
}
