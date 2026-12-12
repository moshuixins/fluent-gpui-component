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
use fluent_tokens::palette::{BERRY, DARK_ORANGE, GREEN, LIGHT_GREEN, MARIGOLD, RED, YELLOW};
use fluent_tokens::{Color, Radius, TextRole, Theme};
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::button::IconPosition;
use crate::icon::{Icon, IconName};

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
            // Fluent 的 Badge 只有两档字号:small 及以下 caption2Strong,
            // medium 及以上 caption1Strong。
            BadgeSize::Tiny | BadgeSize::ExtraSmall | BadgeSize::Small => TextRole::Caption2Strong,
            BadgeSize::Medium | BadgeSize::Large | BadgeSize::ExtraLarge => {
                TextRole::Caption1Strong
            }
        }
    }

    fn icon_size(self) -> f32 {
        match self {
            BadgeSize::Tiny => 6.0,
            BadgeSize::ExtraSmall => 10.0,
            BadgeSize::Small | BadgeSize::Medium => 12.0,
            BadgeSize::Large => 16.0,
            BadgeSize::ExtraLarge => 20.0,
        }
    }

    /// tiny / extra-small 是纯色圆点:固定宽高、没有内边距。
    fn is_dot(self) -> bool {
        matches!(self, BadgeSize::Tiny | BadgeSize::ExtraSmall)
    }
}

