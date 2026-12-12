//! Fluent 2 导航。
//!
//! 对应 React v9 的 `Nav` / `NavItem` / `NavCategory` / `NavSubItem` /
//! `NavSectionHeader` / `NavDivider`:
//!
//! - 单选:`selectedValue` / `defaultSelectedValue` / `onSelectedChange`;
//! - 项支持 `icon` / `badge` / `disabled` / `href`;
//! - 分类可展开收起,子项缩进 32px;分类展开状态由组件内部维护
//!   (`default_expanded` 控制初始值);
//! - 分区标题 12px semibold,分隔线 1px。
//!
//! 选中项:`NeutralBackground1Selected` 底 + 左侧 3px
//! `CompoundBrandStroke` 指示条 + semibold;hover/pressed 用对应中性底色。
//! 默认 `tabbable(false)`:整个导航只有一个 Tab 停靠点,Up/Down/Left/Right
//! 在项之间移动并展开/收起分类;`tabbable(true)` 时每项都进入 Tab 序。
//! 分类头用 `aria-expanded`。
//! `max_items` 可限制根级条目;`collapse_width` 在窄容器下自动只保留
//! `narrow_max_items` 个条目,其余进入末尾的 "More" Popover 菜单。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::TextRole;
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use crate::icon::{Icon, IconName};
use crate::menu::{Menu, MenuItem};
use crate::popover::Popover;

type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// 导航项。
pub struct NavItem {
    value: SharedString,
    text: SharedString,
    icon: Option<AnyElement>,
    badge: Option<AnyElement>,
    disabled: bool,
    href: Option<SharedString>,
}

impl NavItem {
    pub fn new(value: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            icon: None,
            badge: None,
            disabled: false,
            href: None,
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 项尾的徽标/计数。
    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }
}

impl RenderOnce for NavItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().child(self.text)
    }
}

/// 可展开的分类。
pub struct NavCategory {
    value: SharedString,
    text: SharedString,
    icon: Option<AnyElement>,
    badge: Option<AnyElement>,
    disabled: bool,
    default_expanded: bool,
    items: Vec<NavItem>,
}

