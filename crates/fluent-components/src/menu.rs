//! Fluent 菜单。
//!
//! 菜单本体只是一个垂直列表,键盘与外部点击关闭由外层 [`crate::Popover`]
//! (底层是 gpui-base 的 Popover)负责。每个菜单项用 `gpui_base::Button` 做
//! 行为容器,因此同样可聚焦、可用 Space/Enter 激活。
//!
//! 与 React v9 对齐(`MenuPopover` / `MenuList` / `MenuItem`):
//!
//! - 面板:4px 内边距、最小宽 138、最大宽 300、4px 圆角、shadow16 ——
//!   用 `Popover::padding(4.0)` 得到;
//! - 列表:纵向、项间距 2px;
//! - 菜单项:最小高 32、内边距 6px、内容左右 2px、4px 圆角、14/20;
//! - 文字 `colorNeutralForeground2`,悬停 `Foreground2Hover` +
//!   `Background1Hover`,按下 `Background1Pressed`;
//! - 分隔线:1px `colorNeutralStroke2`,上下 4px、左右 -5px(吃到面板边缘)。

use fluent_base::{
    ActiveTheme, BaseButton, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement,
    padding_refinement,
};
use fluent_tokens::{Radius, TextRole, Theme};
use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// 菜单中的一项。
pub struct MenuItem {
    label: SharedString,
    on_click: Option<ClickHandler>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

enum Entry {
    Item(MenuItem),
    Separator,
}

/// Fluent 菜单,放在 [`crate::Popover`] 的 content 里(面板用 `padding(4.0)`)。
#[derive(IntoElement)]
pub struct Menu {
    id: SharedString,
    entries: Vec<Entry>,
}

impl Menu {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(Entry::Item(MenuItem::new(label)));
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.entries
            .push(Entry::Item(MenuItem::new(label).on_click(handler)));
        self
    }

    /// 分隔线。
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    fn render_item(item: MenuItem, id: ElementId, group: SharedString, theme: &Theme) -> impl IntoElement {
        let style = TextRole::Body1.style();
        let family = theme.font_family;
        let radius = theme.radius(Radius::Medium);
        let hover_bg = theme.colors.neutral_background_1_hover;
        let pressed_bg = theme.colors.neutral_background_1_pressed;
        let fg = theme.colors.neutral_foreground_2;
        let hover_fg = theme.colors.neutral_foreground_2_hover;
        let label = item.label.clone();

        let mut button = BaseButton::new(id)
            .group(group.clone())
            .style_with(move |s| {
                s.corner_radii = corners_refinement(radius);
                // Fluent:padding 6px,minHeight 32。
                s.padding = padding_refinement(6.0, 6.0);
                s.min_size.height = Some(px(32.0).into());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            .hover(move |mut s| {
                s.background = Some(hover_bg.hsla().into());
                s
            })
            .active(move |mut s| {
                s.background = Some(pressed_bg.hsla().into());
                s
            });

        if let Some(handler) = item.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }

        button.child(
            div()
                .style_with(|s| {
                    // Fluent 的 content:paddingLeft/Right 2px。
                    s.padding.left = Some(px(2.0).into());
                    s.padding.right = Some(px(2.0).into());
                })
                .font_family(family)
                .text_size(px(style.size()))
                .line_height(px(style.line_height()))
                .font_weight(FontWeight::from(style.weight.value() as f32))
                .text_color(fg.hsla())
                .group_hover(group, move |mut s| {
                    s.text.color = Some(hover_fg.hsla());
                    s
                })
                .child(label),
        )
    }
}

impl RenderOnce for Menu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let separator_color = theme.colors.neutral_stroke_2;

        let mut column = div().flex().flex_col().style_with(|s| {
            s.gap = gap_refinement(0.0, 2.0);
            // Fluent MenuPopover:minWidth 138 / maxWidth 300。
            s.min_size.width = Some(px(138.0).into());
            s.max_size.width = Some(px(300.0).into());
        });

        for (index, entry) in self.entries.into_iter().enumerate() {
            match entry {
                Entry::Item(item) => {
                    let id = ElementId::Name(format!("{}-{}", self.id, index).into());
                    let group: SharedString =
                        format!("{}-group-{}", self.id, index).into();
                    column =
                        column.child(Self::render_item(item, id, group, &theme));
                }
                Entry::Separator => {
                    column = column.child(
                        div()
                            .style_with(move |s| {
                                s.background = Some(separator_color.hsla().into());
                                s.size.height = Some(px(1.0).into());
                                // Fluent:margin: 4px -5px。
                                s.margin.top = Some(px(4.0).into());
                                s.margin.bottom = Some(px(4.0).into());
                                s.margin.left = Some(px(-5.0).into());
                                s.margin.right = Some(px(-5.0).into());
                            })
                            .into_any_element(),
                    );
                }
            }
        }
        column
    }
}
