//! Fluent 2 溢出容器。
//!
//! 对应 React v9 `Overflow` / `OverflowItem` / `OverflowDivider` 的核心行为:
//! 横向或纵向空间不足时,放不下的项收进尾部的「⋯」菜单,菜单用本库
//! `Popover` 承载;`minimum_visible` 保证至少显示几项,`padding` 在测量时
//! 预留外部控件空间,`on_overflow_change` 上报 `hasOverflow` 与逐项可见性。
//!
//! 测量方式:
//! - 行容器 `on_children_prepainted` 取可用宽度/高度;
//! - 行本身 `on_children_prepainted` 取当前已渲染项的宽度并缓存;
//! - 首页先渲染全部项测量宽度,再按可用宽度裁到能放下的数量,多出的项
//!   在下一帧移除并显示「⋯」;尺寸变化时用缓存的宽度重新计算。
//!
//! 每项是紧凑的 Fluent 工具条按钮(Tab 可达、Enter/Space 激活);
//! 「⋯」菜单项同样可聚焦,选择后关闭菜单。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement, padding_refinement,
};
use fluent_tokens::TextRole;
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use crate::icon::{Icon, IconName};
use crate::popover::Popover;

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type OverflowChangeHandler = Rc<dyn Fn(OverflowChange, &mut Window, &mut App)>;
type CustomMenuHandler =
    Rc<dyn Fn(Vec<OverflowItem>, &mut Window, &mut App) -> AnyElement>;
type GroupedMenuHandler =
    Rc<dyn Fn(Vec<OverflowGroup>, &mut Window, &mut App) -> AnyElement>;
type Recompute = Rc<dyn Fn(&mut Window, &mut App)>;

/// 溢出方向。对应 `overflowAxis`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OverflowAxis {
    #[default]
    Horizontal,
    Vertical,
}

/// 命令式重算句柄。对应 Fluent 的 `imperativeRef.updateOverflow()`。
///
/// 布局在提交后发生变化、但外层没有重新 prepaint 时,调用
/// [`OverflowHandle::update_overflow`] 强制按当前缓存尺寸重新计算可见项。
#[derive(Clone, Default)]
pub struct OverflowHandle {
    request: Rc<RefCell<Option<Recompute>>>,
}

impl OverflowHandle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_overflow(&self, window: &mut Window, cx: &mut App) {
        let request = self.request.borrow().clone();
        if let Some(recompute) = request {
            recompute(window, cx);
            window.refresh();
        }
    }
}

/// 溢出方向:从尾部还是头部移除。对应 `overflowDirection`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OverflowDirection {
    /// 默认:保留前 N 项,溢出项在尾部。
    #[default]
    End,
    /// 保留后 N 项,溢出项在头部,「⋯」在行首。
    Start,
}

/// `onOverflowChange` 的状态。`item_visibility` 按 item 顺序给出是否可见。
#[derive(Clone, Debug, PartialEq)]
pub struct OverflowChange {
    pub has_overflow: bool,
    pub item_visibility: Vec<(SharedString, bool)>,
    pub group_visibility: Vec<(SharedString, bool)>,
}

impl OverflowChange {
    pub fn is_visible(&self, id: &str) -> bool {
        self.item_visibility
            .iter()
            .find(|(item, _)| item.as_ref() == id)
            .is_some_and(|(_, visible)| *visible)
    }

    pub fn is_group_visible(&self, id: &str) -> bool {
        self.group_visibility
            .iter()
            .find(|(group, _)| group.as_ref() == id)
            .is_some_and(|(_, visible)| *visible)
    }
}

