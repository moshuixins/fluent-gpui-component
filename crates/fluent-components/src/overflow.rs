//! Fluent 2 溢出容器。
//!
//! 对应 React v9 `Overflow` / `OverflowItem` / `OverflowDivider` 的核心行为:
//! 横向空间不足时,放不下的项收进尾部的「⋯」菜单,菜单用本库 `Popover`
//! 承载;`minimum_visible` 保证至少显示几项。
//!
//! 测量方式:
//! - 行容器 `on_children_prepainted` 取可用宽度;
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

use crate::popover::Popover;

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一个溢出项。
#[derive(Clone)]
pub struct OverflowItem {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl OverflowItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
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

struct OverflowState {
    visible: usize,
    open: bool,
}

fn measure_visible(
    items: usize,
    widths: &RefCell<Vec<Option<f32>>>,
    available: f32,
    more_width: f32,
    minimum_visible: usize,
    current: usize,
) -> usize {
    if available <= 0.0 {
        return current;
    }
    let widths = widths.borrow();
    let more = more_width.max(36.0);
    let mut used = 0.0;
    let mut visible = 0;
    for index in 0..items {
        let Some(width) = widths.get(index).copied().flatten() else {
            return current;
        };
        let reserve = if visible + 1 < items { more } else { 0.0 };
        if used + width + reserve <= available || visible < minimum_visible {
            used += width;
            visible += 1;
        } else {
            break;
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
    aria_label: Option<SharedString>,
}

impl Overflow {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            minimum_visible: 1,
            aria_label: None,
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
        let disabled_fg = c.neutral_foreground_disabled;
        let hover_bg = c.neutral_background_1_hover;
        let pressed_bg = c.neutral_background_1_pressed;
        let focus_color = c.stroke_focus_2;
        let family = theme.font_family;
        let role = TextRole::Body1.style();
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
                |_, _| Rc::new(Cell::new(36.0f32)),
            )
            .read(cx)
            .clone();
        let overflow_id = self.id.clone();
        let visible = state.borrow().visible.min(len);
        let open = state.borrow().open;
        let more_shown = visible < len;

        let recompute = {
            let state = state.clone();
            let widths = widths.clone();
            let available = available.clone();
            let more_width = more_width.clone();
            move |window: &mut Window| {
                let current = state.borrow().visible.min(len);
                let next = measure_visible(
                    len,
                    &widths,
                    available.get(),
                    more_width.get(),
                    minimum_visible,
                    current,
                );
                if next != current {
                    state.borrow_mut().visible = next;
                    window.refresh();
                    window.request_animation_frame();
                }
            }
        };

        let outer_recompute = recompute.clone();
        let row_recompute = recompute.clone();
        let widths_for_row = widths.clone();
        let available_for_outer = available.clone();
        let more_width_for_row = more_width.clone();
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
            .on_children_prepainted(move |bounds, window, _cx| {
                let mut widths = widths_for_row.borrow_mut();
                for (index, bounds) in bounds.iter().take(visible_for_row).enumerate() {
                    if index < widths.len() {
                        widths[index] = Some(bounds.size.width.as_f32());
                    }
                }
                if more_shown_for_row
                    && let Some(bounds) = bounds.get(visible_for_row)
                {
                    more_width_for_row.set(bounds.size.width.as_f32().max(36.0));
                }
                drop(widths);
                row_recompute(window);
            })
            .id(ElementId::Name(format!("{overflow_id}-overflow-row").into()))
            .flex()
            .items_center()
            .style_with(move |s| {
                s.gap = gap_refinement(4.0, 0.0);
                s.overflow.x = Some(gpui::Overflow::Hidden);
            })
            .w_full();

        for (index, item) in items.iter().take(visible).enumerate() {
            row = row.child(item_element(index, item));
        }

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
                .child("⋯");

            let hidden: Vec<(usize, OverflowItem)> = items
                .iter()
                .enumerate()
                .skip(visible)
                .map(|(index, item)| (index, item.clone()))
                .collect();
            let state_for_open = state_for_more.clone();
            let menu = {
                let overflow_id = overflow_id.clone();
                let hidden = hidden;
                move |window: &mut Window, cx: &mut App| {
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
                    for (index, item) in hidden {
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
            let more = Popover::new(ElementId::NamedChild(
                Arc::new(ElementId::Name(format!("{overflow_id}-overflow").into())),
                "more-popover".into(),
            ))
            .padding(4.0)
            .offset(4.0)
            .open(open)
            .on_open_change(move |is_open, window, _cx| {
                state_for_open_change.borrow_mut().open = *is_open;
                window.refresh();
            })
            .trigger(move |_, _, _| more.into_any_element())
            .content(menu)
            .into_any_element();
            row = row.child(more);
        }

        let outer_id = self.id.clone();
        let aria_label = self.aria_label.clone();
        div()
            .on_children_prepainted(move |bounds, window, _cx| {
                if let Some(bounds) = bounds.first() {
                    available_for_outer.set(bounds.size.width.as_f32());
                }
                outer_recompute(window);
            })
            .id(ElementId::Name(format!("{outer_id}-overflow").into()))
            .role(Role::Group)
            .when_some(aria_label, |this, label| this.aria_label(label))
            .relative()
            .w_full()
            .child(row)
    }
}
