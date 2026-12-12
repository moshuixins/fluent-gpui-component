//! Fluent 2 骨架占位。
//!
//! 属性按官方 `SkeletonItem` 文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `animation` | wave(默认,3s 扫光)/ pulse(1s 透明度呼吸) |
//! | `appearance` | opaque(默认)/ translucent |
//! | `shape` | rectangle(默认,宽 100% + 4px 圆角)/ square / circle |
//! | `size` | 占位尺寸:`rectangle` 是高度,`square`/`circle` 是边长 |
//!
//! 取色用 `colorNeutralStencil1/2`(而不是 neutralBackground6):dark 下
//! stencil1 = grey34,比 background6 = grey20 更亮。
//!
//! Fluent 的扫光是「实色底 + 一条渐变高光横穿」。gpui 的 `linear_gradient`
//! 只有两个色标(没有中间停靠点),所以这里让高光停靠点从 0 移到 1 ——
//! 观感是渐变从左向右扫过一遍,是可行范围内最接近的近似。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement};
use fluent_tokens::Radius;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, IntoElement, RenderOnce, Styled, Window, div,
    linear_color_stop, linear_gradient, px, relative,
};

/// 动画。对应 Fluent 的 `animation`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SkeletonAnimation {
    /// 高光带横向扫过(3s,循环)。
    #[default]
    Wave,
    /// 透明度 1 → 0.4 → 1(1s,循环)。
    Pulse,
}

/// 填充外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SkeletonAppearance {
    #[default]
    Opaque,
    Translucent,
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SkeletonShape {
    /// 宽 100%,高 `size`,4px 圆角。
    #[default]
    Rectangle,
    Square,
    Circle,
}

/// Fluent 骨架占位。
#[derive(IntoElement)]
pub struct Skeleton {
    animation: SkeletonAnimation,
    appearance: SkeletonAppearance,
    shape: SkeletonShape,
    size: f32,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            animation: SkeletonAnimation::Wave,
            appearance: SkeletonAppearance::Opaque,
            shape: SkeletonShape::Rectangle,
            size: 16.0,
        }
    }

    pub fn animation(mut self, animation: SkeletonAnimation) -> Self {
        self.animation = animation;
        self
    }

    pub fn appearance(mut self, appearance: SkeletonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn shape(mut self, shape: SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    /// `rectangle` 下是高度;`square` / `circle` 下是边长。
    ///
    /// Fluent 推荐的取值:8 / 12 / 14 / 16 / 20 / 22 / 24 / 28 / 32 / 36 / 40 /
    /// 48 / 52 / 56 / 64 / 72 / 92 / 96 / 120 / 128。
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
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

        let radius = match self.shape {
            SkeletonShape::Rectangle => theme.radius(Radius::Medium),
            SkeletonShape::Square => 0.0,
            SkeletonShape::Circle => theme.radius(Radius::Circular),
        };
        let high_contrast = theme.is_high_contrast();
        let base = match self.appearance {
            _ if high_contrast => theme.colors.neutral_stencil_1,
            SkeletonAppearance::Opaque => theme.colors.neutral_stencil_1,
            SkeletonAppearance::Translucent => theme.colors.neutral_stencil_1_alpha,
        };
        let highlight = match self.appearance {
            _ if high_contrast => theme.colors.neutral_stencil_2,
            SkeletonAppearance::Opaque => theme.colors.neutral_stencil_2,
            SkeletonAppearance::Translucent => theme.colors.neutral_stencil_1_alpha,
        };
        // 半透明外观下,扫光是从透明渐变到 stencil 的 α 色;forced-colors 用不透明。
        let sweep_from = if high_contrast {
            base.hsla()
        } else {
            match self.appearance {
                SkeletonAppearance::Opaque => base.hsla(),
                SkeletonAppearance::Translucent => base.alpha(0.0).hsla(),
            }
        };
        let sweep_to = highlight.hsla();

        let height = px(self.size);
        let el = div().style_with(move |s| {
            s.background = Some(base.hsla().into());
            s.corner_radii = corners_refinement(radius);
            s.size.height = Some(height.into());
            match self.shape {
                SkeletonShape::Rectangle => s.size.width = Some(relative(1.0).into()),
                SkeletonShape::Square | SkeletonShape::Circle => {
                    s.size.width = Some(height.into())
                }
            }
            s.overflow.x = Some(gpui::Overflow::Hidden);
            s.overflow.y = Some(gpui::Overflow::Hidden);
        });

        match self.animation {
            SkeletonAnimation::Wave => el.with_animation(
                "fluent-skeleton-wave",
                Animation::new(Duration::from_millis(3000))
                    .repeat()
                    .with_easing(gpui::ease_in_out),
                move |el, delta| {
                    el.style_with(move |s| {
                        s.background = Some(
                            linear_gradient(
                                90.0,
                                linear_color_stop(sweep_from, 0.0),
                                linear_color_stop(sweep_to, delta),
                            )
                            .into(),
                        );
                    })
                },
            ),
            SkeletonAnimation::Pulse => el.with_animation(
                "fluent-skeleton-pulse",
                Animation::new(Duration::from_millis(1000))
                    .repeat()
                    .with_easing(gpui::ease_in_out),
                move |el, delta| {
                    // 1 → 0.4 → 1
                    let opacity = 1.0 - 0.6 * (std::f32::consts::PI * delta).sin();
                    el.opacity(opacity)
                },
            ),
        }
    }
}
