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
//! 说明:Fluent 的 Spinner 是"缺口圆弧匀速旋转"。gpui 的 `Transformation::rotate`
//! 只作用于 SVG,普通元素无法旋转,所以这里用**圆环的透明度脉动**表达"正在进行中"。
//! 要做真正的旋转,需要改成 canvas 画弧 —— 记在待办里。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    Animation, AnimationExt as _, App, FontWeight, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, px,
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

        // 圆环:用边框画出,半径取满。
        let ring = div()
            .style_with(move |s| {
                s.size.width = Some(px(diameter).into());
                s.size.height = Some(px(diameter).into());
                s.corner_radii = fluent_base::corners_refinement(diameter / 2.0);
                s.border_widths = fluent_base::border_refinement(2.0);
                s.border_color = Some(brand);
            })
            .with_animation(
                "fluent-spinner-pulse",
                Animation::new(Duration::from_millis(900)).repeat(),
                |el, delta| {
                    // 0.25 → 1.0 → 0.25 的呼吸;表达"正在进行中"。
                    let wave = (delta * std::f32::consts::PI * 2.0).sin().abs();
                    el.opacity(0.25 + 0.75 * wave)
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
