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
use fluent_tokens::{Color, Radius, TextRole};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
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

/// 卡片头部(`CardHeader`):可选图片、标题、说明和右侧动作。
///
/// 有说明时 Fluent 用三列网格(`min-content 1fr min-content`):图片跨两行、
/// 标题/说明在中间列、动作跨两行。gpui 的 `GridTemplate` 只支持等宽
/// `repeat`,无法表达混合轨道,因此这里用列语义等价的三列 flex 实现:
/// 图片固定列 + 文字列(`flex: 1`)+ action 固定列;间距使用 Fluent 的
/// 12px margin(图片右、action 左),行距为 0,整体垂直居中。
#[derive(IntoElement)]
pub struct CardHeader {
    image: Option<AnyElement>,
    image_size: f32,
    header: Option<SharedString>,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl CardHeader {
    pub fn new() -> Self {
        Self {
            image: None,
            image_size: 32.0,
            header: None,
            description: None,
            action: None,
        }
    }

    pub fn image(mut self, image: impl IntoElement) -> Self {
        self.image = Some(image.into_any_element());
        self
    }

    pub fn image_size(mut self, size: f32) -> Self {
        self.image_size = size;
        self
    }

    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl Default for CardHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CardHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let header_style = TextRole::Body1Strong.style();
        let description_style = TextRole::Caption1.style();
        let radius = theme.radius(Radius::Medium);
        let mut root = div()
            .debug_selector(|| "card-header".into())
            .flex()
            .items_center()
            .style_with(|s| s.size.width = Some(gpui::relative(1.0).into()));
        // 第 1 列:图片。Fluent 用 marginRight: 12 拉开与文字列的距离。
        if let Some(image) = self.image {
            let size = self.image_size;
            root = root.child(
                div()
                    .debug_selector(|| "card-header-image".into())
                    .flex_none()
                    .overflow_hidden()
                    .style_with(move |s| {
                        s.size.width = Some(px(size).into());
                        s.size.height = Some(px(size).into());
                        s.corner_radii = corners_refinement(radius);
                        s.margin.right = Some(px(12.0).into());
                    })
                    .child(image),
            );
        }
        // 第 2 列:文字列。对应 grid 的 1fr 轨道,标题/说明各占一行,
        // Fluent 网格没有额外行间距。
        let mut text = div()
            .debug_selector(|| "card-header-text".into())
            .flex()
            .flex_col()
            .flex_1()
            .style_with(|s| {
                s.min_size.width = Some(px(0.0).into());
            });
        if let Some(header) = self.header {
            text = text.child(
                div()
                    .debug_selector(|| "card-header-title".into())
                    .font_family(theme.font_family)
                    .text_size(px(header_style.size()))
                    .line_height(px(header_style.line_height()))
                    .font_weight(gpui::FontWeight::from(
                        header_style.weight.value() as f32
                    ))
                    .text_color(theme.colors.neutral_foreground_1.hsla())
                    .child(header),
            );
        }
        if let Some(description) = self.description {
            text = text.child(
                div()
                    .debug_selector(|| "card-header-description".into())
                    .font_family(theme.font_family)
                    .text_size(px(description_style.size()))
                    .line_height(px(description_style.line_height()))
                    .text_color(theme.colors.neutral_foreground_3.hsla())
                    .child(description),
            );
        }
        root = root.child(text);
        // 第 3 列:action。Fluent 用 marginLeft: 12 与文字列分隔。
        if let Some(action) = self.action {
            root = root.child(
                div()
                    .debug_selector(|| "card-header-action".into())
                    .flex_none()
                    .style_with(|s| {
                        s.margin.left = Some(px(12.0).into());
                    })
                    .child(action),
            );
        }
        root
    }
}

/// 卡片预览区(`CardPreview`):通常放图片,内容自行撑满卡片宽度。
#[derive(IntoElement)]
pub struct CardPreview {
    children: Vec<AnyElement>,
}

impl CardPreview {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children<I, E>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: IntoElement,
    {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Default for CardPreview {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CardPreview {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(self.children)
    }
}

/// 卡片底部(`CardFooter`):左侧内容 + 右侧动作,间距 12。
#[derive(IntoElement)]
pub struct CardFooter {
    children: Vec<AnyElement>,
    action: Option<AnyElement>,
}

impl CardFooter {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            action: None,
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children<I, E>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: IntoElement,
    {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl Default for CardFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CardFooter {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .items_center()
            .style_with(|s| s.gap = gap_refinement(12.0, 0.0))
            .children(self.children);
        if let Some(action) = self.action {
            root = root.child(div().flex_1()).child(action);
        }
        root
    }
}