impl NavCategory {
    pub fn new(value: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            icon: None,
            badge: None,
            disabled: false,
            default_expanded: false,
            items: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self {
        self.items.extend(items);
        self
    }
}

enum NavEntry {
    Item(NavItem),
    Category(NavCategory),
    Section(SharedString),
    Divider,
}

struct NavState {
    selected: Option<SharedString>,
    expanded: Vec<SharedString>,
    /// Roving tabindex:当前应进入 Tab 序的项。箭头移动/选择时更新。
    tab_stop: Option<SharedString>,
}

/// 箭头导航可落点的类型。
#[derive(Clone, Copy, PartialEq, Eq)]
enum NavFocusKind {
    Item,
    Category,
    Child,
    Overflow,
}

#[derive(Clone)]
struct NavFocusTarget {
    handle: FocusHandle,
    value: SharedString,
    kind: NavFocusKind,
    parent: Option<SharedString>,
}

/// Fluent 导航。
#[derive(IntoElement)]
pub struct Nav {
    id: SharedString,
    entries: Vec<NavEntry>,
    selected_value: Option<SharedString>,
    default_selected_value: Option<SharedString>,
    aria_label: Option<SharedString>,
    max_items: Option<usize>,
    collapse_width: Option<f32>,
    narrow_max_items: usize,
    tabbable: bool,
    on_select: Option<SelectHandler>,
}

impl Nav {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            selected_value: None,
            default_selected_value: None,
            aria_label: None,
            max_items: None,
            collapse_width: None,
            narrow_max_items: 3,
            tabbable: false,
            on_select: None,
        }
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.entries.push(NavEntry::Item(item));
        self
    }

    pub fn category(mut self, category: NavCategory) -> Self {
        self.entries.push(NavEntry::Category(category));
        self
    }

    pub fn section(mut self, title: impl Into<SharedString>) -> Self {
        self.entries.push(NavEntry::Section(title.into()));
        self
    }

    pub fn divider(mut self) -> Self {
        self.entries.push(NavEntry::Divider);
        self
    }

    pub fn selected_value(mut self, value: impl Into<SharedString>) -> Self {
        self.selected_value = Some(value.into());
        self
    }

    pub fn default_selected_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_selected_value = Some(value.into());
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 最多渲染多少个根级条目,其余进入 "More" 菜单。
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = Some(max_items.max(1));
        self
    }

    /// 当导航宽度小于该值时,只保留 `narrow_max_items` 个条目,其余进入
    /// "More" 菜单;宽度恢复后自动展开。
    pub fn collapse_width(mut self, width: f32) -> Self {
        self.collapse_width = Some(width.max(1.0));
        self
    }

    /// 窄容器下保留的根级条目数(默认 3)。
    pub fn narrow_max_items(mut self, max_items: usize) -> Self {
        self.narrow_max_items = max_items.max(1);
        self
    }

    /// 是否让每一项都进入 Tab 序。Fluent 默认 `false`(单一 Tab 停靠点 +
    /// 方向键导航);设为 `true` 时可用 Tab 逐项访问。
    pub fn tabbable(mut self, tabbable: bool) -> Self {
        self.tabbable = tabbable;
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Nav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let selected_color = c.neutral_background_1_selected;
        let hover_color = c.neutral_background_1_hover;
        let pressed_color = c.neutral_background_1_pressed;
        let fg = c.neutral_foreground_1;
        let muted = c.neutral_foreground_2;
        let disabled_fg = c.neutral_foreground_disabled;
        let indicator = c.compound_brand_stroke;
        let hover_fg = c.neutral_foreground_1;
        let focus_color = c.stroke_focus_2;
        let divider_color = c.neutral_stroke_2;
        let family = theme.font_family;
        let item_role = TextRole::Body1.style();
        let section_role = TextRole::Caption1Strong.style();

        let expanded_default: Vec<SharedString> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                NavEntry::Category(category) if category.default_expanded => {
                    Some(category.value.clone())
                }
                _ => None,
            })
            .collect();
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-nav-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(NavState {
                        selected: self.default_selected_value.clone(),
                        expanded: expanded_default,
                        tab_stop: self.default_selected_value.clone(),
                    }))
                },
            )
            .read(cx)
            .clone();
        let selected = self
            .selected_value
            .clone()
            .or_else(|| state.borrow().selected.clone());

        let select: SelectHandler = {
            let state = state.clone();
            let on_select = self.on_select.clone();
            Rc::new(move |value, window, cx| {
                state.borrow_mut().selected = Some(value.clone());
                state.borrow_mut().tab_stop = Some(value.clone());
                if let Some(handler) = on_select.as_ref() {
                    handler(value, window, cx);
                }
                window.refresh();
            })
        };

        let collapse_width = self.collapse_width;
        let narrow_state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-nav-narrow", self.id).into()),
                cx,
                |_, _| Rc::new(Cell::new(false)),
            )
            .read(cx)
            .clone();
        let narrow = collapse_width.is_some() && narrow_state.get();
        let cap = self
            .max_items
            .unwrap_or(usize::MAX)
            .min(if narrow {
                self.narrow_max_items
            } else {
                usize::MAX
            });
        let mut entries = self.entries;
        let split = cap.min(entries.len());
        let hidden_entries = entries.split_off(split);
        let fill_width = collapse_width.is_some();

        // Roving tabindex:优先使用上一次箭头/选择落点,其次当前选中项,
        // 都不可见时退回第一个可用项。
        let tabbable = self.tabbable;
        let tab_stop_value = {
            let nav_state = state.borrow();
            let candidate = nav_state
                .tab_stop
                .clone()
                .or_else(|| selected.clone());
            candidate
                .filter(|value| nav_value_is_visible(&entries, &nav_state.expanded, value))
                .or_else(|| first_focusable_value(&entries, &nav_state.expanded))
        };

        let mut root = div()
            .id(ElementId::Name(format!("{}-nav", self.id).into()))
            .debug_selector(|| "nav".into())
            .role(Role::Navigation)
            .when_some(self.aria_label.clone(), |this, label| this.aria_label(label))
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.gap = gap_refinement(2.0, 0.0);
                if fill_width {
                    s.size.width = Some(gpui::relative(1.0).into());
                }
            })
            .font_family(family)
            .text_size(px(item_role.size()))
            .line_height(px(item_role.line_height()));

        let mut focus_targets: Vec<NavFocusTarget> = Vec::new();
        for (index, entry) in entries.into_iter().enumerate() {
            match entry {
                NavEntry::Item(item) => {
                    let value = item.value.clone();
                    let is_selected = selected.as_ref() == Some(&value);
                    let focus = focus_handle(&self.id, &item.value, window, cx).tab_stop(
                        !item.disabled
                            && (tabbable || tab_stop_value.as_ref() == Some(&item.value)),
                    );
                    if !item.disabled {
                        focus_targets.push(NavFocusTarget {
                            handle: focus.clone(),
                            value: value.clone(),
                            kind: NavFocusKind::Item,
                            parent: None,
                        });
                    }
                    let handler = {
                        let select = select.clone();
                        let value = item.value.clone();
                        move |window: &mut Window, cx: &mut App| {
                            select(&value, window, cx);
                        }
                    };
                    root = root.child(render_item(
                        &self.id,
                        index,
                        item,
                        is_selected,
                        0,
                        focus,
                        handler,
                        &theme,
                        item_role,
                        selected_color,
                        hover_color,
                        pressed_color,
                        fg,
                        muted,
                        disabled_fg,
                        indicator,
                        hover_fg,
                        focus_color,
                    ));
                }
                NavEntry::Category(category) => {
                    let is_expanded = state.borrow().expanded.contains(&category.value);
                    let focus = focus_handle(&self.id, &category.value, window, cx).tab_stop(
                        !category.disabled
                            && (tabbable || tab_stop_value.as_ref() == Some(&category.value)),
                    );
                    if !category.disabled {
                        focus_targets.push(NavFocusTarget {
                            handle: focus.clone(),
                            value: category.value.clone(),
                            kind: NavFocusKind::Category,
                            parent: None,
                        });
                    }
                    let toggle = {
                        let state = state.clone();
                        let value = category.value.clone();
                        move |window: &mut Window, _cx: &mut App| {
                            let mut state = state.borrow_mut();
                            state.tab_stop = Some(value.clone());
                            if let Some(position) =
                                state.expanded.iter().position(|item| item == &value)
                            {
                                state.expanded.remove(position);
                            } else {
                                state.expanded.push(value.clone());
                            }
                            drop(state);
                            window.refresh();
                        }
                    };
                    let header_value = category.value.clone();
                    let header_text = category.text.clone();
                    let header_icon = category.icon;
                    let header_badge = category.badge;
                    let header_disabled = category.disabled;
                    root = root.child(render_header(
                        &self.id,
                        index,
                        category.value.clone(),
                        header_text,
                        header_icon,
                        header_badge,
                        header_disabled,
                        is_expanded,
                        focus,
                        toggle,
                        &theme,
                        item_role,
                        selected_color,
                        hover_color,
                        pressed_color,
                        fg,
                        muted,
                        disabled_fg,
                        hover_fg,
                        focus_color,
                    ));
                    if is_expanded {
                        for (sub_index, item) in category.items.into_iter().enumerate() {
                            let value = item.value.clone();
                            let is_selected = selected.as_ref() == Some(&value);
                            let focus = focus_handle(&self.id, &item.value, window, cx).tab_stop(
                                !item.disabled
                                    && (tabbable
                                        || tab_stop_value.as_ref() == Some(&item.value)),
                            );
                            if !item.disabled {
                                focus_targets.push(NavFocusTarget {
                                    handle: focus.clone(),
                                    value: value.clone(),
                                    kind: NavFocusKind::Child,
                                    parent: Some(category.value.clone()),
                                });
                            }
                            // Category 的展开状态依赖 header_value,子项选择走同一 select。
                            let _ = &header_value;
                            let handler = {
                                let select = select.clone();
                                let value = item.value.clone();
                                move |window: &mut Window, cx: &mut App| {
                                    select(&value, window, cx);
                                }
                            };
                            root = root.child(render_item(
                                &self.id,
                                index * 1000 + sub_index,
                                item,
                                is_selected,
                                1,
                                focus,
                                handler,
                                &theme,
                                item_role,
                                selected_color,
                                hover_color,
                                pressed_color,
                                fg,
                                muted,
                                disabled_fg,
                                indicator,
                                hover_fg,
                                focus_color,
                            ));
                        }
                    }
                }
                NavEntry::Section(title) => {
                    root = root.child(
                        div()
                            .flex()
                            .items_center()
                            .style_with(move |s| {
                                s.size.height = Some(px(32.0).into());
                                s.padding = padding_refinement(0.0, 12.0);
                                s.margin.top = Some(px(8.0).into());
                                s.text.color = Some(muted.hsla());
                            })
                            .text_size(px(section_role.size()))
                            .line_height(px(section_role.line_height()))
                            .font_weight(gpui::FontWeight::from(
                                section_role.weight.value() as f32,
                            ))
                            .child(title),
                    );
                }
                NavEntry::Divider => {
                    root = root.child(div().style_with(move |s| {
                        s.size.height = Some(px(1.0).into());
                        s.margin.top = Some(px(4.0).into());
                        s.margin.bottom = Some(px(4.0).into());
                        s.margin.left = Some(px(8.0).into());
                        s.margin.right = Some(px(8.0).into());
                        s.background = Some(divider_color.hsla().into());
                    }));
                }
            }
        }

        if !hidden_entries.is_empty() {
            let mut menu = Menu::new(format!("{}-nav-overflow-menu", self.id));
            let overflow_open = window
                .use_keyed_state(
                    ElementId::Name(format!("{}-nav-overflow-open", self.id).into()),
                    cx,
                    |_, _| Rc::new(Cell::new(false)),
                )
                .read(cx)
                .clone();
            for entry in hidden_entries {
                match entry {
                    NavEntry::Item(item) => {
                        let select = select.clone();
                        let value = item.value.clone();
                        let open = overflow_open.clone();
                        let menu_item = MenuItem::new(item.text)
                            .disabled(item.disabled)
                            .on_click(move |_, window, cx| {
                                open.set(false);
                                window.refresh();
                                select(&value, window, cx);
                            });
                        let menu_item = if let Some(icon) = item.icon {
                            menu_item.icon(icon)
                        } else {
                            menu_item
                        };
                        menu = menu.push(menu_item);
                    }
                    NavEntry::Category(category) => {
                        menu = menu.group_header(category.text);
                        for item in category.items {
                            let select = select.clone();
                            let value = item.value.clone();
                            let open = overflow_open.clone();
                            let menu_item = MenuItem::new(item.text)
                                .disabled(category.disabled || item.disabled)
                                .on_click(move |_, window, cx| {
                                    open.set(false);
                                    window.refresh();
                                    select(&value, window, cx);
                                });
                            let menu_item = if let Some(icon) = item.icon {
                                menu_item.icon(icon)
                            } else {
                                menu_item
                            };
                            menu = menu.push(menu_item);
                        }
                    }
                    NavEntry::Section(title) => {
                        menu = menu.group_header(title);
                    }
                    NavEntry::Divider => {
                        menu = menu.separator();
                    }
                }
            }

            let more_value: SharedString = format!("{}-nav-overflow", self.id).into();
            let more_focus = window
                .use_keyed_state(
                    ElementId::Name(format!("{}-nav-overflow-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
                .tab_stop(tabbable || tab_stop_value.as_ref() == Some(&more_value));
            focus_targets.push(NavFocusTarget {
                handle: more_focus.clone(),
                value: more_value.clone(),
                kind: NavFocusKind::Overflow,
                parent: None,
            });
            let focus_for_press = more_focus.clone();
            let open = overflow_open.get();
            let open_for_change = overflow_open.clone();
            let open_for_keys = overflow_open.clone();
            let trigger = div()
                .id(ElementId::Name(
                    format!("{}-nav-overflow-trigger", self.id).into(),
                ))
                .debug_selector(|| "nav-overflow".into())
                .role(Role::Button)
                .aria_label("More navigation items")
                .track_focus(&more_focus)
                .tab_stop(tabbable || tab_stop_value.as_ref() == Some(&more_value))
                .flex()
                .items_center()
                .cursor_pointer()
                .style_with(move |s| {
                    s.size.height = Some(px(32.0).into());
                    s.padding = padding_refinement(0.0, 12.0);
                    s.corner_radii = corners_refinement(4.0);
                    s.gap = gap_refinement(8.0, 0.0);
                    s.text.color = Some(muted.hsla());
                })
                .hover(move |mut s| {
                    s.background = Some(hover_color.hsla().into());
                    s.text.color = Some(hover_fg.hsla());
                    s
                })
                .focus_visible(move |mut s| {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(1.5),
                        inset: true,
                    }]);
                    s
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    focus_for_press.focus(window, cx);
                })
                .on_key_down(move |event, window, _cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        open_for_keys.set(!open_for_keys.get());
                        window.prevent_default();
                        window.refresh();
                    }
                })
                .child(div().flex_1().child("More"))
                .child(
                    Icon::new(IconName::MoreHorizontal)
                        .size(16.0)
                        .color(muted),
                );
            root = root.child(
                Popover::new(ElementId::Name(
                    format!("{}-nav-overflow-popover", self.id).into(),
                ))
                .padding(4.0)
                .open(open)
                .on_open_change(move |is_open, window, _cx| {
                    open_for_change.set(*is_open);
                    window.refresh();
                })
                .trigger(move |_, _, _| trigger.into_any_element())
                .content(move |_, _| {
                    div()
                        .debug_selector(|| "nav-overflow-menu".into())
                        .child(menu)
                        .into_any_element()
                }),
            );
        }

        if !focus_targets.is_empty() {
            let targets = focus_targets;
            let state_for_keys = state.clone();
            root = root.on_key_down(move |event, window, cx| {
                if handle_nav_key(
                    &targets,
                    &state_for_keys,
                    event.keystroke.key.as_str(),
                    window,
                    cx,
                ) {
                    window.prevent_default();
                }
            });
        }

        if let Some(threshold) = collapse_width {
            let narrow_for_measure = narrow_state.clone();
            div()
                .on_children_prepainted(move |bounds, window, _| {
                    let Some(bounds) = bounds.first() else {
                        return;
                    };
                    let should_narrow = bounds.size.width.as_f32() < threshold;
                    if narrow_for_measure.get() != should_narrow {
                        narrow_for_measure.set(should_narrow);
                        window.request_animation_frame();
                        window.refresh();
                    }
                })
                .style_with(|s| s.size.width = Some(gpui::relative(1.0).into()))
                .child(root)
                .into_any_element()
        } else {
            root.into_any_element()
        }
    }
}

