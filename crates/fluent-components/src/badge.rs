//! Fluent 2 徽标。
//!
//! 对应 Fluent 的 `Badge`。属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | filled(默认)/ tint / ghost / outline |
//! | `color` | brand(默认)/ danger / important / informative / severe / subtle / success / warning |
//! | `shape` | circular(默认)/ rounded / square |
//! | `size` | tiny / extra-small / small(默认)/ medium / large / extra-large |
//!
//! `filled` 是实心强调色配白字,`tint` 是浅底深字 —— 后者适合列表里大量出现。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
    padding_refinement,
};
use fluent_tokens::{Color, Radius, TextRole, Theme};
use gpui::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

/// 填充方式。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BadgeAppearance {
    #[default]
    Filled,
    Tint,
    Ghost,
    Outline,
}

/// 语义色。对应 Fluent 的 `color`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BadgeColor {
    #[default]
    Brand,
    Danger,
    Important,
    Informative,
    Severe,
    Subtle,
    Success,
    Warning,
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BadgeShape {
    #[default]
    Circular,
    Rounded,
    Square,
}

/// 尺寸。对应 Fluent 的 `size`。`tiny` 是一个纯色圆点,不带文字。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BadgeSize {
    Tiny,
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl BadgeSize {
    fn height(self) -> f32 {
        match self {
            // Fluent 的尺寸表:6 / 10 / 16 / 20(默认)/ 24 / 32。
            BadgeSize::Tiny => 6.0,
            BadgeSize::ExtraSmall => 10.0,
            BadgeSize::Small => 16.0,
            BadgeSize::Medium => 20.0,
            BadgeSize::Large => 24.0,
            BadgeSize::ExtraLarge => 32.0,
        }
    }

    fn padding(self) -> f32 {
        match self {
            // Fluent:水平 padding = spacingHorizontal 档 + textPadding(2)。
            BadgeSize::Tiny | BadgeSize::ExtraSmall => 0.0,
            BadgeSize::Small => 2.0 + 2.0,
            BadgeSize::Medium => 4.0 + 2.0,
            BadgeSize::Large => 4.0 + 2.0,
            BadgeSize::ExtraLarge => 6.0 + 2.0,
        }
    }

    fn text_role(self) -> TextRole {
        match self {
            BadgeSize::Tiny | BadgeSize::ExtraSmall => TextRole::Caption2Strong,
            BadgeSize::Small => TextRole::Caption2Strong,
            BadgeSize::Medium => TextRole::Caption1Strong,
            BadgeSize::Large => TextRole::Body1Strong,
            BadgeSize::ExtraLarge => TextRole::Body2,
        }
    }
}

/// 一组(实心色、浅底色、深色文字)。
struct Palette {
    solid: Color,
    soft: Color,
    text: Color,
}

fn palette(color: BadgeColor, theme: &Theme) -> Palette {
    let c = &theme.colors;
    match color {
        BadgeColor::Brand | BadgeColor::Informative => Palette {
            solid: c.brand_background,
            soft: c.brand_background_2,
            text: c.brand_foreground_1,
        },
        BadgeColor::Danger | BadgeColor::Important => Palette {
            solid: c.danger_background,
            soft: c.danger_background_subtle,
            text: c.danger_foreground,
        },
        BadgeColor::Success => Palette {
            solid: c.success_background,
            soft: c.success_background_subtle,
            text: c.success_foreground,
        },
        BadgeColor::Warning | BadgeColor::Severe => Palette {
            solid: c.warning_background,
            soft: c.warning_background_subtle,
            text: c.warning_foreground,
        },
        BadgeColor::Subtle => Palette {
            solid: c.neutral_foreground_3,
            soft: c.neutral_background_4,
            text: c.neutral_foreground_2,
        },
    }
}

/// Fluent 徽标。
#[derive(IntoElement)]
pub struct Badge {
    content: SharedString,
    appearance: BadgeAppearance,
    color: BadgeColor,
    shape: BadgeShape,
    size: BadgeSize,
}

impl Badge {
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            appearance: BadgeAppearance::Filled,
            color: BadgeColor::Brand,
            shape: BadgeShape::Circular,
            size: BadgeSize::Small,
        }
    }

    /// 纯色圆点,不带文字(用于未读数等)。
    pub fn dot(color: BadgeColor) -> Self {
        Self {
            content: SharedString::default(),
            appearance: BadgeAppearance::Filled,
            color,
            shape: BadgeShape::Circular,
            size: BadgeSize::Tiny,
        }
    }

    pub fn appearance(mut self, appearance: BadgeAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = color;
        self
    }

    pub fn shape(mut self, shape: BadgeShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let p = palette(self.color, &theme);

        let (bg, fg, border) = match self.appearance {
            BadgeAppearance::Filled => (p.solid, theme.colors.neutral_foreground_on_brand, Color::TRANSPARENT),
            BadgeAppearance::Tint => (p.soft, p.text, Color::TRANSPARENT),
            BadgeAppearance::Ghost => (Color::TRANSPARENT, p.text, Color::TRANSPARENT),
            BadgeAppearance::Outline => (Color::TRANSPARENT, p.text, p.text),
        };

        let radius = match self.shape {
            BadgeShape::Circular => theme.radius(Radius::Circular),
            BadgeShape::Rounded => theme.radius(Radius::Medium),
            BadgeShape::Square => theme.radius(Radius::None),
        };

        let height = self.size.height();
        let role = self.size.text_role().style();
        let family = theme.font_family;
        let is_dot = self.size == BadgeSize::Tiny;

        div()
            .flex()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, if is_dot { 0.0 } else { self.size.padding() });
                s.size.height = Some(px(height).into());
                if is_dot {
                    s.size.width = Some(px(height).into());
                }
            })
            .child(
                div()
                    .font_family(family)
                    .text_size(px(role.size()))
                    .line_height(px(role.line_height()))
                    .font_weight(gpui::FontWeight::from(role.weight.value() as f32))
                    .text_color(fg.hsla())
                    .child(self.content),
            )
    }
}
