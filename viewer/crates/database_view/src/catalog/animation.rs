use super::Detail;
use super::pictures;
use mota_animation::{Animation, Frames, Layer, Repeat, Source};

pub(super) fn details(animation: &Animation) -> Vec<Detail> {
    let repeat = match animation.repeat {
        Repeat::Once => "播放一次",
        Repeat::Loop => "循环播放",
    };
    let mut details = vec![Detail::Field("播放方式", repeat.into())];
    match animation.frames {
        Frames::Atlas { atlas, .. } => {
            details.push(Detail::Field("图集", pictures::atlas_name(&atlas)));
            details.push(Detail::Animation {
                clip: *animation,
                describe: |layers| match layers[0].source {
                    Source::Atlas(frame) => pictures::cell(frame),
                    Source::Image(image) => pictures::original(image),
                },
            });
        }
        Frames::Composite(_) => {
            details.push(Detail::Field("图层顺序", "从底到顶".into()));
            details.push(Detail::Animation {
                clip: *animation,
                describe: |layers| layers.iter().enumerate().map(layer).collect(),
            });
        }
    }
    details
}

fn layer((index, layer): (usize, &Layer)) -> Detail {
    let mut fields = match layer.source {
        Source::Image(image) => pictures::original(image),
        Source::Atlas(frame) => pictures::frame(frame),
    };
    fields.push(Detail::Field(
        "偏移",
        format!("水平 {} px · 垂直 {} px", layer.offset.x, layer.offset.y),
    ));
    if let Some(size) = layer.size {
        fields.push(Detail::Field(
            "显示尺寸",
            format!("{} × {} px", size.x, size.y),
        ));
    }
    if layer.opacity != 255 {
        fields.push(Detail::Field(
            "不透明度",
            format!("{} / 255", layer.opacity),
        ));
    }
    Detail::Group(format!("图层 {}", index + 1), fields)
}
