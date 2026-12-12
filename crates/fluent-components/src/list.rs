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
//! 使用 gpui 的可变高度 `list` 做虚拟化:每行高度由内容(或
//! `ListItem::height`)决定,列表状态缓存测量结果;条目内容变化时通过
//! `remeasure` 重测。`List::group(ListGroup::new(...).item(...))` 插入
//! 32px 的分组标题,标题不参与选择与键盘导航。整个列表是一个 Tab 停靠点:
//! Up/Down/Home/End 在可选项之间移动(跳过分组标题)并滚动到可见区,
//! Enter/Space 切换选中;鼠标点击行同时聚焦、设置活动行并切换选中。
//! 无显式高度时最小行高 40、上下 padding 8,带 secondary text 的行自然更高。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement, padding_refinement};
use fluent_tokens::TextRole;
use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ListAlignment, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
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
    height: Option<f32>,
    header: bool,
}

impl ListItem {
    pub fn new(value: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            secondary_text: None,
            icon: None,
            disabled: false,
            height: None,
            header: false,
        }
    }

    /// 分组标题行:不可选、不参与键盘导航。
    fn group_header(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            value: label.clone(),
            text: label,
            secondary_text: None,
            icon: None,
            disabled: false,
            height: None,
            header: true,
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

    /// 显式行高;不设时由内容自然撑开(最小 40,上下 padding 8)。
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(16.0));
        self
    }
}

/// 一个列表分组:标题 + 子项。
pub struct ListGroup {
    header: SharedString,
    items: Vec<ListItem>,
}

