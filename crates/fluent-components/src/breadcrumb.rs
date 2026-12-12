//! Fluent 2 面包屑。
//!
//! 对应 React v9 `Breadcrumb` / `BreadcrumbItem` / `BreadcrumbButton`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `size` | small(24)/ medium(32)/ large(40) |
//! | `divider` | 默认 `›`,可替换 |
//! | `max_items` | 最多显示多少个面包屑项(不含省略号) |
//! | `overflow_aria_label` | 省略号按钮的读屏名称 |
//! | item | `icon`、`href`、`current`、`disabled`、`on_click` |
//!
//! 非当前项是 Tab 可达的按钮(Enter/Space 激活),hover 出下划线;
//! 当前项用 `Foreground1` 且不可点击,其余项用 `Foreground2`。
//!
//! 溢出折叠:容器宽度不足以放下全部项时,保留第一项与末尾若干项,
//! 中间项收进省略号(`…`)Popover 菜单;宽度变化会自动重算。也可以用
//! `max_items` 显式限制可见项数量。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement};
use fluent_tokens::TextRole;
use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, UnderlineStyle, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use crate::icon::{Icon, IconName};
use crate::menu::{Menu, MenuItem};
use crate::popover::Popover;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BreadcrumbSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl BreadcrumbSize {
    fn height(self) -> f32 {
        match self {
            BreadcrumbSize::Small => 24.0,
            BreadcrumbSize::Medium => 32.0,
            BreadcrumbSize::Large => 40.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            BreadcrumbSize::Small => TextRole::Caption1,
            BreadcrumbSize::Medium => TextRole::Body1,
            BreadcrumbSize::Large => TextRole::Subtitle2,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 一个面包屑项。
pub struct BreadcrumbItem {
    id: SharedString,
    text: SharedString,
    icon: Option<gpui::AnyElement>,
    href: Option<SharedString>,
    current: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl BreadcrumbItem {
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            icon: None,
            href: None,
            current: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 点击后由系统浏览器打开。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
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

struct BreadcrumbOverflowState {
    widths: Vec<f32>,
    divider: f32,
    hidden: usize,
}

enum BreadcrumbNode {
    Item(usize),
    Ellipsis,
}

fn auto_hidden(
    count: usize,
    widths: &[f32],
    divider: f32,
    gap: f32,
    available: f32,
    ellipsis: f32,
) -> usize {
    if count <= 2 || available <= 0.0 {
        return 0;
    }
    let natural = widths.iter().sum::<f32>()
        + divider * (count - 1) as f32
        + gap * 2.0 * (count - 1) as f32;
    if natural <= available + 0.5 {
        return 0;
    }
    let mut hidden = count - 2;
    for suffix in 1..=(count - 2) {
        let suffix_width: f32 = widths[count - suffix..].iter().sum();
        let visible = 2 + suffix;
        let total = widths[0]
            + ellipsis
            + suffix_width
            + divider * (visible - 1) as f32
            + gap * 2.0 * (visible - 1) as f32;
        if total <= available + 0.5 {
            hidden = count - 1 - suffix;
        } else {
            break;
        }
    }
    hidden.min(count - 2)
}

/// Fluent 面包屑。
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: SharedString,
    items: Vec<BreadcrumbItem>,
    size: BreadcrumbSize,
    divider: SharedString,
    max_items: Option<usize>,
    overflow_aria_label: SharedString,
}

impl Breadcrumb {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            size: BreadcrumbSize::Medium,
            divider: SharedString::from("›"),
            max_items: None,
            overflow_aria_label: "More breadcrumb items".into(),
        }
    }

    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn size(mut self, size: BreadcrumbSize) -> Self {
        self.size = size;
        self
    }

    pub fn divider(mut self, divider: impl Into<SharedString>) -> Self {
        self.divider = divider.into();
        self
    }

    /// 最多显示多少个面包屑项(不含 `…`)。至少保留第一项与最后一项。
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = Some(max_items.max(2));
        self
    }

    /// 省略号按钮的读屏名称。
    pub fn overflow_aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.overflow_aria_label = label.into();
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let role = self.size.text().style();
        let height = self.size.height();
        let family = theme.font_family;
        let divider_color = c.neutral_foreground_4;
        let link_color = c.neutral_foreground_2;
        let link_hover = c.neutral_foreground_1;
        let current_color = c.neutral_foreground_1;
        let disabled_color = c.neutral_foreground_disabled;
        let focus_color = c.stroke_focus_2;
        let count = self.items.len();
        let gap = 8.0;
        let ellipsis_width = 24.0;
        let max_items = self.max_items;

        let overflow_state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-breadcrumb-overflow", self.id).into()),
                cx,
                |_, _| {
                    Rc::new(RefCell::new(BreadcrumbOverflowState {
                        widths: Vec::new(),
                        divider: 0.0,
                        hidden: 0,
                    }))
                },
            )
            .read(cx)
            .clone();
        {
            let mut state = overflow_state.borrow_mut();
            if state.widths.len() != count {
                state.widths = vec![0.0; count];
                state.divider = 0.0;
                state.hidden = 0;
            }
        }
        let cap_hidden = max_items
            .map(|max_items| count.saturating_sub(max_items.max(2)))
            .unwrap_or(0);
        let hidden = overflow_state
            .borrow()
            .hidden
            .max(cap_hidden)
            .min(count.saturating_sub(2));

        let overflow_open = window
            .use_keyed_state(
                ElementId::Name(format!("{}-breadcrumb-overflow-open", self.id).into()),
                cx,
                |_, _| Rc::new(Cell::new(false)),
            )
            .read(cx)
            .clone();

        let nodes: Vec<BreadcrumbNode> = if hidden == 0 {
            (0..count).map(BreadcrumbNode::Item).collect()
        } else {
            let mut nodes = Vec::with_capacity(count - hidden + 1);
            nodes.push(BreadcrumbNode::Item(0));
            nodes.push(BreadcrumbNode::Ellipsis);
            nodes.extend((hidden + 1..count).map(BreadcrumbNode::Item));
            nodes
        };

        let mut items: Vec<Option<BreadcrumbItem>> =
            self.items.into_iter().map(Some).collect();
        let mut root = div()
            .id(ElementId::Name(format!("{}-breadcrumb", self.id).into()))
            .debug_selector(|| "breadcrumb".into())
            .role(Role::Navigation)
            .flex()
            .items_center()
            .style_with(move |s| {
                s.size.height = Some(px(height).into());
                s.size.width = Some(gpui::relative(1.0).into());
                s.gap = gap_refinement(gap, 0.0);
            })
            .font_family(family)
            .text_size(px(role.size()))
            .line_height(px(role.line_height()));

        for (position, node) in nodes.iter().enumerate() {
            match node {
                BreadcrumbNode::Item(index) => {
                    let Some(item) = items[*index].take() else {
                        continue;
                    };
                    let interactive = !item.current && !item.disabled;
                    let color = if item.disabled {
                        disabled_color
                    } else if item.current {
                        current_color
                    } else {
                        link_color
                    };
                    let entry_id = ElementId::NamedChild(
                        Arc::new(ElementId::Name(
                            format!("{}-breadcrumb", self.id).into(),
                        )),
                        item.id.clone(),
                    );
                    let focus_key = ElementId::NamedChild(
                        Arc::new(entry_id.clone()),
                        "focus".into(),
                    );
                    let focus = window
                        .use_keyed_state(focus_key, cx, |_, cx| cx.focus_handle())
                        .read(cx)
                        .clone()
                        .tab_stop(interactive);
                    let focus_for_press = focus.clone();
                    let href = item.href.clone();
                    let handler = item.on_click.clone();
                    let item_index = *index;
                    let text = item.text.clone();

                    let mut entry = div()
                        .id(entry_id)
                        .debug_selector(move || format!("breadcrumb-item-{item_index}"))
                        .role(if item.current {
                            Role::Group
                        } else if href.is_some() {
                            Role::Link
                        } else {
                            Role::Button
                        })
                        .aria_label(text.clone())
                        .flex()
                        .items_center()
                        .style_with(move |s| {
                            s.size.height = Some(px(height).into());
                            s.corner_radii = corners_refinement(2.0);
                            s.text.color = Some(color.hsla());
                            s.gap = gap_refinement(4.0, 0.0);
                        })
                        .when(interactive, |this| {
                            this.track_focus(&focus)
                                .cursor_pointer()
                                .hover(move |mut s| {
                                    s.text.color = Some(link_hover.hsla());
                                    s.text.underline = Some(UnderlineStyle::default());
                                    s
                                })
                                .focus_visible(move |mut s| {
                                    s.box_shadow = Some(vec![gpui::BoxShadow {
                                        color: focus_color.hsla(),
                                        offset: gpui::point(px(0.0), px(0.0)),
                                        blur_radius: px(0.0),
                                        spread_radius: px(1.5),
                                        inset: false,
                                    }]);
                                    s
                                })
                                .on_mouse_down(
                                    gpui::MouseButton::Left,
                                    move |_, window, cx| {
                                        focus_for_press.focus(window, cx);
                                    },
                                )
                                .on_click(move |event, window, cx| {
                                    if let Some(handler) = handler.as_ref() {
                                        handler(event, window, cx);
                                    } else if let Some(href) = href.as_ref() {
                                        cx.open_url(href);
                                    }
                                })
                        });

                    if let Some(icon) = item.icon {
                        entry = entry.child(
                            div()
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .line_height(gpui::relative(1.0))
                                .text_size(px(16.0))
                                .child(icon),
                        );
                    }
                    entry = entry.child(text);

                    let widths = overflow_state.clone();
                    root = root.child(
                        div()
                            .flex_none()
                            .on_children_prepainted(move |bounds, _, _| {
                                if let Some(bounds) = bounds.first()
                                    && let Some(slot) =
                                        widths.borrow_mut().widths.get_mut(item_index)
                                {
                                    *slot = bounds.size.width.as_f32();
                                }
                            })
                            .child(entry),
                    );
                }
                BreadcrumbNode::Ellipsis => {
                    let mut menu = Menu::new(format!("{}-overflow-menu", self.id));
                    for slot in items.iter_mut().take(hidden + 1).skip(1) {
                        let Some(item) = slot.take() else {
                            continue;
                        };
                        let handler = item.on_click.clone();
                        let href = item.href.clone();
                        let open = overflow_open.clone();
                        menu = menu.push(
                            MenuItem::new(item.text.clone())
                                .disabled(item.disabled)
                                .on_click(move |event, window, cx| {
                                    open.set(false);
                                    window.refresh();
                                    if let Some(handler) = handler.as_ref() {
                                        handler(event, window, cx);
                                    } else if let Some(href) = href.as_ref() {
                                        cx.open_url(href);
                                    }
                                }),
                        );
                    }
                    let trigger_id = ElementId::Name(
                        format!("{}-breadcrumb-overflow-trigger", self.id).into(),
                    );
                    let trigger = div()
                        .id(trigger_id)
                        .debug_selector(|| "breadcrumb-overflow".into())
                        .role(Role::Button)
                        .aria_label(self.overflow_aria_label.clone())
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .style_with(move |s| {
                            s.size.width = Some(px(ellipsis_width).into());
                            s.size.height = Some(px(height).into());
                            s.corner_radii = corners_refinement(2.0);
                            s.text.color = Some(link_color.hsla());
                        })
                        .hover(move |mut s| {
                            s.text.color = Some(link_hover.hsla());
                            s.text.underline = Some(UnderlineStyle::default());
                            s
                        })
                        .child(
                            Icon::new(IconName::MoreHorizontal)
                                .size(16.0)
                                .color(link_color),
                        );
                    let open = overflow_open.get();
                    let open_for_change = overflow_open.clone();
                    let popover = Popover::new(ElementId::Name(
                        format!("{}-breadcrumb-overflow-popover", self.id).into(),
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
                            .debug_selector(|| "breadcrumb-overflow-menu".into())
                            .child(menu)
                            .into_any_element()
                    });
                    root = root.child(popover);
                }
            }

            if position + 1 < nodes.len() {
                let widths = overflow_state.clone();
                let divider_text = self.divider.clone();
                root = root.child(
                    div()
                        .flex_none()
                        .on_children_prepainted(move |bounds, _, _| {
                            if let Some(bounds) = bounds.first() {
                                widths.borrow_mut().divider =
                                    bounds.size.width.as_f32();
                            }
                        })
                        .line_height(gpui::relative(1.0))
                        .text_color(divider_color.hsla())
                        .child(div().child(divider_text)),
                );
            }
        }

        let overflow_for_measure = overflow_state.clone();
        div()
            .on_children_prepainted(move |bounds, window, _| {
                let Some(bounds) = bounds.first() else {
                    return;
                };
                let available = bounds.size.width.as_f32();
                if cap_hidden > 0 {
                    return;
                }
                let mut state = overflow_for_measure.borrow_mut();
                if state.widths.iter().any(|width| *width <= 0.0)
                    || state.divider <= 0.0
                {
                    return;
                }
                let next = auto_hidden(
                    count,
                    &state.widths,
                    state.divider,
                    gap,
                    available,
                    ellipsis_width,
                )
                .min(count.saturating_sub(2));
                if state.hidden != next {
                    state.hidden = next;
                    drop(state);
                    window.request_animation_frame();
                    window.refresh();
                }
            })
            .style_with(|s| s.size.width = Some(gpui::relative(1.0).into()))
            .child(root)
    }
}
