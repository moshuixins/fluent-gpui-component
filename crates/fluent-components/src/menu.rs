//! Fluent 菜单。
//!
//! 菜单本体只是一个垂直列表,键盘与外部点击关闭由外层 [`crate::Popover`]
//! (底层是 gpui-base 的 Popover)负责。每个菜单项用 `gpui_base::Button` 做
//! 行为容器,因此同样可聚焦、可用 Space/Enter 激活。

use fluent_base::{
    ActiveTheme, BaseButton, ColorExt, StyleBuilderExt, corners_refinement, padding_refinement,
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

/// Fluent 菜单,放在 [`crate::Popover`] 的 content 里。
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

    fn render_item(
        item: MenuItem,
        id: ElementId,
        theme: &Theme,
    ) -> impl IntoElement {
        let style = TextRole::Body1.style();
        let family = theme.font_family;
        let radius = theme.radius(Radius::Medium);
        let hover_bg = theme.colors.subtle_background_hover;
        let pressed_bg = theme.colors.subtle_background_pressed;
        let fg = theme.colors.neutral_foreground_1;
        let label = item.label.clone();

        let mut button = BaseButton::new(id)
            .style_with(move |s| {
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, 10.0);
                s.size.height = Some(px(32.0).into());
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
                .font_family(family)
                .text_size(px(style.size()))
                .line_height(px(style.line_height()))
                .font_weight(FontWeight::from(style.weight.value() as f32))
                .text_color(fg.hsla())
                .child(label),
        )
    }
}

impl RenderOnce for Menu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let separator_color = theme.colors.neutral_stroke_2;

        let mut column = div().flex().flex_col().style_with(|s| {
            s.gap = fluent_base::gap_refinement(0.0, 2.0);
        });

        for (index, entry) in self.entries.into_iter().enumerate() {
            match entry {
                Entry::Item(item) => {
                    let id = ElementId::Name(format!("{}-{}", self.id, index).into());
                    column = column.child(Self::render_item(item, id, &theme));
                }
                Entry::Separator => {
                    column = column.child(
                        div()
                            .style_with(move |s| {
                                s.background = Some(separator_color.hsla().into());
                                s.size.height = Some(px(1.0).into());
                            })
                            .into_any_element(),
                    );
                }
            }
        }
        column
    }
}
