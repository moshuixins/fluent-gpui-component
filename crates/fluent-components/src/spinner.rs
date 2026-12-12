//! Fluent 2 加载指示器。
//!
//! 属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `size` | extra-tiny / tiny / extra-small / small / medium(默认)/ large / extra-large / huge |
//! | `appearance` | brand(默认)/ inverted |
//! | `label` | 圆环旁的可选文本 |
//! | `label_position` | after(默认)/ below |
//!
//! 尺寸与线宽对齐 React v9 (`useSpinnerStyles`):
//! 16 / 20 / 24 / 28 / 32 / 36 / 40 / 44 px,
//! 线宽 2px(≤small)、3px(medium..extra-large)、4px(huge)。
//!
//! 圆弧用 `canvas` 绘制(270° 的缺口环),角度由 `with_animation` 驱动 ——
//! 这是 gpui 里做旋转动画的可行路径:普通元素没有旋转变换,但 canvas 的 paint
//! 回调每次都能拿到最新进度,重画即可。
//!
//! Fluent 的实际动画是「整环匀速旋转 + 尾部弧长在 30°..255° 之间往返扩张」
//! (1.5s,linear)。这里按同一节奏近似:旋转 360°·t,弧长 30° + 225°·sin(πt)。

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
    ExtraTiny,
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
            SpinnerSize::ExtraTiny => 16.0,
            SpinnerSize::Tiny => 20.0,
            SpinnerSize::ExtraSmall => 24.0,
            SpinnerSize::Small => 28.0,
            SpinnerSize::Medium => 32.0,
            SpinnerSize::Large => 36.0,
            SpinnerSize::ExtraLarge => 40.0,
            SpinnerSize::Huge => 44.0,
        }
    }

    /// 线宽:`strokeWidthThick` 2 / `strokeWidthThicker` 3 / `strokeWidthThickest` 4。
    pub const fn stroke(self) -> f32 {
        match self {
            SpinnerSize::ExtraTiny
            | SpinnerSize::Tiny
            | SpinnerSize::ExtraSmall
            | SpinnerSize::Small => 2.0,
            SpinnerSize::Medium | SpinnerSize::Large | SpinnerSize::ExtraLarge => 3.0,
            SpinnerSize::Huge => 4.0,
        }
    }

    /// 标签字阶:≤small 用 body1,medium..extra-large 用 subtitle2,huge 用 subtitle1。
    const fn label_role(self) -> TextRole {
        match self {
            SpinnerSize::ExtraTiny
            | SpinnerSize::Tiny
            | SpinnerSize::ExtraSmall
            | SpinnerSize::Small => TextRole::Body1,
            SpinnerSize::Medium | SpinnerSize::Large | SpinnerSize::ExtraLarge => {
                TextRole::Subtitle2
            }
            SpinnerSize::Huge => TextRole::Subtitle1,
        }
    }
}

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerAppearance {
    #[default]
    Brand,
    /// 放在品牌色底上使用:轨道与文字转白。
    Inverted,
}

/// 标签位置。对应 Fluent 的 `labelPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerLabelPosition {
    /// 标签在圆环上方。
    Above,
    /// 标签在圆环右侧(默认)。
    #[default]
    After,
    /// 标签在圆环下方。
    Below,
}

/// 在给定边界内构造一段圆弧(顺时针),按 ≤90° 分段,避免单段弧的歧义。
fn arc_path(
    bounds: gpui::Bounds<Pixels>,
    start_degrees: f32,
    sweep_degrees: f32,
    stroke: Pixels,
) -> Option<gpui::Path> {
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
    let mut remaining = sweep_degrees;
    let mut deg = start_degrees;
    while remaining > 0.0 {
        let step = remaining.min(90.0);
        deg += step;
        builder.arc_to(point(radius, radius), px(0.0), false, true, at(deg));
        remaining -= step;
    }
    builder.build().ok()
}