/// 按 appearance × color 解析 (背景, 文字, 描边)。
///
/// 官方 Badge 用的是 `colorPalette*`(red/darkOrange/green/yellow)而不是
/// status 的 danger/success/warning,`important` / `informative` 则是中性色。
fn colors(appearance: BadgeAppearance, color: BadgeColor, theme: &Theme) -> (Color, Color, Color) {
    let c = &theme.colors;
    let none = Color::TRANSPARENT;
    let on_brand = c.neutral_foreground_on_brand;
    let dark = theme.is_dark();
    // outline 的 success/danger 边框在 dark 下换成 tint30(官方 darkColorPalette 覆盖)。
    let (red_border, green_border) = if dark {
        (RED.tint30, GREEN.tint30)
    } else {
        (RED.primary, GREEN.primary)
    };

    match appearance {
        BadgeAppearance::Filled => match color {
            BadgeColor::Brand => (c.brand_background, on_brand, none),
            BadgeColor::Danger => (RED.primary, on_brand, none),
            BadgeColor::Important => (c.neutral_foreground_1, c.neutral_background_1, none),
            BadgeColor::Informative => (c.neutral_background_5, c.neutral_foreground_3, none),
            BadgeColor::Severe => (DARK_ORANGE.primary, on_brand, none),
            BadgeColor::Subtle => (c.neutral_background_1, c.neutral_foreground_1, none),
            BadgeColor::Success => (GREEN.primary, on_brand, none),
            BadgeColor::Warning => (
                YELLOW.primary,
                c.neutral_foreground_1_static,
                none,
            ),
        },
        BadgeAppearance::Ghost => {
            let fg = match color {
                BadgeColor::Brand => c.brand_foreground_1,
                BadgeColor::Danger => RED.primary,
                BadgeColor::Important => c.neutral_foreground_1,
                BadgeColor::Informative => c.neutral_foreground_3,
                BadgeColor::Severe => DARK_ORANGE.primary,
                BadgeColor::Subtle => c.neutral_foreground_static_inverted,
                BadgeColor::Success => GREEN.primary,
                BadgeColor::Warning => YELLOW.shade30,
            };
            (none, fg, none)
        }
        BadgeAppearance::Outline => {
            let (fg, border) = match color {
                BadgeColor::Brand => (c.brand_foreground_1, c.brand_foreground_1),
                BadgeColor::Danger => (RED.primary, red_border),
                BadgeColor::Important => (c.neutral_foreground_3, c.neutral_stroke_accessible),
                BadgeColor::Informative => (c.neutral_foreground_3, c.neutral_stroke_2),
                BadgeColor::Severe => (DARK_ORANGE.primary, DARK_ORANGE.primary),
                BadgeColor::Subtle => (
                    c.neutral_foreground_static_inverted,
                    c.neutral_foreground_static_inverted,
                ),
                BadgeColor::Success => (GREEN.primary, green_border),
                BadgeColor::Warning => (YELLOW.shade30, YELLOW.shade30),
            };
            (none, fg, border)
        }
        BadgeAppearance::Tint => match color {
            BadgeColor::Brand => (c.brand_background_2, c.brand_foreground_2, none),
            BadgeColor::Danger => (RED.tint60, RED.shade10, none),
            BadgeColor::Important => (c.neutral_foreground_3, c.neutral_background_1, none),
            BadgeColor::Informative => (c.neutral_background_4, c.neutral_foreground_3, none),
            BadgeColor::Severe => (DARK_ORANGE.tint60, DARK_ORANGE.shade10, none),
            BadgeColor::Subtle => (c.neutral_background_1, c.neutral_foreground_3, none),
            BadgeColor::Success => (GREEN.tint60, GREEN.shade10, none),
            BadgeColor::Warning => (YELLOW.tint60, YELLOW.shade30, none),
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
    icon: Option<AnyElement>,
    icon_position: IconPosition,
}

impl Badge {
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            appearance: BadgeAppearance::Filled,
            color: BadgeColor::Brand,
            shape: BadgeShape::Circular,
            size: BadgeSize::Small,
            icon: None,
            icon_position: IconPosition::Before,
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
            icon: None,
            icon_position: IconPosition::Before,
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

    /// 图标。Fluent 的 `icon`。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 图标在文字前(默认)还是后。
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (bg, fg, border) = colors(self.appearance, self.color, &theme);

        let radius = match self.shape {
            BadgeShape::Circular => theme.radius(Radius::Circular),
            BadgeShape::Rounded => theme.radius(Radius::Medium),
            BadgeShape::Square => theme.radius(Radius::None),
        };

        let height = self.size.height();
        let role = self.size.text_role().style();
        let family = theme.font_family;
        let is_dot = self.size.is_dot();
        let icon_size = self.size.icon_size();
        // Fluent:icon 与文字的间距 beforeText 是 4px,extra-large 是 6px。
        let icon_gap = if self.size == BadgeSize::ExtraLarge {
            6.0
        } else {
            4.0
        };

        let (before_icon, after_icon) = match (self.icon, self.icon_position) {
            (Some(icon), IconPosition::Before) => (Some(icon), None),
            (Some(icon), IconPosition::After) => (None, Some(icon)),
            (None, _) => (None, None),
        };

        let mut content = div().flex().flex_row().items_center();
        if let Some(icon) = before_icon {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(fg.hsla())
                    .style_with(move |s| {
                        s.size.width = Some(px(icon_size).into());
                        s.size.height = Some(px(icon_size).into());
                        s.margin.right = Some(px(icon_gap).into());
                    })
                    .child(icon),
            );
        }
        if !is_dot || !self.content.is_empty() {
            content = content.child(
                div()
                    .font_family(family)
                    .text_size(px(role.size()))
                    .line_height(px(role.line_height()))
                    .font_weight(gpui::FontWeight::from(role.weight.value() as f32))
                    .text_color(fg.hsla())
                    .child(self.content),
            );
        }
        if let Some(icon) = after_icon {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(fg.hsla())
                    .style_with(move |s| {
                        s.size.width = Some(px(icon_size).into());
                        s.size.height = Some(px(icon_size).into());
                        s.margin.left = Some(px(icon_gap).into());
                    })
                    .child(icon),
            );
        }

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
                } else {
                    // Fluent 每个尺寸的 minWidth 都等于高度。
                    s.min_size.width = Some(px(height).into());
                }
            })
            .child(content)
    }
}

/// 计数徽标。Fluent 的 `CounterBadge`。
///
/// 默认 `count = 0` 且不显示 0;超过 `overflowCount`(默认 99)时显示 `99+`。
#[derive(IntoElement)]
pub struct CounterBadge {
    count: u32,
    overflow_count: u32,
    show_zero: bool,
    dot: bool,
    appearance: BadgeAppearance,
    color: BadgeColor,
    shape: BadgeShape,
    size: BadgeSize,
}

impl CounterBadge {
    pub fn new(count: u32) -> Self {
        Self {
            count,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            appearance: BadgeAppearance::Filled,
            color: BadgeColor::Brand,
            shape: BadgeShape::Circular,
            size: BadgeSize::Medium,
        }
    }

