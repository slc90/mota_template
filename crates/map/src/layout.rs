use crate::MapSize;
use bevy::prelude::*;
use std::ops::RangeInclusive;

pub trait Axis {
    fn range(self) -> RangeInclusive<u32>;
}

impl Axis for u32 {
    fn range(self) -> RangeInclusive<u32> {
        self..=self
    }
}

impl Axis for RangeInclusive<u32> {
    fn range(self) -> RangeInclusive<u32> {
        self
    }
}

/// 将单点、水平或竖直线段、矩形统一展开为逐行排列的坐标。
pub fn positions((x, y): (impl Axis, impl Axis)) -> impl Iterator<Item = (u32, u32)> {
    let xs = x.range();
    y.range().flat_map(move |y| xs.clone().map(move |x| (x, y)))
}

/// 每条放置指令保留一批同类型的 BSN 子场景，按书写顺序组合。
pub struct Layout {
    size: MapSize,
    batches: Vec<Box<dyn SceneList>>,
}

impl Layout {
    /// 创建指定宽高的空白布局。
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: MapSize { width, height },
            batches: Vec::new(),
        }
    }

    /// 遍历整张地图或只遍历边界，每个格子最多生成一次。
    pub fn cells(&self, border: bool) -> impl Iterator<Item = (u32, u32)> + use<> {
        let MapSize { width, height } = self.size;
        (0..height).flat_map(move |y| {
            (0..width)
                .filter(move |&x| !border || x == 0 || y == 0 || x + 1 == width || y + 1 == height)
                .map(move |x| (x, y))
        })
    }

    /// 为每个坐标独立创建一个对象实例。
    pub fn place<S: Scene>(
        &mut self,
        points: impl IntoIterator<Item = (u32, u32)>,
        scene: impl Fn((u32, u32)) -> S,
    ) {
        self.batches
            .push(Box::new(points.into_iter().map(scene).collect::<Vec<_>>()));
    }

    /// 将全部对象按原顺序挂到携带地图尺寸的根实体上。
    pub fn finish(self) -> Box<dyn Scene> {
        let MapSize { width, height } = self.size;
        let children = self.batches;
        Box::new(bsn! { MapSize {width: width, height: height} Children [{children}] })
    }
}

/// 将铺满、边框、单点、坐标列表和闭区间放置展开成一张 BSN 地图。
/// 在坐标后用花括号追加单个实例的 BSN 组件。
#[macro_export]
macro_rules! map {
    (size: ($w:expr, $h:expr), $($op:ident $($name:ident)? () $(at $point:tt)? $({$($extra:tt)*})?;)*) => {{
        let mut layout = $crate::Layout::new($w, $h);
        $(
            $crate::map!(@place layout, $op $($name)? $(at $point)? { $($($extra)*)? });
        )*
        layout.finish()
    }};
    (@place $l:ident, fill $name:ident $extra:tt) => {
        $crate::map!(@batch $l, $name, $l.cells(false), $extra);
    };
    (@place $l:ident, border $name:ident $extra:tt) => {
        $crate::map!(@batch $l, $name, $l.cells(true), $extra);
    };
    (@place $l:ident, $name:ident at [$($p:expr),* $(,)?] $extra:tt) => {
        $crate::map!(@batch $l, $name, [$($p),*], $extra);
    };
    (@place $l:ident, $name:ident at $p:tt $extra:tt) => {
        $crate::map!(@batch $l, $name, $crate::positions($p), $extra);
    };
    (@batch $l:ident, $name:ident, $points:expr, {$($extra:tt)*}) => {{
        use $crate::GridPosition;
        use bevy::prelude::bsn;
        $l.place($points, |(x, y)| {
            bsn! { @$name() GridPosition { x: x, y: y } $($extra)* }
        });
    }};
}