fn focus_nav_target(
    target: &NavFocusTarget,
    state: &Rc<RefCell<NavState>>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    state.borrow_mut().tab_stop = Some(target.value.clone());
    target.handle.focus(window, cx);
    window.refresh();
    true
}

fn handle_nav_key(
    targets: &[NavFocusTarget],
    state: &Rc<RefCell<NavState>>,
    key: &str,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let current = targets
        .iter()
        .position(|target| target.handle.is_focused(window));
    let expanded = |value: &SharedString| state.borrow().expanded.contains(value);
    match key {
        "down" => {
            let next = current.map_or(0, |index| index + 1);
            targets
                .get(next)
                .is_some_and(|target| focus_nav_target(target, state, window, cx))
        }
        "up" => current
            .filter(|index| *index > 0)
            .and_then(|index| targets.get(index - 1))
            .is_some_and(|target| focus_nav_target(target, state, window, cx)),
        "home" => targets
            .first()
            .is_some_and(|target| focus_nav_target(target, state, window, cx)),
        "end" => targets
            .last()
            .is_some_and(|target| focus_nav_target(target, state, window, cx)),
        "right" => {
            let Some(target) = current.and_then(|index| targets.get(index)) else {
                return false;
            };
            if target.kind != NavFocusKind::Category {
                return false;
            }
            if expanded(&target.value) {
                let child = targets
                    .iter()
                    .find(|candidate| {
                        candidate.kind == NavFocusKind::Child
                            && candidate.parent.as_ref() == Some(&target.value)
                    })
                    .cloned();
                child.is_some_and(|child| focus_nav_target(&child, state, window, cx))
            } else {
                state
                    .borrow_mut()
                    .expanded
                    .push(target.value.clone());
                focus_nav_target(target, state, window, cx)
            }
        }
        "left" => {
            let Some(target) = current.and_then(|index| targets.get(index)) else {
                return false;
            };
            match target.kind {
                NavFocusKind::Category => {
                    let position = state
                        .borrow()
                        .expanded
                        .iter()
                        .position(|value| value == &target.value);
                    if let Some(position) = position {
                        state.borrow_mut().expanded.remove(position);
                        window.refresh();
                        true
                    } else {
                        false
                    }
                }
                NavFocusKind::Child => {
                    let Some(parent) = target.parent.as_ref() else {
                        return false;
                    };
                    let position = state
                        .borrow()
                        .expanded
                        .iter()
                        .position(|value| value == parent);
                    if let Some(position) = position {
                        state.borrow_mut().expanded.remove(position);
                    }
                    let header = targets
                        .iter()
                        .find(|candidate| {
                            candidate.kind == NavFocusKind::Category
                                && &candidate.value == parent
                        })
                        .cloned();
                    header
                        .is_some_and(|header| focus_nav_target(&header, state, window, cx))
                }
                _ => false,
            }
        }
        _ => false,
    }
}

