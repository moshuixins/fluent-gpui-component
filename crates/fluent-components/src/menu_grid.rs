//! Fluent 2 菜单网格。
//!
//! 对应 `@fluentui/react-menu-grid-preview` 的核心形态:菜单里的每一行
//! 是 [`MenuGridItem`],左侧图标、中间内容、右侧 1–2 个附加动作;整体
//! 是 `role=menu` 的网格列表。分组用 [`MenuGridGroup`](带组头);
//! 子菜单可直接用 `MenuGridItem::submenu(Menu)`,渲染成右侧「⋯」触发器。
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `circular` | 上下方向键在首尾循环(默认 true) |
//! | `MenuGridItem` | `icon` / `sub_text` / `first_sub_action` / `second_sub_action` / `submenu` / `disabled` / `on_click` / `aria_label` |
//! | `MenuGridRow` / `MenuGridCell` | 一行可放多个 cell,按 `span` 分配宽度(非对称网格) |
//! | `MenuGridGroup` | `header` + 多个 item/row,渲染 `role=group` 与组头 |
//!
//! 键盘:上下键、Home/End 移动 roving focus,首字母跳转,Enter/Space 激活。
//! 子菜单触发器是独立的可聚焦按钮,点击只展开菜单,不触发行的 `on_click`。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::{Radius, TextRole, Theme};
use gpui::{
    Anchor, AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use crate::icon::{Icon, IconName};
use crate::menu::Menu;
use crate::popover::Popover;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 菜单网格中的一行。
pub struct MenuGridItem {
    label: SharedString,
    aria_label: Option<SharedString>,
    sub_text: Option<SharedString>,
    icon: Option<AnyElement>,
    first_sub_action: Option<AnyElement>,
    second_sub_action: Option<AnyElement>,
    submenu: Option<Menu>,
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
            submenu: None,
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

    /// 子菜单,渲染为行尾「⋯」触发器。对应 Fluent 的 firstSubAction 子菜单。
    pub fn submenu(mut self, submenu: Menu) -> Self {
        self.submenu = Some(submenu);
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

/// 菜单网格中的一组行。对应 `MenuGridGroup` + `MenuGridGroupHeader`。
pub struct MenuGridGroup {
    header: Option<SharedString>,
    entries: Vec<GroupEntry>,
}

impl MenuGridGroup {
    pub fn new(header: impl Into<SharedString>) -> Self {
        Self {
            header: Some(header.into()),
            entries: Vec::new(),
        }
    }

    pub fn item(mut self, item: MenuGridItem) -> Self {
        self.entries.push(GroupEntry::Item(Box::new(item)));
        self
    }

    pub fn items<I>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = MenuGridItem>,
    {
        self.entries
            .extend(items.into_iter().map(|item| GroupEntry::Item(Box::new(item))));
        self
    }

    pub fn row(mut self, row: MenuGridRow) -> Self {
        self.entries.push(GroupEntry::Row(row));
        self
    }
}

/// 网格中的一个单元格:一个 item + 横向 span 权重。
pub struct MenuGridCell {
    item: MenuGridItem,
    span: u16,
}

impl MenuGridCell {
    pub fn new(item: MenuGridItem) -> Self {
        Self { item, span: 1 }
    }

    /// 横向占位权重(默认 1)。同一行内按 span 比例分配宽度。
    pub fn span(mut self, span: u16) -> Self {
        self.span = span.max(1);
        self
    }
}

/// 一行可以包含多个单元格,用于非对称网格布局。
pub struct MenuGridRow {
    cells: Vec<MenuGridCell>,
}

impl MenuGridRow {
    pub fn new() -> Self {
        Self { cells: Vec::new() }
    }

    pub fn cell(mut self, cell: MenuGridCell) -> Self {
        self.cells.push(cell);
        self
    }

    pub fn cells<I>(mut self, cells: I) -> Self
    where
        I: IntoIterator<Item = MenuGridCell>,
    {
        self.cells.extend(cells);
        self
    }
}

impl Default for MenuGridRow {
    fn default() -> Self {
        Self::new()
    }
}

enum GroupEntry {
    Item(Box<MenuGridItem>),
    Row(MenuGridRow),
}

enum Entry {
    Item(MenuGridItem),
    Group(MenuGridGroup),
    Row(MenuGridRow),
}

struct MenuGridState {
    focus_index: usize,
}

/// Fluent 菜单网格。
#[derive(IntoElement)]
pub struct MenuGrid {
    id: SharedString,
    entries: Vec<Entry>,
    circular: bool,
}

impl MenuGrid {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            circular: true,
        }
    }

    pub fn item(mut self, item: MenuGridItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn items<I>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = MenuGridItem>,
    {
        self.entries
            .extend(items.into_iter().map(Entry::Item));
        self
    }

    pub fn group(mut self, group: MenuGridGroup) -> Self {
        self.entries.push(Entry::Group(group));
        self
    }

    /// 追加一行可包含多个单元格的非对称网格。
    pub fn row(mut self, row: MenuGridRow) -> Self {
        self.entries.push(Entry::Row(row));
        self
    }

    /// 首尾方向键是否循环。对应 `circular`。
    pub fn circular(mut self, circular: bool) -> Self {
        self.circular = circular;
        self
    }
}

fn focus_handle(
    id: &SharedString,
    kind: &str,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    window
        .use_keyed_state(
            ElementId::NamedChild(
                Arc::new(ElementId::Name(format!("{id}-menu-grid").into())),
                format!("{kind}-{index}").into(),
            ),
            cx,
            |_, cx| cx.focus_handle(),
        )
        .read(cx)
        .clone()
}

#[allow(clippy::too_many_arguments)]
fn render_item_row(
    id: &SharedString,
    item: MenuGridItem,
    index: usize,
    total: usize,
    state: &Rc<RefCell<MenuGridState>>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, FocusHandle, SharedString) {
    let colors = theme.colors;
    let family = theme.font_family;
    let body = TextRole::Body1.style();
    let caption = TextRole::Caption1.style();
    let radius = theme.radius(Radius::Medium);
    let hover_bg = colors.neutral_background_1_hover;
    let pressed_bg = colors.neutral_background_1_pressed;
    let focus = focus_handle(id, "item", index, window, cx);
    let label = item.label.clone();
    let focused = state.borrow().focus_index == index;
    let tab_stop = focused || (index == 0 && total == 1);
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
    let aria_label = item.aria_label.unwrap_or_else(|| item.label.clone());

    let mut row = div()
        .id(ElementId::Name(
            format!("{id}-menu-grid-item-{index}").into(),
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
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                focus_for_mouse.focus(window, cx);
                state_for_mouse.borrow_mut().focus_index = index;
                window.refresh();
            })
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    focus_for_key.focus(window, cx);
                    if let Some(handler) = click_for_key.as_ref() {
                        handler(&ClickEvent::default(), window, cx);
                    }
                }
            });
    }

    // 主区域:点击/键盘激活只作用于图标 + 内容,子动作不触发行回调。
    let mut main = div()
        .id(ElementId::Name(
            format!("{id}-menu-grid-main-{index}").into(),
        ))
        .flex()
        .items_center()
        .flex_1()
        .style_with(|s| {
            s.gap = gap_refinement(8.0, 0.0);
            s.min_size.width = Some(px(0.0).into());
        });
    if let Some(icon) = item.icon {
        main = main.child(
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
    main = main.child(content);
    if !disabled
        && let Some(handler) = on_click
    {
        main = main
            .cursor_pointer()
            .on_click(move |event, window, cx| handler(event, window, cx));
    }
    row = row.child(main);

    if let Some(submenu) = item.submenu {
        row = row.child(submenu_trigger(id, index, submenu, theme, window, cx));
    }
    if let Some(action) = item.first_sub_action {
        row = row.child(div().flex_none().child(action));
    }
    if let Some(action) = item.second_sub_action {
        row = row.child(div().flex_none().child(action));
    }
    let row = if disabled {
        row.a11y_disabled(true).into_any_element()
    } else {
        row.into_any_element()
    };
    (row, focus, label)
}

fn submenu_trigger(
    id: &SharedString,
    index: usize,
    submenu: Menu,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let colors = theme.colors;
    let focus = focus_handle(id, "submenu", index, window, cx);
    let focus_for_mouse = focus.clone();
    let hover_bg = colors.neutral_background_1_hover;
    let focus_color = colors.stroke_focus_2;
    let radius = theme.radius(Radius::Medium);
    let trigger = div()
        .id(ElementId::Name(
            format!("{id}-menu-grid-submenu-trigger-{index}").into(),
        ))
        .debug_selector(|| "menu-grid-submenu-trigger".into())
        .track_focus(&focus)
        .tab_stop(true)
        .role(Role::Button)
        .aria_label("More actions")
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            s.size.width = Some(px(20.0).into());
            s.size.height = Some(px(20.0).into());
            s.corner_radii = corners_refinement(radius);
            s.border_widths = border_refinement(2.0);
            s.border_color = Some(fluent_tokens::Color::TRANSPARENT.hsla());
            s.text.color = Some(colors.neutral_foreground_2.hsla());
        })
        .hover(move |mut s| {
            s.background = Some(hover_bg.hsla().into());
            s
        })
        .focus_visible(move |mut s| {
            s.border_color = Some(focus_color.hsla());
            s
        })
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            focus_for_mouse.focus(window, cx);
        })
        .child(
            Icon::new(IconName::MoreHorizontal)
                .size(20.0)
                .color(colors.neutral_foreground_2),
        )
        .into_any_element();
    Popover::new(ElementId::Name(
        format!("{id}-menu-grid-submenu-{index}").into(),
    ))
    .padding(4.0)
    .offset(4.0)
    .anchor(Anchor::RightCenter)
    .trigger(move |_, _, _| trigger)
    .content(move |_, _| {
        div()
            .debug_selector(|| "menu-grid-submenu".into())
            .child(submenu)
            .into_any_element()
    })
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_row(
    id: &SharedString,
    row: MenuGridRow,
    total: usize,
    state: &Rc<RefCell<MenuGridState>>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
    item_index: &mut usize,
    handles: &mut Vec<FocusHandle>,
    labels: &mut Vec<SharedString>,
    nav_row: &mut Vec<usize>,
    debug_row: usize,
) -> AnyElement {
    let mut row_el = div()
        .id(ElementId::Name(
            format!("{id}-menu-grid-row-{debug_row}").into(),
        ))
        .debug_selector(move || format!("menu-grid-row-{debug_row}"))
        .role(Role::Group)
        .flex()
        .style_with(|s| s.gap = gap_refinement(2.0, 0.0));
    for cell in row.cells {
        let span = cell.span.max(1) as f32;
        let index = *item_index;
        let (item_row, focus, label) = render_item_row(
            id,
            cell.item,
            index,
            total,
            state,
            theme,
            window,
            cx,
        );
        handles.push(focus);
        labels.push(label);
        nav_row.push(index);
        *item_index += 1;
        row_el = row_el.child(
            div()
                .debug_selector(move || format!("menu-grid-cell-{index}"))
                .style_with(move |s| {
                    s.flex_grow = Some(span);
                    s.flex_basis = Some(px(0.0).into());
                    s.min_size.width = Some(px(0.0).into());
                })
                .child(item_row),
        );
    }
    row_el.into_any_element()
}

