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
    gap_refinement, padding_refinement,
};
use fluent_tokens::{Color, Radius};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use std::sync::atomic::{AtomicU64, Ordering};

static CARD_ID: AtomicU64 = AtomicU64::new(1);

fn next_card_id() -> ElementId {
    ElementId::Integer(CARD_ID.fetch_add(1, Ordering::Relaxed))
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Fluent 的双层阴影(ambient 固定 0 0 2,key 由高度决定)。
fn card_shadow(ambient: Color, key: Color, offset: f32, blur: f32) -> Vec<gpui::BoxShadow> {
    vec![
        gpui::BoxShadow {
            color: key.hsla(),
            offset: gpui::point(px(0.0), px(offset)),
            blur_radius: px(blur),
            spread_radius: px(0.0),
            inset: false,
        },
        gpui::BoxShadow {
            color: ambient.hsla(),
            offset: gpui::point(px(0.0), px(0.0)),
            blur_radius: px(2.0),
            spread_radius: px(0.0),
            inset: false,
        },
    ]
}

/// 填充方式。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CardAppearance {
    #[default]
    Filled,
    /// `NeutralBackground2` 底 + shadow4。
    FilledAlternative,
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
            // Fluent:small→borderRadiusSmall(2)、medium→Medium(4)、large→Large(6)。
            CardSize::Small => Radius::Small,
            CardSize::Medium => Radius::Medium,
            CardSize::Large => Radius::Large,
        }
    }
}

/// Fluent 卡片。
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    appearance: CardAppearance,
    orientation: CardOrientation,
    size: CardSize,
    floating: bool,
    selected: bool,
    on_click: Option<ClickHandler>,
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new() -> Self {
        Self {
            id: next_card_id(),
            appearance: CardAppearance::Filled,
            orientation: CardOrientation::Vertical,
            size: CardSize::Medium,
            floating: false,
            selected: false,
            on_click: None,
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

    /// 选中态(仅对可交互卡片有意义)。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 设置点击回调后卡片进入可交互态:hover 抬升、pressed 换色。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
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
        let c = &theme.colors;
        let selected = self.selected;

        // Fluent 的四种外观:filled / filled-alternative 带 shadow4,
        // outline / subtle 无阴影;选中态统一换 selected 背景 + stroke1Selected。
        let (mut bg, mut border, has_shadow) = match self.appearance {
            CardAppearance::Filled => (c.neutral_background_1, Color::TRANSPARENT, true),
            CardAppearance::FilledAlternative => {
                (c.neutral_background_2, Color::TRANSPARENT, true)
            }
            CardAppearance::Outline => (Color::TRANSPARENT, c.neutral_stroke_1, false),
            CardAppearance::Subtle => (c.subtle_background, Color::TRANSPARENT, false),
        };
        if selected {
            bg = match self.appearance {
                CardAppearance::Filled | CardAppearance::FilledAlternative => {
                    c.neutral_background_1_selected
                }
                CardAppearance::Outline => Color::TRANSPARENT,
                CardAppearance::Subtle => c.subtle_background_selected,
            };
            border = c.neutral_stroke_1_selected;
        }
        let (hover_bg, hover_border) = if selected {
            (bg, border)
        } else {
            match self.appearance {
                CardAppearance::Filled | CardAppearance::FilledAlternative => {
                    (c.neutral_background_1_hover, Color::TRANSPARENT)
                }
                CardAppearance::Outline => (Color::TRANSPARENT, c.neutral_stroke_1_hover),
                CardAppearance::Subtle => (c.subtle_background_hover, Color::TRANSPARENT),
            }
        };
        let press_bg = match self.appearance {
            CardAppearance::Filled | CardAppearance::FilledAlternative => {
                c.neutral_background_1_pressed
            }
            CardAppearance::Outline => Color::TRANSPARENT,
            CardAppearance::Subtle => c.subtle_background_pressed,
        };
        let fg = if selected {
            c.neutral_foreground_1_selected
        } else {
            c.neutral_foreground_1
        };

        let radius = theme.radius(self.size.radius());
        let padding = self.size.padding();
        let floating = self.floating;
        let horizontal = self.orientation == CardOrientation::Horizontal;
        let ambient = c.shadow_ambient;
        let key = c.shadow_key;
        let (base_offset, base_blur) = if floating { (8.0, 16.0) } else { (2.0, 4.0) };
        let on_click = self.on_click;

        let mut root = div()
            .id(self.id)
            .flex()
            .when(horizontal, |this| this.flex_row().items_center())
            .when(!horizontal, |this| this.flex_col())
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(padding, padding);
                // Fluent:gap 与 padding 同值。
                s.gap = gap_refinement(padding, padding);
                s.text.color = Some(fg.hsla());
                s.overflow.x = Some(gpui::Overflow::Hidden);
                s.overflow.y = Some(gpui::Overflow::Hidden);
                if has_shadow {
                    s.box_shadow = Some(card_shadow(ambient, key, base_offset, base_blur));
                }
            });

        if let Some(handler) = on_click {
            root = root
                .on_click(move |event, window, cx| handler(event, window, cx))
                .hover(move |mut s| {
                    s.background = Some(hover_bg.hsla().into());
                    s.border_color = Some(hover_border.hsla());
                    if has_shadow && !selected {
                        // hover 抬到 shadow8。
                        s.box_shadow = Some(card_shadow(ambient, key, 4.0, 8.0));
                    }
                    s
                })
                .active(move |mut s| {
                    s.background = Some(press_bg.hsla().into());
                    s
                });
        }

        root.children(self.children)
    }
}
