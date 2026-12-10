//! token 到 GPUI 类型的桥接。
//!
//! `fluent-tokens` 刻意不依赖 GPUI,所以颜色/长度转换集中在这里:
//! 组件把 `Color` 交给 [`ColorExt::hsla`],把数值交给 [`edges`] / [`corners`]。

use fluent_tokens::Color;
use gpui::{
    AbsoluteLength, Corners, CornersRefinement, DefiniteLength, Edges, EdgesRefinement, Hsla,
    Pixels, Styled, px, rgba,
};

/// 把 token 层的 [`Color`] 转成 GPUI 的 `Hsla`。
pub trait ColorExt {
    fn hsla(self) -> Hsla;
}

impl ColorExt for Color {
    fn hsla(self) -> Hsla {
        let packed = ((self.r as u32) << 24)
            | ((self.g as u32) << 16)
            | ((self.b as u32) << 8)
            | self.a as u32;
        Hsla::from(rgba(packed))
    }
}

/// 四边等值的 padding / margin。
pub fn edges(all: f32) -> Edges<DefiniteLength> {
    let v: DefiniteLength = px(all).into();
    Edges {
        top: v,
        right: v,
        bottom: v,
        left: v,
    }
}

/// 上下与左右分别取值的 padding / margin。
pub fn edges_xy(vertical: f32, horizontal: f32) -> Edges<DefiniteLength> {
    let v: DefiniteLength = px(vertical).into();
    let h: DefiniteLength = px(horizontal).into();
    Edges {
        top: v,
        right: h,
        bottom: v,
        left: h,
    }
}

/// 四边等宽的描边。
pub fn border(all: f32) -> Edges<AbsoluteLength> {
    let v: AbsoluteLength = px(all).into();
    Edges {
        top: v,
        right: v,
        bottom: v,
        left: v,
    }
}

/// 四角等值的圆角。
///
/// 不用 `Corners::all`:它的泛型约束要求 `T: Add + Half`,而
/// `AbsoluteLength` 不实现这两个 trait。
pub fn corners(all: f32) -> Corners<AbsoluteLength> {
    let v: AbsoluteLength = px(all).into();
    Corners {
        top_left: v,
        top_right: v,
        bottom_right: v,
        bottom_left: v,
    }
}

/// 只设上圆角,用于选项卡、分组标题一类"上半圆"的形状。
pub fn corners_top(all: f32) -> Corners<AbsoluteLength> {
    let v: AbsoluteLength = px(all).into();
    let zero: AbsoluteLength = px(0.).into();
    Corners {
        top_left: v,
        top_right: v,
        bottom_right: zero,
        bottom_left: zero,
    }
}

/// 像素长度的简写,避免每处都 `px(...)`。
pub fn p(value: f32) -> Pixels {
    px(value)
}

// ---------------------------------------------------------------------------
// StyleRefinement 版本
//
// `StyleRefinement` 的边距/圆角字段是 `*Refinement` 类型(`Option` 包裹每一边)。
// 直接给它们赋值比调用 `refine` 更明确:后者存在自反 `Refineable` 实现导致
// 的方法解析歧义。
// ---------------------------------------------------------------------------

/// 四边等宽描边,用于直接写入 `StyleRefinement::border_widths`。
pub fn border_refinement(all: f32) -> EdgesRefinement<AbsoluteLength> {
    let v: AbsoluteLength = px(all).into();
    EdgesRefinement {
        top: Some(v),
        right: Some(v),
        bottom: Some(v),
        left: Some(v),
    }
}

/// 上下/左右内边距,用于直接写入 `StyleRefinement::padding`。
pub fn padding_refinement(vertical: f32, horizontal: f32) -> EdgesRefinement<DefiniteLength> {
    let v: DefiniteLength = px(vertical).into();
    let h: DefiniteLength = px(horizontal).into();
    EdgesRefinement {
        top: Some(v),
        right: Some(h),
        bottom: Some(v),
        left: Some(h),
    }
}

/// 四角等值圆角,用于直接写入 `StyleRefinement::corner_radii`。
pub fn corners_refinement(all: f32) -> CornersRefinement<AbsoluteLength> {
    let v: AbsoluteLength = px(all).into();
    CornersRefinement {
        top_left: Some(v),
        top_right: Some(v),
        bottom_right: Some(v),
        bottom_left: Some(v),
    }
}

/// 横纵间距,用于直接写入 `StyleRefinement::gap`。
pub fn gap_refinement(width: f32, height: f32) -> gpui::SizeRefinement<DefiniteLength> {
    gpui::SizeRefinement {
        width: Some(px(width).into()),
        height: Some(px(height).into()),
    }
}

/// builder 式的样式修改。
///
/// GPUI 的 `Styled::style()` 返回 `&mut StyleRefinement`,在 builder 链里无法
/// 直接使用;这个扩展把"就地修改"包成链式调用。
pub trait StyleBuilderExt: Styled + Sized {
    fn style_with(mut self, f: impl FnOnce(&mut gpui::StyleRefinement)) -> Self {
        f(self.style());
        self
    }
}

impl<T: Styled> StyleBuilderExt for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_packs_to_hsla_in_rgba_order() {
        let h = Color::rgb(0x0f, 0x6c, 0xbd).hsla();
        assert_eq!(h.a, 1.0);
        // GPUI 的 Hsla.h 是 0..=1 归一化,不是度数;蓝色约在 0.58(≈208°)。
        assert!(h.h > 0.5 && h.h < 0.75, "hue was {}", h.h);
    }

    #[test]
    fn edges_are_uniform() {
        let e = edges(12.0);
        assert_eq!(e.top, e.bottom);
        assert_eq!(e.left, e.right);
    }
}
