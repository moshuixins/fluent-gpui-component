//! Fluent 2 列表。
//!
//! 对应 React v9 `List` / `ListItem`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `selection_mode` | single(默认)/ multiselect / none |
//! | `selected_items` / `default_selected_items` | 受控 / 非受控选中集合 |
//! | `on_selection_change` | 选中集合变化 |
//! | `height` | 虚拟列表视口高度(默认 240) |
//!
//! 使用 gpui 的 `uniform_list` 做固定行高虚拟化。整个列表是一个 Tab 停靠点:
//! Up/Down/Home/End 移动活动行,Enter/Space 切换选中;鼠标点击行同时聚焦、
//! 设置活动行并切换选中。行高 40,选中 `NeutralBackground1Selected`,
//! 活动行在列表聚焦时显示 2px 内嵌焦点环。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement, padding_refinement};
use fluent_tokens::TextRole;
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px, uniform_list,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// 选中模式。对应 Fluent 的 `selectionMode`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ListSelectionMode {
    #[default]
    Single,
    Multiselect,
    None,
}

/// 一个列表项。
#[derive(Clone)]
pub struct ListItem {
    value: SharedString,
    text: SharedString,
    secondary_text: Option<SharedString>,
    icon: Option<SharedString>,
    disabled: bool,
}

impl ListItem {
    pub fn new(value: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            secondary_text: None,
            icon: None,
            disabled: false,
        }
    }

    pub fn secondary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_text = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

struct ListState {
    selected: Vec<SharedString>,
    active: Option<usize>,
}

type SelectionHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type ToggleHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Fluent 列表。
#[derive(IntoElement)]
pub struct List {
    id: SharedString,
    items: Vec<ListItem>,
    selection_mode: ListSelectionMode,
    selected_items: Option<Vec<SharedString>>,
    default_selected_items: Vec<SharedString>,
    height: f32,
    aria_label: Option<SharedString>,
    on_selection_change: Option<SelectionHandler>,
}