fn nav_value_is_visible(
    entries: &[NavEntry],
    expanded: &[SharedString],
    value: &SharedString,
) -> bool {
    entries.iter().any(|entry| match entry {
        NavEntry::Item(item) => !item.disabled && &item.value == value,
        NavEntry::Category(category) => {
            (!category.disabled && &category.value == value)
                || (expanded.contains(&category.value)
                    && category
                        .items
                        .iter()
                        .any(|item| !item.disabled && &item.value == value))
        }
        NavEntry::Section(_) | NavEntry::Divider => false,
    })
}

fn first_focusable_value(
    entries: &[NavEntry],
    _expanded: &[SharedString],
) -> Option<SharedString> {
    entries.iter().find_map(|entry| match entry {
        NavEntry::Item(item) if !item.disabled => Some(item.value.clone()),
        NavEntry::Category(category) if !category.disabled => {
            Some(category.value.clone())
        }
        _ => None,
    })
}

fn focus_handle(
    nav_id: &SharedString,
    value: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    window
        .use_keyed_state(
            ElementId::NamedChild(
                Arc::new(ElementId::Name(format!("{nav_id}-nav").into())),
                format!("focus-{value}").into(),
            ),
            cx,
            |_, cx| cx.focus_handle(),
        )
        .read(cx)
        .clone()
}

