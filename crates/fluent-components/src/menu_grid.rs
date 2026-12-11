//! Fluent 2 菜单网格。
//!
//! 对应 `@fluentui/react-menu-grid-preview` 的核心形态:菜单里的每一行
//! 是 [`MenuGridItem`],左侧图标、中间内容、右侧 1–2 个附加动作;整体
//! 是 `role=menu` 的网格列表。
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `circular` | 上下方向键在首尾循环(默认 true) |
//! | `MenuGridItem` | `icon` / `sub_text` / `first_sub_action` / `second_sub_action` / `disabled` / `on_click` / `aria_label` |
//!
//! 键盘:上下键、Home/End 移动 roving focus,首字母跳转,Enter/Space 激活;
//! 鼠标点击同样聚焦并激活。附加动作是独立的可聚焦元素,由调用方提供。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement, gap_refinement,
    padding_refinement,
};
use fluent_tokens::{Radius, TextRole};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 菜单网格中的一行。
pub struct MenuGridItem {
    label: SharedString,
    aria_label: Option<SharedString>,
    sub_text: Option<SharedString>,
    icon: Option<AnyElement>,
    first_sub_action: Option<AnyElement>,
    second_sub_action: Option<AnyElement>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl MenuGridItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            aria_label: None,
            sub_text: None,
            icon: None,
            first_sub_action: None,
            second_sub_action: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn sub_text(mut self, text: impl Into<SharedString>) -> Self {
        self.sub_text = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn first_sub_action(mut self, action: impl IntoElement) -> Self {
        self.first_sub_action = Some(action.into_any_element());
        self
    }

    pub fn second_sub_action(mut self, action: impl IntoElement) -> Self {
        self.second_sub_action = Some(action.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

struct MenuGridState {
    focus_index: usize,
}

/// Fluent 菜单网格。
#[derive(IntoElement)]
pub struct MenuGrid {
    id: SharedString,
    items: Vec<MenuGridItem>,
    circular: bool,
}

impl MenuGrid {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            circular: true,
        }
    }

    pub fn item(mut self, item: MenuGridItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items<I>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = MenuGridItem>,
    {
        self.items.extend(items);
        self
    }

    /// 首尾方向键是否循环。对应 `circular`。
    pub fn circular(mut self, circular: bool) -> Self {
        self.circular = circular;
        self
    }
}

fn focus_handle(id: &SharedString, index: usize, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(
            ElementId::NamedChild(
                Arc::new(ElementId::Name(format!("{id}-menu-grid").into())),
                format!("item-{index}").into(),
            ),
            cx,
            |_, cx| cx.focus_handle(),
        )
        .read(cx)
        .clone()
}

impl RenderOnce for MenuGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let colors = theme.colors;
        let family = theme.font_family;
        let body = TextRole::Body1.style();
        let caption = TextRole::Caption1.style();
        let radius = theme.radius(Radius::Medium);
        let hover_bg = colors.neutral_background_1_hover;
        let pressed_bg = colors.neutral_background_1_pressed;
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-menu-grid-state", self.id).into()),
                cx,
                |_, _| Rc::new(RefCell::new(MenuGridState { focus_index: 0 })),
            )
            .read(cx)
            .clone();

        let mut handles: Vec<FocusHandle> = Vec::with_capacity(self.items.len());
        let mut labels: Vec<SharedString> = Vec::with_capacity(self.items.len());
        let mut rows: Vec<AnyElement> = Vec::with_capacity(self.items.len());
        let count = self.items.len();
        for (index, item) in self.items.into_iter().enumerate() {
            let focus = focus_handle(&self.id, index, window, cx);
            handles.push(focus.clone());
            labels.push(item.label.clone());
            let focused = state.borrow().focus_index == index;
            let tab_stop = focused || (index == 0 && count == 1);
            let focus = focus.tab_stop(tab_stop && !item.disabled);
            let disabled = item.disabled;
            let fg = if disabled {
                colors.neutral_foreground_disabled
            } else {
                colors.neutral_foreground_1
            };
            let muted = if disabled {
                colors.neutral_foreground_disabled
            } else {
                colors.neutral_foreground_3
            };
            let focus_color = colors.stroke_focus_2;
            let on_click = item.on_click;
            let state_for_mouse = state.clone();
            let focus_for_mouse = focus.clone();
            let focus_for_key = focus.clone();
            let aria_label = item
                .aria_label
                .unwrap_or_else(|| item.label.clone());

            let mut row = div()
                .id(ElementId::Name(
                    format!("{}-menu-grid-item-{index}", self.id).into(),
                ))
                .debug_selector(move || format!("menu-grid-item-{index}"))
                .track_focus(&focus)
                .tab_stop(tab_stop && !disabled)
                .role(Role::MenuItem)
                .aria_label(aria_label)
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.min_size.height = Some(px(40.0).into());
                    s.padding = padding_refinement(6.0, 8.0);
                    s.gap = gap_refinement(8.0, 0.0);
                    s.corner_radii = corners_refinement(radius);
                    s.border_widths = border_refinement(2.0);
                    s.border_color = Some(fluent_tokens::Color::TRANSPARENT.hsla());
                });
            if !disabled {
                let click_for_key = on_click.clone();
                row = row
                    .hover(move |mut s| {
                        s.background = Some(hover_bg.hsla().into());
                        s
                    })
                    .active(move |mut s| {
                        s.background = Some(pressed_bg.hsla().into());
                        s
                    })
                    .focus_visible(move |mut s| {
                        s.border_color = Some(focus_color.hsla());
                        s
                    })
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        focus_for_mouse.focus(window, cx);
                        state_for_mouse.borrow_mut().focus_index = index;
                        window.refresh();
                    })
                    .on_click(move |event, window, cx| {
                        if let Some(handler) = on_click.as_ref() {
                            handler(event, window, cx);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            focus_for_key.focus(window, cx);
                            if let Some(handler) = click_for_key.as_ref() {
                                handler(
                                    &ClickEvent::default(),
                                    window,
                                    cx,
                                );
                            }
                        }
                    });
            }

            if let Some(icon) = item.icon {
                row = row.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .style_with(|s| {
                            s.size.width = Some(px(20.0).into());
                            s.size.height = Some(px(20.0).into());
                        })
                        .text_color(fg.hsla())
                        .child(icon),
                );
            }
            let mut content = div().flex().flex_col().flex_1().style_with(|s| {
                s.gap = gap_refinement(0.0, 0.0);
                s.min_size.width = Some(px(0.0).into());
            });
            content = content.child(
                div()
                    .font_family(family)
                    .text_size(px(body.size()))
                    .line_height(px(body.line_height()))
                    .font_weight(FontWeight::from(body.weight.value() as f32))
                    .text_color(fg.hsla())
                    .child(item.label),
            );
            if let Some(sub_text) = item.sub_text {
                content = content.child(
                    div()
                        .font_family(family)
                        .text_size(px(caption.size()))
                        .line_height(px(caption.line_height()))
                        .text_color(muted.hsla())
                        .child(sub_text),
                );
            }
            row = row.child(content);
            if let Some(action) = item.first_sub_action {
                row = row.child(div().flex_none().child(action));
            }
            if let Some(action) = item.second_sub_action {
                row = row.child(div().flex_none().child(action));
            }
            if disabled {
                rows.push(row.a11y_disabled(true).into_any_element());
            } else {
                rows.push(row.into_any_element());
            }
        }

        let ctx_for_keys = state.clone();
        let handles_for_keys = handles.clone();
        let labels_for_keys = labels.clone();
        let circular = self.circular;
        let mut grid = div()
            .id(ElementId::Name(format!("{}-menu-grid", self.id).into()))
            .debug_selector(|| "menu-grid".into())
            .role(Role::Menu)
            .aria_label("Menu")
            .flex()
            .flex_col()
            .style_with(|s| {
                s.gap = gap_refinement(0.0, 2.0);
                s.min_size.width = Some(px(180.0).into());
                s.max_size.width = Some(px(320.0).into());
            })
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                let current = ctx_for_keys.borrow().focus_index;
                let next = match key {
                    "down" => {
                        if current + 1 < handles_for_keys.len() {
                            Some(current + 1)
                        } else if circular && !handles_for_keys.is_empty() {
                            Some(0)
                        } else {
                            None
                        }
                    }
                    "up" => {
                        if current > 0 {
                            Some(current - 1)
                        } else if circular && !handles_for_keys.is_empty() {
                            Some(handles_for_keys.len() - 1)
                        } else {
                            None
                        }
                    }
                    "home" => Some(0),
                    "end" => handles_for_keys.len().checked_sub(1),
                    _ => {
                        let mut typed = key.chars().next();
                        if typed.is_some_and(|ch| ch.is_alphanumeric()) {
                            let ch = typed.take().unwrap().to_ascii_lowercase();
                            labels_for_keys.iter().position(|label| {
                                label
                                    .chars()
                                    .next()
                                    .is_some_and(|first| first.to_ascii_lowercase() == ch)
                            })
                        } else {
                            None
                        }
                    }
                };
                if let Some(next) = next
                    && let Some(handle) = handles_for_keys.get(next)
                {
                    ctx_for_keys.borrow_mut().focus_index = next;
                    handle.focus(window, cx);
                    window.refresh();
                    window.prevent_default();
                }
            });
        grid = grid.children(rows);
        grid.into_any_element()
    }
}
