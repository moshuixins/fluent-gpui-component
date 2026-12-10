//! Fluent 2 加载指示器。
//!
//! 属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `size` | tiny / extra-small / small / medium(默认)/ large / extra-large / huge |
//! | `label` | 圆环旁的可选文本 |
//! | `label_position` | after(默认)/ below |
//!
//! 圆弧用 `canvas` 绘制(270° 的缺口环),角度由 `with_animation` 驱动 ——
//! 这是 gpui 里做旋转动画的可行路径:普通元素没有旋转变换,但 canvas 的 paint
//! 回调每次都能拿到最新进度,重画即可。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    Animation, AnimationExt as _, App, FontWeight, IntoElement, ParentElement, PathBuilder,
    Pixels, Point, RenderOnce, SharedString, Styled, Window, canvas, div, point, px,
};
use std::time::Duration;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerSize {
    Tiny,
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
    Huge,
}

impl SpinnerSize {
    pub const fn px(self) -> f32 {
        match self {
            SpinnerSize::Tiny => 16.0,
            SpinnerSize::ExtraSmall => 20.0,
            SpinnerSize::Small => 24.0,
            SpinnerSize::Medium => 28.0,
            SpinnerSize::Large => 32.0,
            SpinnerSize::ExtraLarge => 36.0,
            SpinnerSize::Huge => 44.0,
        }
    }
}

/// 标签位置。对应 Fluent 的 `labelPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerLabelPosition {
    #[default]
    After,
    Below,
}


/// 在给定边界内构造一段 270° 的圆弧(顺时针,带缺口),作为 Spinner 的环。
fn arc_path(bounds: gpui::Bounds<Pixels>, start_degrees: f32, stroke: Pixels) -> Option<gpui::Path> {
    let center = bounds.center();
    let radius = (bounds.size.width.min(bounds.size.height) - stroke) / 2.0;
    let at = |deg: f32| -> Point<Pixels> {
        let rad = deg.to_radians();
        point(
            center.x + radius * rad.cos(),
            center.y + radius * rad.sin(),
        )
    };

    let mut builder = PathBuilder::stroke(stroke);
    builder.move_to(at(start_degrees));
    // 270° 分三段 90° 的弧,避免 single arc 的歧义。
    for step in 1..=3 {
        let deg = start_degrees + step as f32 * 90.0;
        builder.arc_to(point(radius, radius), px(0.0), false, true, at(deg));
    }
    builder.build().ok()
}

/// Fluent 加载指示器。
#[derive(IntoElement)]
pub struct Spinner {
    size: SpinnerSize,
    label: Option<SharedString>,
    label_position: SpinnerLabelPosition,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: SpinnerSize::Medium,
            label: None,
            label_position: SpinnerLabelPosition::After,
        }
    }

    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn label_position(mut self, position: SpinnerLabelPosition) -> Self {
        self.label_position = position;
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

fn label_text(text: SharedString, theme: &Theme) -> impl IntoElement {
    let metrics = TextRole::Body1.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(metrics.size()))
        .line_height(px(metrics.line_height()))
        .font_weight(FontWeight::from(metrics.weight.value() as f32))
        .text_color(theme.colors.neutral_foreground_1.hsla())
        .child(text)
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let diameter = self.size.px();
        let brand = theme.colors.brand_background.hsla();

        let stroke = px(2.0);

        // 圆环:canvas 里画 270° 弧,角度由动画进度驱动 —— 这就是 gpui 里
        // 做旋转的可行方式(普通元素没有旋转变换)。
        let ring = div()
            .style_with(move |s| {
                s.size.width = Some(px(diameter).into());
                s.size.height = Some(px(diameter).into());
            })
            .with_animation(
                "fluent-spinner-rotate",
                Animation::new(Duration::from_millis(900)).repeat(),
                move |el, delta| {
                    // 每次进度变化都重建 canvas:它按新角度重画圆弧。
                    // canvas 默认按内容定尺寸(它没有内容),必须显式撑满父容器,
                    // 否则 bounds 极小,画出来的弧就"特别小"。
                    el.child(canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            if let Some(path) = arc_path(bounds, delta * 360.0, stroke) {
                                window.paint_path(path, brand);
                            }
                        },
                    ).size_full())
                },
            );

        let horizontal = self.label_position == SpinnerLabelPosition::After;
        let mut container = div().flex();
        container = if horizontal {
            container.flex_row().items_center()
        } else {
            container.flex_col().items_center()
        };
        container = container
            .style_with(move |s| s.gap = gap_refinement(8.0, 6.0))
            .child(ring);

        match self.label {
            Some(text) => container.child(label_text(text, &theme)),
            None => container,
        }
    }
}
