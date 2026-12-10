//! Fluent 2 骨架占位。
//!
//! 属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | neutral(默认)/ accent |
//! | `width` / `height` | 占位块尺寸 |
//! | `shape` | rectangle(默认)/ circle / text |
//!
//! Fluent 的骨架块带 shimmer 扫光。gpui 的 `linear_gradient` 只有两个色标
//! (没有 stop 位置),所以这里动画的是**渐变角度**:高光方向持续旋转,在宽条
//! 形状上观感即为扫过。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement};
use fluent_tokens::{Color, mix};
use fluent_tokens::Radius;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, IntoElement, RenderOnce, Window, div, linear_color_stop,
    linear_gradient, px,
};

/// 填充外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SkeletonAppearance {
    #[default]
    Neutral,
    Accent,
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SkeletonShape {
    #[default]
    Rectangle,
    Circle,
    Text,
}

/// Fluent 骨架占位。
#[derive(IntoElement)]
pub struct Skeleton {
    appearance: SkeletonAppearance,
    shape: SkeletonShape,
    width: Option<f32>,
    height: Option<f32>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            appearance: SkeletonAppearance::Neutral,
            shape: SkeletonShape::Rectangle,
            width: None,
            height: None,
        }
    }

    pub fn appearance(mut self, appearance: SkeletonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn shape(mut self, shape: SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let fill = match self.appearance {
            SkeletonAppearance::Neutral => theme.colors.neutral_background_6,
            SkeletonAppearance::Accent => theme.colors.brand_background_2,
        };

        // 形状决定圆角与默认尺寸。
        let (radius, default_height) = match self.shape {
            SkeletonShape::Rectangle => (theme.radius(Radius::Medium), 16.0),
            SkeletonShape::Circle => (theme.radius(Radius::Circular), 32.0),
            SkeletonShape::Text => (theme.radius(Radius::Small), 12.0),
        };
        let height = self.height.unwrap_or(default_height);
        let width = self.width;

        let base = fill.hsla();
        let highlight = mix(fill, Color::WHITE, 0.45).hsla();

        div()
            .style_with(move |s| {
                s.corner_radii = corners_refinement(radius);
                s.size.height = Some(px(height).into());
                match width {
                    Some(w) => s.size.width = Some(px(w).into()),
                    None if matches!(self.shape, SkeletonShape::Text) => {
                        s.size.width = Some(px(120.0).into())
                    }
                    None if matches!(self.shape, SkeletonShape::Circle) => {
                        s.size.width = Some(px(height).into())
                    }
                    None => s.size.width = Some(gpui::relative(1.0).into()),
                }
            })
            .with_animation(
                "fluent-skeleton-shimmer",
                Animation::new(Duration::from_millis(1600)).repeat(),
                move |el, delta| {
                    // 高光的色标从 0 移到 1:在水平方向上真正扫过一遍。
                    el.style_with(move |s| {
                        s.background = Some(
                            linear_gradient(
                                90.0,
                                linear_color_stop(base, 0.0),
                                linear_color_stop(highlight, delta),
                            )
                            .into(),
                        );
                    })
                },
            )
    }
}