    pub fn overflow_count(mut self, overflow_count: u32) -> Self {
        self.overflow_count = overflow_count;
        self
    }

    pub fn show_zero(mut self, show_zero: bool) -> Self {
        self.show_zero = show_zero;
        self
    }

    /// 只显示一个圆点(不显示数字)。
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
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

impl RenderOnce for CounterBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let _ = cx;
        if self.dot {
            return Badge::dot(self.color).into_any_element();
        }
        if self.count == 0 && !self.show_zero {
            return div().into_any_element();
        }
        let content = if self.count > self.overflow_count {
            format!("{}+", self.overflow_count)
        } else {
            self.count.to_string()
        };
        Badge::new(content)
            .appearance(self.appearance)
            .color(self.color)
            .shape(self.shape)
            .size(self.size)
            .into_any_element()
    }
}

/// 在线状态。对应 Fluent 的 `PresenceBadge.status`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PresenceStatus {
    #[default]
    Available,
    Away,
    Busy,
    DoNotDisturb,
    Offline,
    OutOfOffice,
    Unknown,
}

/// 在线徽标尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PresenceSize {
    Tiny,
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl PresenceSize {
    fn px(self) -> f32 {
        match self {
            PresenceSize::Tiny => 6.0,
            PresenceSize::ExtraSmall => 10.0,
            PresenceSize::Small => 12.0,
            PresenceSize::Medium => 16.0,
            PresenceSize::Large => 20.0,
            PresenceSize::ExtraLarge => 28.0,
        }
    }
}

/// 在线状态徽标。Fluent 的 `PresenceBadge`。
///
/// Fluent 用一套专用的状态图标(实心圆 + 白色镂空符号);这里用
/// 圆 + Fluent SVG 图标组合:available checkmark、away clock、busy/dnd subtract、
/// out-of-office arrow、unknown question、offline 空。外圈用 1px Background1
/// 形成"描边环"。
#[derive(IntoElement)]
pub struct PresenceBadge {
    status: PresenceStatus,
    size: PresenceSize,
}

impl PresenceBadge {
    pub fn new(status: PresenceStatus) -> Self {
        Self {
            status,
            size: PresenceSize::Medium,
        }
    }

    pub fn status(mut self, status: PresenceStatus) -> Self {
        self.status = status;
        self
    }

    pub fn size(mut self, size: PresenceSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for PresenceBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let (color, icon) = match self.status {
            PresenceStatus::Available => (LIGHT_GREEN.primary, Some(IconName::Checkmark)),
            PresenceStatus::Away => (MARIGOLD.primary, Some(IconName::Clock)),
            PresenceStatus::Busy | PresenceStatus::DoNotDisturb => {
                (RED.primary, Some(IconName::Subtract))
            }
            PresenceStatus::Offline => (c.neutral_foreground_3, None),
            PresenceStatus::OutOfOffice => (BERRY.primary, Some(IconName::ArrowRight)),
            PresenceStatus::Unknown => (c.neutral_foreground_3, Some(IconName::Question)),
        };
        let diameter = self.size.px();
        let ring = if self.size == PresenceSize::Tiny { 0.0 } else { 1.0 };
        let inner = (diameter - ring * 2.0).max(0.0);
        let glyph_color = c.neutral_background_1;

        div()
            .flex()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                s.size.width = Some(px(diameter).into());
                s.size.height = Some(px(diameter).into());
                s.corner_radii = corners_refinement(diameter / 2.0);
                s.background = Some(c.neutral_background_1.hsla().into());
                s.padding = padding_refinement(ring, ring);
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(move |s| {
                        s.size.width = Some(px(inner).into());
                        s.size.height = Some(px(inner).into());
                        s.corner_radii = corners_refinement(inner / 2.0);
                        s.background = Some(color.hsla().into());
                        s.text.color = Some(glyph_color.hsla());
                    })
                    .when_some(icon, |this, icon| {
                        this.child(
                            Icon::new(icon)
                                .filled(true)
                                .size((inner * 0.6).max(4.0))
                                .color(glyph_color),
                        )
                    }),
            )
    }
}