impl List {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selection_mode: ListSelectionMode::Single,
            selected_items: None,
            default_selected_items: Vec::new(),
            height: 240.0,
            aria_label: None,
            on_selection_change: None,
        }
    }

    pub fn item(mut self, item: ListItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ListItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn selection_mode(mut self, mode: ListSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn selected_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.selected_items = Some(items.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_selected_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.default_selected_items = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_selection_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for List {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let selected_bg = c.neutral_background_1_selected;
        let hover_bg = c.neutral_background_1_hover;
        let pressed_bg = c.neutral_background_1_pressed;
        let fg = c.neutral_foreground_1;
        let muted = c.neutral_foreground_2;
        let disabled_fg = c.neutral_foreground_disabled;
        let focus_color = c.stroke_focus_2;
        let role = TextRole::Body1.style();
        let family = theme.font_family;
        let height = self.height;
        let mode = self.selection_mode;
        let row_height = 40.0;

        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-list-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(ListState {
                        selected: self.default_selected_items.clone(),
                        active: None,
                    }))
                },
            )
            .read(cx)
            .clone();
        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-list-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(true);
        let selected = self
            .selected_items
            .clone()
            .unwrap_or_else(|| state.borrow().selected.clone());

        let items = Rc::new(self.items);
        let len = items.len();
        {
            let mut state = state.borrow_mut();
            let active = state.active.unwrap_or(0);
            state.active = Some(if len == 0 { 0 } else { active.min(len - 1) });
        }

        let toggle: ToggleHandler = Rc::new({
            let state = state.clone();
            let items = items.clone();
            let selected = selected.clone();
            let on_selection_change = self.on_selection_change.clone();
            move |index, window, cx| {
                let Some(item) = items.get(index) else {
                    return;
                };
                if item.disabled {
                    return;
                }
                state.borrow_mut().active = Some(index);
                if mode == ListSelectionMode::None {
                    window.refresh();
                    return;
                }
                let mut next = selected.clone();
                let value = &item.value;
                match mode {
                    ListSelectionMode::Single => {
                        if next.first() == Some(value) {
                            next.clear();
                        } else {
                            next = vec![value.clone()];
                        }
                    }
                    ListSelectionMode::Multiselect => {
                        if let Some(position) = next.iter().position(|existing| existing == value) {
                            next.remove(position);
                        } else {
                            next.push(value.clone());
                        }
                    }
                    ListSelectionMode::None => {}
                }
                state.borrow_mut().selected = next.clone();
                if let Some(handler) = on_selection_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            }
        });

        let items_for_rows = items.clone();
        let items_for_keys = items.clone();
        let state_for_list = state.clone();
        let toggle_for_list = toggle.clone();
        let focus_for_list = focus.clone();
        let list_id = self.id.clone();
        let selected_for_list = selected.clone();

        let list = uniform_list(
            ElementId::Name(format!("{}-list-rows", self.id).into()),
            len,
            move |range, window, _cx| {
                let focused = focus_for_list.is_focused(window);
                let active = state_for_list.borrow().active;
                range
                    .map(|index| {
                        let item = &items_for_rows[index];
                        let selected = selected_for_list.contains(&item.value);
                        let is_active = focused && active == Some(index);
                        let click_toggle = toggle_for_list.clone();
                        let focus_for_press = focus_for_list.clone();
                        let disabled = item.disabled;
                        let mut row = div()
                            .id(ElementId::NamedChild(
                                Arc::new(ElementId::Name(format!("{list_id}-list").into())),
                                format!("row-{index}").into(),
                            ))
                            .debug_selector(|| "list-item".into())
                            .role(Role::ListItem)
                            .aria_label(item.text.clone())
                            .aria_selected(selected)
                            .flex()
                            .items_center()
                            .style_with(move |s| {
                                s.size.height = Some(px(row_height).into());
                                s.padding = padding_refinement(0.0, 12.0);
                                s.gap = gap_refinement(8.0, 0.0);
                                s.background = Some(if selected {
                                    selected_bg.hsla().into()
                                } else {
                                    gpui::transparent_black().into()
                                });
                                s.text.color = Some(if disabled { disabled_fg } else { fg }.hsla());
                                if is_active {
                                    s.box_shadow = Some(vec![gpui::BoxShadow {
                                        color: focus_color.hsla(),
                                        offset: gpui::point(px(0.0), px(0.0)),
                                        blur_radius: px(0.0),
                                        spread_radius: px(2.0),
                                        inset: true,
                                    }]);
                                }
                            })
                            .font_family(family)
                            .text_size(px(role.size()))
                            .line_height(px(role.line_height()))
                            .when(!disabled, |this| {
                                this.cursor_pointer()
                                    .hover(move |mut s| {
                                        if !selected {
                                            s.background = Some(hover_bg.hsla().into());
                                        }
                                        s
                                    })
                                    .active(move |mut s| {
                                        s.background = Some(pressed_bg.hsla().into());
                                        s
                                    })
                                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                                        focus_for_press.focus(window, cx);
                                    })
                                    .on_click(move |_, window, cx| click_toggle(index, window, cx))
                            });
                        if let Some(icon) = &item.icon {
                            row = row.child(
                                div()
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .line_height(gpui::relative(1.0))
                                    .text_size(px(20.0))
                                    .text_color(muted.hsla())
                                    .child(icon.clone()),
                            );
                        }
                        let mut text = div().flex_1().flex().flex_col().style_with(|s| {
                            s.gap = gap_refinement(0.0, 0.0);
                        });
                        text = text.child(div().truncate().child(item.text.clone()));
                        if let Some(secondary) = &item.secondary_text {
                            text = text.child(
                                div()
                                    .truncate()
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(muted.hsla())
                                    .child(secondary.clone()),
                            );
                        }
                        row.child(text).into_any_element()
                    })
                    .collect::<Vec<AnyElement>>()
            },
        )
        .size_full();

        let focus_for_keys = focus.clone();
        let state_for_keys = state.clone();
        let toggle_for_keys = toggle.clone();
        div()
            .id(ElementId::Name(format!("{}-list", self.id).into()))
            .debug_selector(|| "list".into())
            .role(Role::List)
            .when_some(self.aria_label.clone(), |this, label| this.aria_label(label))
            .track_focus(&focus)
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                focus_for_keys.focus(window, cx);
            })
            .on_key_down(move |event, window, cx| {
                let key = event.keystroke.key.as_str();
                let len = items_for_keys.len();
                if len == 0 {
                    return;
                }
                let active = state_for_keys.borrow().active.unwrap_or(0);
                match key {
                    "down" => {
                        state_for_keys.borrow_mut().active = Some((active + 1).min(len - 1));
                        window.prevent_default();
                        window.refresh();
                    }
                    "up" => {
                        state_for_keys.borrow_mut().active = Some(active.saturating_sub(1));
                        window.prevent_default();
                        window.refresh();
                    }
                    "home" => {
                        state_for_keys.borrow_mut().active = Some(0);
                        window.prevent_default();
                        window.refresh();
                    }
                    "end" => {
                        state_for_keys.borrow_mut().active = Some(len - 1);
                        window.prevent_default();
                        window.refresh();
                    }
                    "enter" | "space" => {
                        toggle_for_keys(active, window, cx);
                        window.prevent_default();
                    }
                    _ => {}
                }
            })
            .style_with(move |s| {
                s.size.height = Some(px(height).into());
                s.size.width = Some(gpui::relative(1.0).into());
                s.corner_radii = fluent_base::corners_refinement(4.0);
            })
            .child(list)
    }
}