/// Fluent 加载指示器。
#[derive(IntoElement)]
pub struct Spinner {
    size: SpinnerSize,
    appearance: SpinnerAppearance,
    label: Option<SharedString>,
    label_position: SpinnerLabelPosition,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: SpinnerSize::Medium,
            appearance: SpinnerAppearance::Brand,
            label: None,
            label_position: SpinnerLabelPosition::After,
        }
    }

    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    pub fn appearance(mut self, appearance: SpinnerAppearance) -> Self {
        self.appearance = appearance;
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

fn label_text(text: SharedString, role: TextRole, color: gpui::Hsla, theme: &Theme) -> impl IntoElement {
    let metrics = role.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(metrics.size()))
        .line_height(px(metrics.line_height()))
        .font_weight(FontWeight::from(metrics.weight.value() as f32))
        .text_color(color)
        .child(text)
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let diameter = self.size.px();
        let stroke = px(self.size.stroke());

        // 轨道是品牌色阶的浅色整环,前景是深色弧段(React 用 mask + conic 实现)。
        let (track_color, arc_color, label_color) = match self.appearance {
            SpinnerAppearance::Brand => (
                theme.colors.brand_stroke_2.hsla(),
                theme.colors.brand_stroke_1.hsla(),
                theme.colors.neutral_foreground_1.hsla(),
            ),
            SpinnerAppearance::Inverted => (
                if theme.is_high_contrast() {
                    theme.colors.neutral_foreground_disabled
                } else {
                    theme.colors.neutral_foreground_on_brand.alpha(0.2)
                }
                .hsla(),
                theme.colors.neutral_foreground_on_brand.hsla(),
                theme.colors.neutral_foreground_on_brand.hsla(),
            ),
        };

        // 圆环:canvas 里画整环 + 旋转的弧段,角度由动画进度驱动 —— 这就是
        // gpui 里做旋转的可行方式(普通元素没有旋转变换)。
        let ring = div()
            .style_with(move |s| {
                s.size.width = Some(px(diameter).into());
                s.size.height = Some(px(diameter).into());
            })
            .with_animation(
                "fluent-spinner-rotate",
                Animation::new(Duration::from_millis(1500)).repeat(),
                move |el, delta| {
                    // 每次进度变化都重建 canvas:它按新角度重画圆弧。
                    // canvas 默认按内容定尺寸(它没有内容),必须显式撑满父容器,
                    // 否则 bounds 极小,画出来的弧就"特别小"。
                    el.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                // 整环轨道。
                                if let Some(track) = arc_path(bounds, 0.0, 360.0, stroke) {
                                    window.paint_path(track, track_color);
                                }
                                // 前景弧:整环旋转 360°·t,弧长在 30°..255° 往返。
                                let sweep = 30.0 + 225.0 * (std::f32::consts::PI * delta).sin();
                                if let Some(arc) =
                                    arc_path(bounds, delta * 360.0, sweep, stroke)
                                {
                                    window.paint_path(arc, arc_color);
                                }
                            },
                        )
                        .size_full(),
                    )
                },
            );

        let mut label_el = self.label.map(|text| {
            label_text(text, self.size.label_role(), label_color, &theme).into_any_element()
        });
        let mut container = div()
            .flex()
            .style_with(move |s| s.gap = gap_refinement(8.0, 8.0));
        container = match self.label_position {
            SpinnerLabelPosition::After => {
                container.flex_row().items_center().child(ring)
            }
            SpinnerLabelPosition::Below => {
                container.flex_col().items_center().child(ring)
            }
            // Fluent 的 above:标签在上,圆环在下。
            SpinnerLabelPosition::Above => {
                let mut c = container.flex_col().items_center();
                if let Some(label) = label_el.take() {
                    c = c.child(label);
                }
                c.child(ring)
            }
        };
        match (self.label_position, label_el) {
            (SpinnerLabelPosition::Above, _) => container,
            (_, Some(label)) => container.child(label),
            (_, None) => container,
        }
    }
}
