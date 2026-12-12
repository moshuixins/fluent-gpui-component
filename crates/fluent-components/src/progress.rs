//! Fluent 进度条。
//!
//! 属性按官方 `ProgressBar` 文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `value` | 进度值;不提供时为 indeterminate(循环滑动) |
//! | `max` | 满值,默认 1 |
//! | `thickness` | medium(2px,默认)/ large(4px) |
//! | `shape` | rounded(默认,4px 圆角)/ square |
//! | `color` | brand(默认)/ success / warning / error |
//!
//! 取色与 React v9 对齐:轨道 `colorNeutralBackground6`;brand 用
//! `colorCompoundBrandBackground`(light=brand80,dark=brand100);error/warning/
//! success 分别用 `colorPaletteRedBackground3` / `colorPaletteDarkOrangeBackground3`
//! / `colorPaletteGreenBackground3` —— 注意这是 palette 色,不是 status 的
//! danger/success/warning。
//!
//! indeterminate 动画:进度条宽 33%,3s linear 从 -1/3 容器宽滑到 1 容器宽
//! (对应 Fluent 的 translate -100% → 300% 自身宽度),条两端叠一层
//! 轨道色→透明→轨道色的渐变(用左右两个半宽渐变近似)。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement};
use fluent_tokens::palette::{DARK_ORANGE, GREEN, RED};
use fluent_tokens::Radius;
use gpui::{
    Animation, AnimationExt as _, App, IntoElement, ParentElement, RenderOnce, Styled, Window,
    div, linear_color_stop, linear_gradient, px, relative,
};
use std::time::Duration;

/// 厚度。对应 Fluent 的 `thickness`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ProgressThickness {
    #[default]
    Medium,
    Large,
}

impl ProgressThickness {
    pub const fn px(self) -> f32 {
        match self {
            ProgressThickness::Medium => 2.0,
            ProgressThickness::Large => 4.0,
        }
    }
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ProgressShape {
    #[default]
    Rounded,
    Square,
}

/// 状态色。对应 Fluent 的 `color`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ProgressColor {
    #[default]
    Brand,
    Success,
    Warning,
    Error,
}

/// 线性进度条。
#[derive(IntoElement)]
pub struct Progress {
    value: Option<f32>,
    max: f32,
    thickness: ProgressThickness,
    shape: ProgressShape,
    color: ProgressColor,
}

impl Progress {
    /// 确定进度。数值按 0..=1 理解,可用 [`Self::max`] 改成别的量程。
    pub fn new(value: f32) -> Self {
        Self {
            value: Some(value),
            max: 1.0,
            thickness: ProgressThickness::Medium,
            shape: ProgressShape::Rounded,
            color: ProgressColor::Brand,
        }
    }

    /// 不确定进度:一条 33% 宽的条循环滑过。
    pub fn indeterminate() -> Self {
        Self {
            value: None,
            ..Self::new(0.0)
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max.max(f32::EPSILON);
        self
    }

    pub fn thickness(mut self, thickness: ProgressThickness) -> Self {
        self.thickness = thickness;
        self
    }

    pub fn shape(mut self, shape: ProgressShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn color(mut self, color: ProgressColor) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = match self.shape {
            ProgressShape::Rounded => theme.radius(Radius::Medium),
            ProgressShape::Square => 0.0,
        };
        let track = theme.colors.neutral_background_6;
        let fill = match self.color {
            ProgressColor::Brand => theme.colors.compound_brand_background,
            ProgressColor::Success => GREEN.primary,
            ProgressColor::Warning => DARK_ORANGE.primary,
            ProgressColor::Error => RED.primary,
        };
        let height = self.thickness.px();

        let track_el = div().style_with(move |s| {
            s.background = Some(track.hsla().into());
            s.corner_radii = corners_refinement(radius);
            s.size.width = Some(relative(1.0).into());
            s.size.height = Some(px(height).into());
            s.overflow.x = Some(gpui::Overflow::Hidden);
            s.overflow.y = Some(gpui::Overflow::Hidden);
        });

        match self.value {
            Some(value) => {
                let fraction = (value / self.max).clamp(0.0, 1.0);
                track_el.child(div().style_with(move |s| {
                    s.background = Some(fill.hsla().into());
                    s.corner_radii = corners_refinement(radius);
                    s.size.width = Some(relative(fraction).into());
                    s.size.height = Some(px(height).into());
                }))
            }
            None => {
                // 33% 宽,左端从 -1/3 容器宽滑到 1 容器宽。
                let bar = div()
                    .style_with(move |s| {
                        s.background = Some(fill.hsla().into());
                        s.corner_radii = corners_refinement(radius);
                        s.size.width = Some(relative(1.0 / 3.0).into());
                        s.size.height = Some(px(height).into());
                        s.inset.top = Some(px(0.0).into());
                        s.position = Some(gpui::Position::Absolute);
                    })
                    .with_animation(
                        "fluent-progress-indeterminate",
                        Animation::new(Duration::from_millis(3000)).repeat(),
                        move |el, delta| {
                            el.style_with(move |s| {
                                s.inset.left =
                                    Some(relative(-1.0 / 3.0 + delta * 4.0 / 3.0).into());
                            })
                        },
                    )
                    // 两端叠轨道色,中间透明的亮带(左右两半近似 CSS 三色标)。
                    .child(div().absolute().style_with(move |s| {
                        let fade = if theme.is_high_contrast() {
                            track
                        } else {
                            track.alpha(0.0)
                        };
                        s.inset.left = Some(px(0.0).into());
                        s.inset.top = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                        s.size.width = Some(relative(0.5).into());
                        s.background = Some(
                            linear_gradient(
                                90.0,
                                linear_color_stop(track.hsla(), 0.0),
                                linear_color_stop(fade.hsla(), 1.0),
                            )
                            .into(),
                        );
                    }))
                    .child(div().absolute().style_with(move |s| {
                        let fade = if theme.is_high_contrast() {
                            track
                        } else {
                            track.alpha(0.0)
                        };
                        s.inset.right = Some(px(0.0).into());
                        s.inset.top = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                        s.size.width = Some(relative(0.5).into());
                        s.background = Some(
                            linear_gradient(
                                90.0,
                                linear_color_stop(fade.hsla(), 0.0),
                                linear_color_stop(track.hsla(), 1.0),
                            )
                            .into(),
                        );
                    }));
                track_el.child(bar)
            }
        }
    }
}
