//! Fluent 2 卡片。
//!
//! 对应 Fluent 的 `Card`。属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | filled(默认)/ outline / subtle |
//! | `orientation` | vertical(默认)/ horizontal |
//! | `size` | small / medium(默认)/ large |
//! | `floating` | 是否浮起(加 shadow16) |
//!
//! 卡片是纯容器:没有自己的交互,内容与是否可点由调用方决定。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
    padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

/// 填充方式。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CardAppearance {
    #[default]
    Filled,
    Outline,
    Subtle,
}

/// 排布方向。对应 Fluent 的 `orientation`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CardOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// 尺寸。对应 Fluent 的 `size`,决定内边距与圆角。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CardSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl CardSize {
    fn padding(self) -> f32 {
        match self {
            CardSize::Small => 8.0,
            CardSize::Medium => 12.0,
            CardSize::Large => 16.0,
        }
    }

    fn radius(self) -> Radius {
        match self {
            CardSize::Small => Radius::Large,
            CardSize::Medium | CardSize::Large => Radius::XLarge,
        }
    }
}

/// Fluent 卡片。
#[derive(IntoElement)]
pub struct Card {
    appearance: CardAppearance,
    orientation: CardOrientation,
    size: CardSize,
    floating: bool,
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            appearance: CardAppearance::Filled,
            orientation: CardOrientation::Vertical,
            size: CardSize::Medium,
            floating: false,
            children: Vec::new(),
        }
    }

    pub fn appearance(mut self, appearance: CardAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn horizontal(mut self) -> Self {
        self.orientation = CardOrientation::Horizontal;
        self
    }

    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// 浮起:加一层 shadow16,与静止的卡片区分。
    pub fn floating(mut self) -> Self {
        self.floating = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (bg, border) = match self.appearance {
            CardAppearance::Filled => (theme.colors.neutral_background_1, theme.colors.neutral_stroke_2),
            CardAppearance::Outline => (theme.colors.neutral_background_1, theme.colors.neutral_stroke_1),
            CardAppearance::Subtle => (theme.colors.neutral_background_2, theme.colors.neutral_stroke_3),
        };
        let radius = theme.radius(self.size.radius());
        let padding = self.size.padding();
        let floating = self.floating;
        let horizontal = self.orientation == CardOrientation::Horizontal;
        let shadow = theme.colors.shadow_key;

        div()
            .flex()
            .when(horizontal, |this| this.flex_row())
            .when(!horizontal, |this| this.flex_col())
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(padding, padding);
                if floating {
                    // Fluent 的 floating card 用 shadow16。
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: shadow.hsla(),
                        offset: gpui::point(px(0.0), px(8.0)),
                        blur_radius: px(16.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }]);
                }
            })
            .children(self.children)
    }
}