impl ListGroup {
    pub fn new(header: impl Into<SharedString>) -> Self {
        Self {
            header: header.into(),
            items: Vec::new(),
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

    /// 追加一个分组(标题 + 子项)。
    pub fn group(mut self, group: ListGroup) -> Self {
        self.items.push(ListItem::group_header(group.header));
        self.items.extend(group.items);
        self
    }
}

fn next_item(items: &[ListItem], from: usize, delta: isize) -> Option<usize> {
    let mut index = from as isize + delta;
    while index >= 0 && (index as usize) < items.len() {
        let index_usize = index as usize;
        if !items[index_usize].header {
            return Some(index_usize);
        }
        index += delta;
    }
    None
}

fn first_item(items: &[ListItem]) -> Option<usize> {
    items.iter().position(|item| !item.header)
}

fn last_item(items: &[ListItem]) -> Option<usize> {
    items.iter().rposition(|item| !item.header)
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

    /// 追加一个分组(标题 + 子项)。
    pub fn group(mut self, group: ListGroup) -> Self {
        self.items.push(ListItem::group_header(group.header));
        self.items.extend(group.items);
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

        let signature = self.items.iter().fold(self.items.len() as u64, |hash, item| {
            let mut hash = hash.wrapping_mul(1_099_511_628_211);
            hash = hash.wrapping_add(u64::from(item.header));
            hash = hash.wrapping_add(item.text.len() as u64);
            hash = hash.wrapping_mul(31).wrapping_add(item.value.len() as u64);
            hash = hash.wrapping_add(item.secondary_text.as_ref().map_or(0, |text| text.len()) as u64);
            hash = hash.wrapping_mul(31).wrapping_add(item.icon.as_ref().map_or(0, |icon| icon.len()) as u64);
            hash.wrapping_add(item.height.unwrap_or(0.0).to_bits() as u64)
        });
        let items = Rc::new(self.items);
        let len = items.len();
        {
            let mut state = state.borrow_mut();
            let active = state.active.unwrap_or_else(|| first_item(&items).unwrap_or(0));
            state.active = if items.get(active).is_some_and(|item| !item.header) {
                Some(active)
            } else {
                first_item(&items)
            };
        }
        let list_state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-list-rows-state", self.id).into()),
                cx,
                move |_, _| gpui::ListState::new(len, ListAlignment::Top, px(200.0)),
            )
            .read(cx)
            .clone();
        let signature_state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-list-signature", self.id).into()),
                cx,
                move |_, _| Rc::new(Cell::new(signature)),
            )
            .read(cx)
            .clone();
        if list_state.item_count() != len {
            list_state.reset(len);
            signature_state.set(signature);
        } else if signature_state.get() != signature {
            signature_state.set(signature);
            list_state.remeasure();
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
                if item.header || item.disabled {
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

        let list = gpui::list(list_state.clone(), move |index, window, _cx| {
            let item = &items_for_rows[index];
            if item.header {
                return div()
                    .id(ElementId::Name(
                        format!("{list_id}-group-header-{index}").into(),
                    ))
                    .debug_selector(move || format!("list-group-header-{index}"))
                    .role(Role::ListItem)
                    .aria_label(item.text.clone())
                    .flex()
                    .items_center()
                    .style_with(move |s| {
                        s.size.height = Some(px(32.0).into());
                        s.size.width = Some(gpui::relative(1.0).into());
                        s.padding = padding_refinement(0.0, 12.0);
                        s.text.color = Some(muted.hsla());
                    })
                    .font_family(family)
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(gpui::FontWeight::from(600.0))
                    .child(item.text.clone())
                    .into_any_element();
            }
            let focused = focus_for_list.is_focused(window);
            let active = state_for_list.borrow().active;
            let selected = selected_for_list.contains(&item.value);
            let is_active = focused && active == Some(index);
            let click_toggle = toggle_for_list.clone();
            let focus_for_press = focus_for_list.clone();
            let disabled = item.disabled;
            let explicit_height = item.height;
            let list_item_debug = index;
            let mut row = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{list_id}-list").into())),
                    format!("row-{index}").into(),
                ))
                .debug_selector(move || format!("list-item-{list_item_debug}"))
                .role(Role::ListItem)
                .aria_label(item.text.clone())
                .aria_selected(selected)
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.width = Some(gpui::relative(1.0).into());
                    s.padding = padding_refinement(
                        if explicit_height.is_some() { 0.0 } else { 8.0 },
                        12.0,
                    );
                    if let Some(height) = explicit_height {
                        s.size.height = Some(px(height).into());
                    } else {
                        s.min_size.height = Some(px(40.0).into());
                    }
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
            let mut text = div().flex_1().flex().flex_col();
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
        .size_full();

        let focus_for_keys = focus.clone();
        let state_for_keys = state.clone();
        let toggle_for_keys = toggle.clone();
        let list_state_for_keys = list_state.clone();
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
                let active = state_for_keys
                    .borrow()
                    .active
                    .unwrap_or_else(|| first_item(&items_for_keys).unwrap_or(0));
                match key {
                    "down" => {
                        if let Some(next) = next_item(&items_for_keys, active, 1) {
                            state_for_keys.borrow_mut().active = Some(next);
                            list_state_for_keys.scroll_to_reveal_item(next);
                            window.prevent_default();
                            window.refresh();
                        }
                    }
                    "up" => {
                        if let Some(next) = next_item(&items_for_keys, active, -1) {
                            state_for_keys.borrow_mut().active = Some(next);
                            list_state_for_keys.scroll_to_reveal_item(next);
                            window.prevent_default();
                            window.refresh();
                        }
                    }
                    "home" => {
                        if let Some(next) = first_item(&items_for_keys) {
                            state_for_keys.borrow_mut().active = Some(next);
                            list_state_for_keys.scroll_to_reveal_item(next);
                            window.prevent_default();
                            window.refresh();
                        }
                    }
                    "end" => {
                        if let Some(next) = last_item(&items_for_keys) {
                            state_for_keys.borrow_mut().active = Some(next);
                            list_state_for_keys.scroll_to_reveal_item(next);
                            window.prevent_default();
                            window.refresh();
                        }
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