fn group_header_view(
    id: &SharedString,
    index: usize,
    label: SharedString,
    theme: &Theme,
) -> AnyElement {
    let role = TextRole::Caption1Strong.style();
    div()
        .id(ElementId::Name(
            format!("{id}-menu-grid-group-header-{index}").into(),
        ))
        .debug_selector(|| "menu-grid-group-header".into())
        .role(Role::Group)
        .aria_label(label.clone())
        .flex()
        .items_center()
        .style_with(|s| {
            s.size.height = Some(px(32.0).into());
            s.padding = padding_refinement(0.0, 8.0);
        })
        .font_family(theme.font_family)
        .text_size(px(role.size()))
        .line_height(px(role.line_height()))
        .font_weight(FontWeight::from(role.weight.value() as f32))
        .text_color(theme.colors.neutral_foreground_3.hsla())
        .child(label)
        .into_any_element()
}

impl RenderOnce for MenuGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-menu-grid-state", self.id).into()),
                cx,
                |_, _| Rc::new(RefCell::new(MenuGridState { focus_index: 0 })),
            )
            .read(cx)
            .clone();
        let group_item_count = |group: &MenuGridGroup| {
            group
                .entries
                .iter()
                .map(|entry| match entry {
                    GroupEntry::Item(_) => 1,
                    GroupEntry::Row(row) => row.cells.len(),
                })
                .sum::<usize>()
        };
        let total = self
            .entries
            .iter()
            .map(|entry| match entry {
                Entry::Item(_) => 1,
                Entry::Group(group) => group_item_count(group),
                Entry::Row(row) => row.cells.len(),
            })
            .sum::<usize>();

        let mut handles: Vec<FocusHandle> = Vec::with_capacity(total);
        let mut labels: Vec<SharedString> = Vec::with_capacity(total);
        let mut rows: Vec<AnyElement> = Vec::with_capacity(self.entries.len());
        let mut nav_rows: Vec<Vec<usize>> = Vec::new();
        let mut item_index = 0usize;
        for entry in self.entries {
            match entry {
                Entry::Item(item) => {
                    let (row, focus, label) =
                        render_item_row(&self.id, item, item_index, total, &state, &theme, window, cx);
                    handles.push(focus);
                    labels.push(label);
                    rows.push(row);
                    nav_rows.push(vec![item_index]);
                    item_index += 1;
                }
                Entry::Group(group) => {
                    let header_id = item_index;
                    let mut group_el = div()
                        .id(ElementId::Name(
                            format!("{}-menu-grid-group-{header_id}", self.id).into(),
                        ))
                        .role(Role::Group)
                        .aria_label(
                            group
                                .header
                                .clone()
                                .unwrap_or_else(|| SharedString::from("Group")),
                        )
                        .flex()
                        .flex_col()
                        .style_with(|s| s.gap = gap_refinement(0.0, 2.0));
                    if let Some(header) = group.header {
                        group_el =
                            group_el.child(group_header_view(&self.id, header_id, header, &theme));
                    }
                    for group_entry in group.entries {
                        match group_entry {
                            GroupEntry::Item(item) => {
                                let (row, focus, label) = render_item_row(
                                    &self.id,
                                    *item,
                                    item_index,
                                    total,
                                    &state,
                                    &theme,
                                    window,
                                    cx,
                                );
                                handles.push(focus);
                                labels.push(label);
                                group_el = group_el.child(row);
                                nav_rows.push(vec![item_index]);
                                item_index += 1;
                            }
                            GroupEntry::Row(row) => {
                                let debug_row = nav_rows.len();
                                let mut nav_row = Vec::new();
                                let row_el = render_row(
                                    &self.id,
                                    row,
                                    total,
                                    &state,
                                    &theme,
                                    window,
                                    cx,
                                    &mut item_index,
                                    &mut handles,
                                    &mut labels,
                                    &mut nav_row,
                                    debug_row,
                                );
                                if !nav_row.is_empty() {
                                    nav_rows.push(nav_row);
                                    group_el = group_el.child(row_el);
                                }
                            }
                        }
                    }
                    rows.push(group_el.into_any_element());
                }
                Entry::Row(row) => {
                    let debug_row = nav_rows.len();
                    let mut nav_row = Vec::new();
                    let row_el = render_row(
                        &self.id,
                        row,
                        total,
                        &state,
                        &theme,
                        window,
                        cx,
                        &mut item_index,
                        &mut handles,
                        &mut labels,
                        &mut nav_row,
                        debug_row,
                    );
                    if !nav_row.is_empty() {
                        nav_rows.push(nav_row);
                        rows.push(row_el);
                    }
                }
            }
        }

        let ctx_for_keys = state.clone();
        let handles_for_keys = handles.clone();
        let labels_for_keys = labels.clone();
        let nav_rows_for_keys = nav_rows.clone();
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
                let position = nav_rows_for_keys
                    .iter()
                    .enumerate()
                    .find_map(|(row, cells)| {
                        cells
                            .iter()
                            .position(|item| *item == current)
                            .map(|column| (row, column))
                    });
                let next = match key {
                    "left" => position.and_then(|(row, column)| {
                        column
                            .checked_sub(1)
                            .and_then(|column| nav_rows_for_keys[row].get(column).copied())
                    }),
                    "right" => position.and_then(|(row, column)| {
                        nav_rows_for_keys[row].get(column + 1).copied()
                    }),
                    "down" => {
                        let Some((row, column)) = position else {
                            return;
                        };
                        let mut next_row = row + 1;
                        if next_row >= nav_rows_for_keys.len() {
                            if !circular || nav_rows_for_keys.is_empty() {
                                return;
                            }
                            next_row = 0;
                        }
                        let cells = &nav_rows_for_keys[next_row];
                        cells.get(column.min(cells.len().saturating_sub(1))).copied()
                    }
                    "up" => {
                        let Some((row, column)) = position else {
                            return;
                        };
                        let next_row = if row > 0 {
                            row - 1
                        } else if circular && !nav_rows_for_keys.is_empty() {
                            nav_rows_for_keys.len() - 1
                        } else {
                            return;
                        };
                        let cells = &nav_rows_for_keys[next_row];
                        cells.get(column.min(cells.len().saturating_sub(1))).copied()
                    }
                    "home" => nav_rows_for_keys
                        .first()
                        .and_then(|cells| cells.first().copied())
                        .or(Some(0)),
                    "end" => nav_rows_for_keys
                        .last()
                        .and_then(|cells| cells.last().copied())
                        .or_else(|| handles_for_keys.len().checked_sub(1)),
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