#[allow(clippy::too_many_arguments)]
fn render_item(
    nav_id: &SharedString,
    index: usize,
    item: NavItem,
    selected: bool,
    depth: usize,
    focus: FocusHandle,
    activate: impl Fn(&mut Window, &mut App) + 'static,
    _theme: &fluent_tokens::Theme,
    role: fluent_tokens::TextStyle,
    selected_color: fluent_tokens::Color,
    hover_color: fluent_tokens::Color,
    pressed_color: fluent_tokens::Color,
    fg: fluent_tokens::Color,
    muted: fluent_tokens::Color,
    disabled_fg: fluent_tokens::Color,
    indicator: fluent_tokens::Color,
    hover_fg: fluent_tokens::Color,
    focus_color: fluent_tokens::Color,
) -> AnyElement {
    let disabled = item.disabled;
    let href = item.href.clone();
    let color = if disabled {
        disabled_fg
    } else if selected {
        fg
    } else {
        muted
    };
    let focus_for_press = focus.clone();
    let activate = Rc::new(activate);
    let activate_for_click = activate.clone();
    let mut row = div()
        .id(ElementId::NamedChild(
            Arc::new(ElementId::Name(format!("{nav_id}-nav").into())),
            format!("item-{index}").into(),
        ))
        .debug_selector(move || if depth > 0 { "nav-sub-item".into() } else { "nav-item".into() })
        .role(if href.is_some() {
            Role::Link
        } else {
            Role::Button
        })
        .aria_label(item.text.clone())
        .relative()
        .flex()
        .items_center()
        .style_with(move |s| {
            s.size.height = Some(px(if depth == 0 { 32.0 } else { 30.0 }).into());
            s.padding = padding_refinement(0.0, 12.0);
            s.corner_radii = corners_refinement(4.0);
            s.gap = gap_refinement(8.0, 0.0);
            s.background = Some(if selected {
                selected_color.hsla().into()
            } else {
                gpui::transparent_black().into()
            });
            s.text.color = Some(color.hsla());
            if depth > 0 {
                s.padding.left = Some(px(44.0).into());
            }
        })
        .when(!disabled, |this| {
            this.track_focus(&focus)
                .cursor_pointer()
                .hover(move |mut s| {
                    if !selected {
                        s.background = Some(hover_color.hsla().into());
                    }
                    s.text.color = Some(hover_fg.hsla());
                    s
                })
                .active(move |mut s| {
                    s.background = Some(pressed_color.hsla().into());
                    s
                })
                .focus_visible(move |mut s| {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(1.5),
                        inset: true,
                    }]);
                    s
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    focus_for_press.focus(window, cx);
                })
                .on_click(move |_, window, cx| {
                    activate_for_click(window, cx);
                    if let Some(href) = href.as_ref() {
                        cx.open_url(href);
                    }
                })
        });

    if depth == 0 {
        row = row.child(
            div()
                .absolute()
                .debug_selector(move || format!("nav-entry-{index}")),
        );
    }
    if let Some(icon) = item.icon {
        row = row.child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .line_height(gpui::relative(1.0))
                .text_size(px(20.0))
                .child(icon),
        );
    }
    row = row.child(
        div()
            .flex_1()
            .truncate()
            .text_size(px(if depth == 0 { role.size() } else { 14.0 }))
            .line_height(px(role.line_height()))
            .font_weight(gpui::FontWeight::from(if selected { 600.0 } else { 400.0 }))
            .child(item.text),
    );
    if let Some(badge) = item.badge {
        row = row.child(div().flex_none().child(badge));
    }
    if selected {
        row = row.child(div().absolute().style_with(move |s| {
            s.inset.left = Some(px(0.0).into());
            s.inset.top = Some(px(6.0).into());
            s.inset.bottom = Some(px(6.0).into());
            s.size.width = Some(px(3.0).into());
            s.corner_radii = corners_refinement(2.0);
            s.background = Some(indicator.hsla().into());
        }));
    }

    row.into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_header(
    nav_id: &SharedString,
    index: usize,
    value: SharedString,
    text: SharedString,
    icon: Option<AnyElement>,
    badge: Option<AnyElement>,
    disabled: bool,
    expanded: bool,
    focus: FocusHandle,
    toggle: impl Fn(&mut Window, &mut App) + 'static,
    theme: &fluent_tokens::Theme,
    role: fluent_tokens::TextStyle,
    _selected_color: fluent_tokens::Color,
    hover_color: fluent_tokens::Color,
    pressed_color: fluent_tokens::Color,
    fg: fluent_tokens::Color,
    muted: fluent_tokens::Color,
    disabled_fg: fluent_tokens::Color,
    hover_fg: fluent_tokens::Color,
    focus_color: fluent_tokens::Color,
) -> AnyElement {
    let color = if disabled { disabled_fg } else { muted };
    let focus_for_press = focus.clone();
    let toggle = Rc::new(toggle);
    let mut row = div()
        .id(ElementId::NamedChild(
            Arc::new(ElementId::Name(format!("{nav_id}-nav").into())),
            format!("category-{index}-{value}").into(),
        ))
        .debug_selector(|| "nav-category".into())
        .role(Role::Button)
        .aria_label(text.clone())
        .aria_expanded(expanded)
        .flex()
        .items_center()
        .style_with(move |s| {
            s.size.height = Some(px(32.0).into());
            s.padding = padding_refinement(0.0, 12.0);
            s.corner_radii = corners_refinement(4.0);
            s.gap = gap_refinement(8.0, 0.0);
            s.text.color = Some(color.hsla());
        })
        .when(!disabled, |this| {
            this.track_focus(&focus)
                .cursor_pointer()
                .hover(move |mut s| {
                    s.background = Some(hover_color.hsla().into());
                    s.text.color = Some(hover_fg.hsla());
                    s
                })
                .active(move |mut s| {
                    s.background = Some(pressed_color.hsla().into());
                    s
                })
                .focus_visible(move |mut s| {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(1.5),
                        inset: true,
                    }]);
                    s
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    focus_for_press.focus(window, cx);
                })
                .on_click(move |_, window, cx| toggle(window, cx))
        });

    if let Some(icon) = icon {
        row = row.child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .line_height(gpui::relative(1.0))
                .text_size(px(20.0))
                .child(icon),
        );
    }
    row = row.child(
        div()
            .flex_1()
            .truncate()
            .font_family(theme.font_family)
            .text_size(px(role.size()))
            .line_height(px(role.line_height()))
            .child(text),
    );
    if let Some(badge) = badge {
        row = row.child(div().flex_none().child(badge));
    }
    row = row.child(
        div()
            .flex_none()
            .text_size(px(12.0))
            .text_color(fg.hsla())
            .child(
                Icon::new(if expanded {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .size(12.0)
                .color(fg),
            ),
    );
    row.into_any_element()
}