/// 一个溢出项。
#[derive(Clone)]
pub struct OverflowItem {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    group_id: Option<SharedString>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl OverflowItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            group_id: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 所属分组;`onOverflowChange.group_visibility` 按组汇总可见性。
    pub fn group_id(mut self, group: impl Into<SharedString>) -> Self {
        self.group_id = Some(group.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// 溢出菜单中的一个分组。`id`/`label` 来自 `OverflowItem::group_id` 与
/// `Overflow::group_label`;没有 group_id 的项归入 `id == None` 的无标题组。
#[derive(Clone)]
pub struct OverflowGroup {
    pub id: Option<SharedString>,
    pub label: Option<SharedString>,
    pub items: Vec<OverflowItem>,
}

fn build_groups(
    hidden: &[(usize, OverflowItem)],
    labels: &[(SharedString, SharedString)],
) -> Vec<OverflowGroup> {
    let mut groups: Vec<OverflowGroup> = Vec::new();
    for (_, item) in hidden {
        let id = item.group_id.clone();
        let position = groups
            .iter()
            .position(|group| group.id == id);
        let group = if let Some(position) = position {
            position
        } else {
            let label = id.as_ref().and_then(|id| {
                labels
                    .iter()
                    .find(|(group, _)| group == id)
                    .map(|(_, label)| label.clone())
            });
            groups.push(OverflowGroup {
                id: id.clone(),
                label,
                items: Vec::new(),
            });
            groups.len() - 1
        };
        groups[group].items.push(item.clone());
    }
    groups
}

struct OverflowState {
    visible: usize,
    open: bool,
}

#[allow(clippy::too_many_arguments)]
fn measure_visible(
    items: usize,
    sizes: &RefCell<Vec<Option<f32>>>,
    available: f32,
    more_size: f32,
    minimum_visible: usize,
    current: usize,
    gap: f32,
    direction: OverflowDirection,
    has_hidden_items: bool,
) -> usize {
    if available <= 0.0 {
        return current;
    }
    let sizes = sizes.borrow();
    let more = more_size.max(1.0);
    let mut used = 0.0;
    let mut visible = 0;
    match direction {
        OverflowDirection::End => {
            for index in 0..items {
                let Some(size) = sizes.get(index).copied().flatten() else {
                    return current;
                };
                let advance = size + if visible > 0 { gap } else { 0.0 };
                let reserve = if has_hidden_items || visible + 1 < items {
                    gap + more
                } else {
                    0.0
                };
                if used + advance + reserve <= available || visible < minimum_visible {
                    used += advance;
                    visible += 1;
                } else {
                    break;
                }
            }
        }
        OverflowDirection::Start => {
            for index in (0..items).rev() {
                let Some(size) = sizes.get(index).copied().flatten() else {
                    return current;
                };
                let advance = size + if visible > 0 { gap } else { 0.0 };
                let hidden_prefix = items - visible - 1;
                let reserve = if has_hidden_items || hidden_prefix > 0 {
                    gap + more
                } else {
                    0.0
                };
                if used + advance + reserve <= available || visible < minimum_visible {
                    used += advance;
                    visible += 1;
                } else {
                    break;
                }
            }
        }
    }
    visible
}

/// Fluent 溢出容器。
#[derive(IntoElement)]
pub struct Overflow {
    id: SharedString,
    items: Vec<OverflowItem>,
    minimum_visible: usize,
    overflow_axis: OverflowAxis,
    overflow_direction: OverflowDirection,
    padding: f32,
    measure_gap: bool,
    has_hidden_items: bool,
    aria_label: Option<SharedString>,
    on_overflow_change: Option<OverflowChangeHandler>,
    custom_menu: Option<CustomMenuHandler>,
    grouped_menu: Option<GroupedMenuHandler>,
    group_labels: Vec<(SharedString, SharedString)>,
    handle: Option<OverflowHandle>,
}

impl Overflow {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            minimum_visible: 1,
            overflow_axis: OverflowAxis::Horizontal,
            overflow_direction: OverflowDirection::End,
            padding: 10.0,
            measure_gap: true,
            has_hidden_items: false,
            aria_label: None,
            on_overflow_change: None,
            custom_menu: None,
            grouped_menu: None,
            group_labels: Vec::new(),
            handle: None,
        }
    }

    pub fn item(mut self, item: OverflowItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = OverflowItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 至少显示几项(默认 1)。
    pub fn minimum_visible(mut self, minimum: usize) -> Self {
        self.minimum_visible = minimum.max(1);
        self
    }

    /// 溢出方向,默认水平。
    pub fn overflow_axis(mut self, axis: OverflowAxis) -> Self {
        self.overflow_axis = axis;
        self
    }

    /// 从尾部还是头部开始溢出,默认 `End`。
    pub fn overflow_direction(mut self, direction: OverflowDirection) -> Self {
        self.overflow_direction = direction;
        self
    }

    /// 测量时预留的空间(如旁边放固定按钮),默认 10。
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    /// 是否把行内固定 gap 计入测量。本组件自带 4px gap,故默认 true。
    pub fn measure_gap(mut self, measure_gap: bool) -> Self {
        self.measure_gap = measure_gap;
        self
    }

    /// 即使没有溢出也预留「⋯」的空间(对应 `hasHiddenItems`)。
    pub fn has_hidden_items(mut self, has_hidden_items: bool) -> Self {
        self.has_hidden_items = has_hidden_items;
        self
    }

    /// 绑定命令式重算句柄,调用方保存 `OverflowHandle` 即可在布局提交后
    /// 主动触发 `update_overflow()`。
    pub fn handle(mut self, handle: OverflowHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    /// 自定义「⋯」菜单内容,收到隐藏项列表。对应自定义 overflow 菜单。
    pub fn menu_content(
        mut self,
        builder: impl Fn(Vec<OverflowItem>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.custom_menu = Some(Rc::new(builder));
        self
    }

    /// 为 group id 提供菜单分区标题;默认菜单会把隐藏项按 group id 分区。
    pub fn group_label(
        mut self,
        group: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.group_labels.push((group.into(), label.into()));
        self
    }

    /// 自定义「⋯」菜单,收到按 `group_id` 聚合后的分组列表。
    pub fn grouped_menu_content(
        mut self,
        builder: impl Fn(Vec<OverflowGroup>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.grouped_menu = Some(Rc::new(builder));
        self
    }

    /// 可见项变化时回调;`OverflowChange` 含 hasOverflow、每项与每组可见性。
    pub fn on_overflow_change(
        mut self,
        handler: impl Fn(OverflowChange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_overflow_change = Some(Rc::new(handler));
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl RenderOnce for Overflow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let fg = c.neutral_foreground_1;
        let muted = c.neutral_foreground_2;
        let group_color = c.neutral_foreground_3;
        let disabled_fg = c.neutral_foreground_disabled;
        let hover_bg = c.neutral_background_1_hover;
        let pressed_bg = c.neutral_background_1_pressed;
        let focus_color = c.stroke_focus_2;
        let family = theme.font_family;
        let role = TextRole::Body1.style();
        let group_role = TextRole::Caption1Strong.style();
        let axis = self.overflow_axis;
        let vertical = axis == OverflowAxis::Vertical;
        let direction = self.overflow_direction;
        let start_direction = direction == OverflowDirection::Start;
        let padding = self.padding;
        let measure_gap = self.measure_gap;
        let has_hidden_items = self.has_hidden_items;
        let on_overflow_change = self.on_overflow_change.clone();
        let handle = self.handle.clone();
        let items = Rc::new(self.items);
        let len = items.len();
        let minimum_visible = self.minimum_visible.min(len.max(1));

        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-overflow-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(OverflowState {
                        visible: len,
                        open: false,
                    }))
                },
            )
            .read(cx)
            .clone();
        let widths = window
            .use_keyed_state(
                ElementId::Name(format!("{}-overflow-widths", self.id).into()),
                cx,
                move |_, _| Rc::new(RefCell::new(vec![None::<f32>; len])),
            )
            .read(cx)
            .clone();
        let available = window
            .use_keyed_state(
                ElementId::Name(format!("{}-overflow-available", self.id).into()),
                cx,
                |_, _| Rc::new(Cell::new(0.0f32)),
            )
            .read(cx)
            .clone();
        let more_width = window
            .use_keyed_state(
                ElementId::Name(format!("{}-overflow-more-width", self.id).into()),
                cx,
                move |_, _| Rc::new(Cell::new(if vertical { 32.0f32 } else { 36.0f32 })),
            )
            .read(cx)
            .clone();
        let last_report = window
            .use_keyed_state(
                ElementId::Name(format!("{}-overflow-report", self.id).into()),
                cx,
                |_, _| {
                    Rc::new(RefCell::new(None::<Vec<(SharedString, bool)>>))
                },
            )
            .read(cx)
            .clone();
        let overflow_id = self.id.clone();
        let visible = state.borrow().visible.min(len);
        let open = state.borrow().open;
        let more_shown = visible < len;

        let recompute: Recompute = {
            let state = state.clone();
            let widths = widths.clone();
            let available = available.clone();
            let more_width = more_width.clone();
            let items_for_report = items.clone();
            let last_report = last_report.clone();
            let on_overflow_change = on_overflow_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let current = state.borrow().visible.min(len);
                let measured = available.get();
                if measured <= 0.0 {
                    return;
                }
                let available_size = (measured - padding).max(0.0);
                let next = if available_size <= 0.0 {
                    minimum_visible.min(len)
                } else {
                    measure_visible(
                        len,
                        &widths,
                        available_size,
                        more_width.get(),
                        minimum_visible,
                        current,
                        if measure_gap { 4.0 } else { 0.0 },
                        direction,
                        has_hidden_items,
                    )
                };
                let first_visible = if start_direction {
                    len.saturating_sub(next)
                } else {
                    0
                };
                let visibility: Vec<(SharedString, bool)> = items_for_report
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        (
                            item.id.clone(),
                            if start_direction {
                                index >= first_visible
                            } else {
                                index < next
                            },
                        )
                    })
                    .collect();
                let mut group_visibility: Vec<(SharedString, bool)> = Vec::new();
                for (index, item) in items_for_report.iter().enumerate() {
                    let Some(group) = item.group_id.as_ref() else {
                        continue;
                    };
                    let visible = if start_direction {
                        index >= first_visible
                    } else {
                        index < next
                    };
                    if let Some(entry) = group_visibility
                        .iter_mut()
                        .find(|(existing, _)| existing == group)
                    {
                        entry.1 |= visible;
                    } else {
                        group_visibility.push((group.clone(), visible));
                    }
                }
                if last_report.borrow().as_ref() != Some(&visibility) {
                    *last_report.borrow_mut() = Some(visibility.clone());
                    if let Some(handler) = on_overflow_change.as_ref() {
                        let change = OverflowChange {
                            has_overflow: next < len,
                            item_visibility: visibility,
                            group_visibility,
                        };
                        let handler = handler.clone();
                        window.defer(cx, move |window, cx| handler(change, window, cx));
                    }
                }
                if next != current {
                    state.borrow_mut().visible = next;
                    window.refresh();
                    window.request_animation_frame();
                }
            })
        };
        if let Some(handle) = handle {
            *handle.request.borrow_mut() = Some(recompute.clone());
        }

        let outer_recompute = recompute.clone();
        let row_recompute = recompute.clone();
        let widths_for_row = widths.clone();
        let available_for_outer = available.clone();
        let more_width_for_row = more_width.clone();
        let vertical_for_row = vertical;
        let start_for_row = start_direction;
        let visible_for_row = visible;
        let more_shown_for_row = more_shown;
        let state_for_more = state.clone();

        let mut item_element = |index: usize, item: &OverflowItem| -> AnyElement {
            let focus = window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{overflow_id}-overflow").into())),
                        format!("focus-{index}-{}", item.id).into(),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
                .tab_stop(!item.disabled);
            let disabled = item.disabled;
            let on_click = item.on_click.clone();
            let label = item.label.clone();
            let icon = item.icon.clone();
            let mut row = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{overflow_id}-overflow").into())),
                    format!("item-{index}-{}", item.id).into(),
                ))
                .debug_selector(|| "overflow-item".into())
                .role(Role::Button)
                .aria_label(label.clone())
                .flex_none()
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.height = Some(px(32.0).into());
                    s.padding = padding_refinement(0.0, 12.0);
                    s.corner_radii = corners_refinement(4.0);
                    s.gap = gap_refinement(6.0, 0.0);
                    s.text.color = Some(if disabled { disabled_fg } else { fg }.hsla());
                })
                .font_family(family)
                .text_size(px(role.size()))
                .line_height(px(role.line_height()))
                .when(!disabled, |this| {
                    let focus_for_press = focus.clone();
                    this.track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |mut s| {
                            s.background = Some(hover_bg.hsla().into());
                            s
                        })
                        .active(move |mut s| {
                            s.background = Some(pressed_bg.hsla().into());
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
                            if let Some(handler) = on_click.as_ref() {
                                handler(window, cx);
                            }
                        })
                });
            if let Some(icon) = icon {
                row = row.child(
                    div()
                        .flex_none()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(16.0))
                        .child(icon),
                );
            }
            row.child(div().truncate().child(label)).into_any_element()
        };

        let mut row = div()
            .on_children_prepainted(move |bounds, window, cx| {
                let mut widths = widths_for_row.borrow_mut();
                let item_offset = if start_for_row && more_shown_for_row { 1 } else { 0 };
                let first_visible = if start_for_row {
                    len.saturating_sub(visible_for_row)
                } else {
                    0
                };
                for (offset, bounds) in bounds
                    .iter()
                    .skip(item_offset)
                    .take(visible_for_row)
                    .enumerate()
                {
                    let index = first_visible + offset;
                    if index < widths.len() {
                        widths[index] = Some(if vertical_for_row {
                            bounds.size.height.as_f32()
                        } else {
                            bounds.size.width.as_f32()
                        });
                    }
                }
                if more_shown_for_row {
                    let more_bounds = if start_for_row {
                        bounds.first()
                    } else {
                        bounds.get(visible_for_row)
                    };
                    if let Some(bounds) = more_bounds {
                        let size = if vertical_for_row {
                            bounds.size.height.as_f32().max(32.0)
                        } else {
                            bounds.size.width.as_f32().max(36.0)
                        };
                        more_width_for_row.set(size);
                    }
                }
                drop(widths);
                row_recompute(window, cx);
            })
            .id(ElementId::Name(format!("{overflow_id}-overflow-row").into()))
            .flex();
        if vertical {
            row = row.flex_col().items_start().style_with(move |s| {
                s.gap = gap_refinement(0.0, 4.0);
                s.overflow.x = Some(gpui::Overflow::Hidden);
                s.overflow.y = Some(gpui::Overflow::Hidden);
                s.size.height = Some(gpui::relative(1.0).into());
            });
        } else {
            row = row.items_center().style_with(move |s| {
                s.gap = gap_refinement(4.0, 0.0);
                s.overflow.x = Some(gpui::Overflow::Hidden);
                s.overflow.y = Some(gpui::Overflow::Hidden);
            });
            row = row.w_full();
        }

        let hidden_count = len.saturating_sub(visible);
        let visible_items: Vec<AnyElement> = if start_direction {
            items
                .iter()
                .enumerate()
                .skip(hidden_count)
                .map(|(index, item)| item_element(index, item))
                .collect()
        } else {
            items
                .iter()
                .take(visible)
                .enumerate()
                .map(|(index, item)| item_element(index, item))
                .collect()
        };
        let mut more_element: Option<AnyElement> = None;

        if more_shown {
            let focus = window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{overflow_id}-overflow").into())),
                        "more-focus".into(),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
                .tab_stop(true);
            let focus_for_press = focus.clone();
            let more = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{overflow_id}-overflow").into())),
                    "more".into(),
                ))
                .debug_selector(|| "overflow-more".into())
                .role(Role::Button)
                .aria_label("More items")
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.size.width = Some(px(36.0).into());
                    s.size.height = Some(px(32.0).into());
                    s.corner_radii = corners_refinement(4.0);
                    s.text.color = Some(muted.hsla());
                })
                .text_size(px(14.0))
                .line_height(gpui::relative(1.0))
                .track_focus(&focus)
                .cursor_pointer()
                .hover(move |mut s| {
                    s.background = Some(hover_bg.hsla().into());
                    s.text.color = Some(fg.hsla());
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
                .child(
                    Icon::new(IconName::MoreHorizontal)
                        .size(20.0)
                        .color(fg),
                );

            let hidden: Vec<(usize, OverflowItem)> = if start_direction {
                items
                    .iter()
                    .enumerate()
                    .take(hidden_count)
                    .map(|(index, item)| (index, item.clone()))
                    .collect()
            } else {
                items
                    .iter()
                    .enumerate()
                    .skip(visible)
                    .map(|(index, item)| (index, item.clone()))
                    .collect()
            };
            let state_for_open = state_for_more.clone();
            let custom_menu = self.custom_menu.clone();
            let grouped_menu = self.grouped_menu.clone();
            let menu_labels = self.group_labels.clone();
            let menu = {
                let overflow_id = overflow_id.clone();
                let hidden = hidden;
                move |window: &mut Window, cx: &mut App| {
                    if let Some(builder) = grouped_menu.as_ref() {
                        let groups = build_groups(&hidden, &menu_labels);
                        return div()
                            .debug_selector(|| "overflow-menu".into())
                            .child(builder(groups, window, cx))
                            .into_any_element();
                    }
                    if let Some(builder) = custom_menu.as_ref() {
                        let items: Vec<OverflowItem> = hidden
                            .iter()
                            .map(|(_, item)| item.clone())
                            .collect();
                        return div()
                            .debug_selector(|| "overflow-menu".into())
                            .child(builder(items, window, cx))
                            .into_any_element();
                    }
                    let mut menu = div()
                        .id(ElementId::Name(format!("{overflow_id}-overflow-menu").into()))
                        .debug_selector(|| "overflow-menu".into())
                        .role(Role::Menu)
                        .flex()
                        .flex_col()
                        .style_with(|s| {
                            s.gap = gap_refinement(2.0, 0.0);
                            s.min_size.width = Some(px(168.0).into());
                        })
                        .font_family(family)
                        .text_size(px(role.size()))
                        .line_height(px(role.line_height()));
                    let groups = build_groups(&hidden, &menu_labels);
                    enum MenuNode {
                        Group(Option<SharedString>, SharedString),
                        Item(OverflowItem),
                    }
                    let mut nodes = Vec::new();
                    for group in groups {
                        if let Some(label) = group.label.clone() {
                            nodes.push(MenuNode::Group(group.id.clone(), label));
                        }
                        nodes.extend(group.items.into_iter().map(MenuNode::Item));
                    }
                    let mut item_counter = 0usize;
                    for node in nodes {
                        let item = match node {
                            MenuNode::Group(id, label) => {
                                let debug_id = id.clone();
                                let group_key = id.as_deref().unwrap_or("ungrouped");
                                menu = menu.child(
                                    div()
                                        .id(ElementId::Name(
                                            format!(
                                                "{overflow_id}-overflow-group-{group_key}"
                                            )
                                            .into(),
                                        ))
                                        .debug_selector(move || match &debug_id {
                                            Some(id) => format!("overflow-menu-group-{id}"),
                                            None => "overflow-menu-group".to_string(),
                                        })
                                        .role(Role::Group)
                                        .aria_label(label.clone())
                                        .flex()
                                        .items_center()
                                        .style_with(move |s| {
                                            s.size.height = Some(px(32.0).into());
                                            s.padding = padding_refinement(0.0, 8.0);
                                            s.text.color = Some(group_color.hsla());
                                        })
                                        .font_family(family)
                                        .text_size(px(group_role.size()))
                                        .line_height(px(group_role.line_height()))
                                        .font_weight(gpui::FontWeight::from(
                                            group_role.weight.value() as f32,
                                        ))
                                        .child(label),
                                );
                                continue;
                            }
                            MenuNode::Item(item) => item,
                        };
                        let index = item_counter;
                        item_counter += 1;
                        let focus = window
                            .use_keyed_state(
                                ElementId::NamedChild(
                                    Arc::new(ElementId::Name(
                                        format!("{overflow_id}-overflow-menu").into(),
                                    )),
                                    format!("focus-{index}-{}", item.id).into(),
                                ),
                                cx,
                                |_, cx| cx.focus_handle(),
                            )
                            .read(cx)
                            .clone()
                            .tab_stop(!item.disabled);
                        let disabled = item.disabled;
                        let on_click = item.on_click.clone();
                        let state = state_for_open.clone();
                        let focus_for_press = focus.clone();
                        let label = item.label.clone();
                        let icon = item.icon.clone();
                        menu = menu.child(
                            div()
                                .id(ElementId::NamedChild(
                                    Arc::new(ElementId::Name(
                                        format!("{overflow_id}-overflow-menu").into(),
                                    )),
                                    format!("item-{index}-{}", item.id).into(),
                                ))
                                .debug_selector(|| "overflow-menu-item".into())
                                .role(Role::MenuItem)
                                .aria_label(label.clone())
                                .flex()
                                .items_center()
                                .style_with(move |s| {
                                    s.size.height = Some(px(32.0).into());
                                    s.padding = padding_refinement(0.0, 8.0);
                                    s.corner_radii = corners_refinement(4.0);
                                    s.gap = gap_refinement(6.0, 0.0);
                                    s.text.color =
                                        Some(if disabled { disabled_fg } else { fg }.hsla());
                                })
                                .when(!disabled, |this| {
                                    this.track_focus(&focus)
                                        .cursor_pointer()
                                        .hover(move |mut s| {
                                            s.background = Some(hover_bg.hsla().into());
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
                                        .on_mouse_down(
                                            gpui::MouseButton::Left,
                                            move |_, window, cx| {
                                                focus_for_press.focus(window, cx);
                                            },
                                        )
                                        .on_click(move |_, window, cx| {
                                            if let Some(handler) = on_click.as_ref() {
                                                handler(window, cx);
                                            }
                                            state.borrow_mut().open = false;
                                            window.refresh();
                                        })
                                })
                                .when_some(icon, |this, icon| {
                                    this.child(
                                        div()
                                            .flex_none()
                                            .line_height(gpui::relative(1.0))
                                            .child(icon),
                                    )
                                })
                                .child(div().truncate().child(label)),
                        );
                    }
                    menu.into_any_element()
                }
            };
            let state_for_open_change = state_for_more.clone();
            let mut more_popover = Popover::new(ElementId::NamedChild(
                Arc::new(ElementId::Name(format!("{overflow_id}-overflow").into())),
                "more-popover".into(),
            ))
            .padding(4.0)
            .offset(4.0)
            .open(open);
            if vertical {
                more_popover = more_popover.anchor(gpui::Anchor::RightCenter);
            }
            let more = more_popover
            .on_open_change(move |is_open, window, _cx| {
                state_for_open_change.borrow_mut().open = *is_open;
                window.refresh();
            })
            .trigger(move |_, _, _| more.into_any_element())
            .content(menu)
            .into_any_element();
            more_element = Some(more);
        }

        if start_direction
            && let Some(more) = more_element.take()
        {
            row = row.child(more);
        }
        row = row.children(visible_items);
        if !start_direction
            && let Some(more) = more_element.take()
        {
            row = row.child(more);
        }

        let outer_id = self.id.clone();
        let aria_label = self.aria_label.clone();
        div()
            .on_children_prepainted(move |bounds, window, cx| {
                if let Some(bounds) = bounds.first() {
                    available_for_outer.set(if vertical {
                        bounds.size.height.as_f32()
                    } else {
                        bounds.size.width.as_f32()
                    });
                }
                outer_recompute(window, cx);
            })
            .id(ElementId::Name(format!("{outer_id}-overflow").into()))
            .role(Role::Group)
            .when_some(aria_label, |this, label| this.aria_label(label))
            .relative()
            .w_full()
            .when(vertical, |this| {
                this.style_with(|s| s.size.height = Some(gpui::relative(1.0).into()))
            })
            .child(row)
    }
}
