//! Fluent 2 折叠面板。
//!
//! 对应 React v9 `Accordion`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `collapsible` | 展开项能否再收起(默认 false) |
//! | `multiple` | 是否允许同时展开多项(默认 false) |
//! | `open_items` / `default_open_items` | 受控 / 非受控展开集合 |
//! | `appearance` | transparent(默认)/ filled / subtle |
//! | `size` | small(32)/ medium(44)/ large(56) 头高 |
//! | `expand_icon_position` | start / end(默认) |
//!
//! 每个头是真正的按钮(Tab 可达,Enter/Space 开合)。面板展开/收起时先
//! 测量内容高度,再用 200ms `durationNormal` + `curveDecelerateMid` 动画
//! 过渡高度并裁剪溢出;收起动画结束后才卸载内容(与 Fluent Collapse 的
//! `unmountOnExit` 一致)。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement,
    padding_refinement,
};
use fluent_tokens::{Color, Curve, Duration as MotionDuration, TextRole};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use crate::icon::{Icon, IconName};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AccordionAppearance {
    #[default]
    Transparent,
    Filled,
    Subtle,
}

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AccordionSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl AccordionSize {
    fn header_height(self) -> f32 {
        match self {
            AccordionSize::Small => 32.0,
            AccordionSize::Medium => 44.0,
            AccordionSize::Large => 56.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            AccordionSize::Small => TextRole::Caption1Strong,
            AccordionSize::Medium => TextRole::Body1Strong,
            AccordionSize::Large => TextRole::Subtitle2,
        }
    }

    fn padding_h(self) -> f32 {
        match self {
            AccordionSize::Small => 8.0,
            AccordionSize::Medium => 12.0,
            AccordionSize::Large => 16.0,
        }
    }
}

/// 展开图标的位置。对应 Fluent 的 `expandIconPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AccordionIconPosition {
    Start,
    #[default]
    End,
}

/// `onToggle` 的数据。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionToggle {
    pub value: SharedString,
    pub open: bool,
    pub open_items: Vec<SharedString>,
}

type ToggleHandler = Rc<dyn Fn(&AccordionToggle, &mut Window, &mut App)>;
type ToggleItem = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct AccordionItemData {
    value: SharedString,
    header: SharedString,
    content: AnyElement,
    disabled: bool,
    icon: Option<AnyElement>,
}

/// 一个折叠项。
#[derive(IntoElement)]
pub struct AccordionItem {
    value: SharedString,
    header: SharedString,
    content: AnyElement,
    disabled: bool,
    icon: Option<AnyElement>,
}

impl AccordionItem {
    pub fn new(
        value: impl Into<SharedString>,
        header: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            value: value.into(),
            header: header.into(),
            content: content.into_any_element(),
            disabled: false,
            icon: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 标题前的图标。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

impl RenderOnce for AccordionItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // Accordion 内部只使用数据形态;这里保留 IntoElement 便于单独调试。
        div()
            .child(self.header)
            .when(self.disabled, |this| this.opacity(0.5))
            .child(self.content)
    }
}

#[derive(Default)]
struct AccordionState {
    open: Vec<SharedString>,
}

/// 单个面板的高度动画状态。`visible` 在收起动画期间保持为 true,
/// `measured` 是上一次布局测得的内容(含面板 padding)高度。
#[derive(Default)]
struct AccordionPanelState {
    visible: bool,
    closing: bool,
    generation: u64,
    measured: Option<f32>,
}

/// Fluent 折叠面板。
#[derive(IntoElement)]
pub struct Accordion {
    id: SharedString,
    items: Vec<AccordionItemData>,
    collapsible: bool,
    multiple: bool,
    open_items: Option<Vec<SharedString>>,
    default_open_items: Vec<SharedString>,
    appearance: AccordionAppearance,
    size: AccordionSize,
    icon_position: AccordionIconPosition,
    on_toggle: Option<ToggleHandler>,
}

impl Accordion {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            collapsible: false,
            multiple: false,
            open_items: None,
            default_open_items: Vec::new(),
            appearance: AccordionAppearance::Transparent,
            size: AccordionSize::Medium,
            icon_position: AccordionIconPosition::End,
            on_toggle: None,
        }
    }

    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(AccordionItemData {
            value: item.value,
            header: item.header,
            content: item.content,
            disabled: item.disabled,
            icon: item.icon,
        });
        self
    }

    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn open_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.open_items = Some(items.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_open_items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.default_open_items = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn appearance(mut self, appearance: AccordionAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: AccordionSize) -> Self {
        self.size = size;
        self
    }

    pub fn expand_icon_position(mut self, position: AccordionIconPosition) -> Self {
        self.icon_position = position;
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&AccordionToggle, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let Accordion {
            id,
            items,
            collapsible,
            multiple,
            open_items,
            default_open_items,
            appearance,
            size,
            icon_position,
            on_toggle,
        } = self;
        let values: Vec<SharedString> = items.iter().map(|item| item.value.clone()).collect();
        let disabled: Vec<bool> = items.iter().map(|item| item.disabled).collect();
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-accordion-state").into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(AccordionState {
                        open: default_open_items,
                    }))
                },
            )
            .read(cx)
            .clone();
        let open = open_items.unwrap_or_else(|| state.borrow().open.clone());
        let role = size.text().style();
        let (bg, hover_bg, panel_bg) = match appearance {
            AccordionAppearance::Transparent => (
                Color::TRANSPARENT,
                c.neutral_background_1_hover,
                Color::TRANSPARENT,
            ),
            AccordionAppearance::Filled => (
                c.neutral_background_3,
                c.neutral_background_3_hover,
                c.neutral_background_1,
            ),
            AccordionAppearance::Subtle => (
                c.subtle_background,
                c.subtle_background_hover,
                Color::TRANSPARENT,
            ),
        };
        let root_bg = if appearance == AccordionAppearance::Filled {
            c.neutral_background_1
        } else {
            Color::TRANSPARENT
        };
        let focus_color = c.stroke_focus_2;
        let fg = c.neutral_foreground_1;
        let disabled_fg = c.neutral_foreground_disabled;
        let icon_color = c.neutral_foreground_2;
        let divider = c.neutral_stroke_2;
        let family = theme.font_family;

        let toggle: ToggleItem = Rc::new({
            let state = state.clone();
            let values = values.clone();
            let disabled = disabled.clone();
            let on_toggle = on_toggle.clone();
            move |index, window, cx| {
                if disabled.get(index).copied().unwrap_or(false) {
                    return;
                }
                let Some(value) = values.get(index).cloned() else {
                    return;
                };
                let mut next = state.borrow().open.clone();
                let was_open = next.iter().any(|item| item == &value);
                let is_open = !was_open;
                if is_open {
                    if !multiple {
                        next.clear();
                    }
                    next.push(value.clone());
                } else {
                    if !collapsible && next.len() <= 1 {
                        return;
                    }
                    next.retain(|item| item != &value);
                }
                state.borrow_mut().open = next.clone();
                if let Some(handler) = on_toggle.as_ref() {
                    handler(
                        &AccordionToggle {
                            value,
                            open: is_open,
                            open_items: next,
                        },
                        window,
                        cx,
                    );
                }
                window.refresh();
            }
        });

        let mut root = div()
            .id(ElementId::Name(format!("{id}-accordion").into()))
            .role(Role::Group)
            .flex()
            .flex_col()
            .font_family(family)
            .text_size(px(role.size()))
            .line_height(px(role.line_height()))
            .style_with(move |s| {
                s.background = Some(root_bg.hsla().into());
            });

        let count = items.len();
        for (index, item) in items.into_iter().enumerate() {
            let is_open = open.iter().any(|value| value == &item.value);
            let is_disabled = item.disabled;
            let focus = window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(ElementId::Name(format!("{id}-accordion").into())),
                        format!("focus-{index}").into(),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
                .tab_stop(!is_disabled);
            let focus_for_press = focus.clone();
            let toggle_for_header = toggle.clone();
            let header_color = if is_disabled { disabled_fg } else { fg };
            let header_hover = hover_bg;
            let chevron = if is_open {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            };

            let mut header = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{id}-accordion").into())),
                    format!("header-{index}").into(),
                ))
                .debug_selector(|| "accordion-header".into())
                .role(Role::Button)
                .aria_label(item.header.clone())
                .aria_expanded(is_open)
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.height = Some(px(size.header_height()).into());
                    s.padding = padding_refinement(0.0, size.padding_h());
                    s.gap = gap_refinement(8.0, 0.0);
                    s.background = Some(bg.hsla().into());
                    s.text.color = Some(header_color.hsla());
                })
                .when(!is_disabled, |this| {
                    this.track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |mut s| {
                            s.background = Some(header_hover.hsla().into());
                            s
                        })
                        .focus_visible(move |mut s| {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(2.0),
                                inset: true,
                            }]);
                            s
                        })
                        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            focus_for_press.focus(window, cx);
                        })
                        .on_click(move |_, window, cx| {
                            toggle_for_header(index, window, cx);
                        })
                });

            let icon_element = item.icon.map(|icon| {
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .text_size(px(16.0))
                    .child(icon)
                    .into_any_element()
            });
            let chevron_element = div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .line_height(gpui::relative(1.0))
                .text_size(px(16.0))
                .text_color(icon_color.hsla())
                .child(Icon::new(chevron).size(16.0).color(icon_color))
                .into_any_element();

            if icon_position == AccordionIconPosition::Start {
                header = header
                    .child(chevron_element)
                    .when_some(icon_element, |this, icon| this.child(icon))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(gpui::FontWeight::from(600.0))
                            .child(item.header.clone()),
                    );
            } else {
                header = header
                    .when_some(icon_element, |this, icon| this.child(icon))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(gpui::FontWeight::from(600.0))
                            .child(item.header.clone()),
                    )
                    .child(chevron_element);
            }

            let mut item_wrapper = div()
                .flex()
                .flex_col()
                .style_with(move |s| {
                    if index + 1 < count {
                        s.border_widths.bottom = Some(px(1.0).into());
                        s.border_color = Some(divider.hsla());
                    }
                })
                .child(header.a11y_disabled(is_disabled));

            let panel_state = window
                .use_keyed_state(
                    ElementId::NamedChild(
                        Arc::new(ElementId::Name(
                            format!("{id}-accordion").into(),
                        )),
                        format!("panel-state-{index}").into(),
                    ),
                    cx,
                    |_, _| Rc::new(RefCell::new(AccordionPanelState::default())),
                )
                .read(cx)
                .clone();
            let (panel_visible, panel_closing, panel_generation, start_close) = {
                let mut state = panel_state.borrow_mut();
                let mut start_close = false;
                if is_open {
                    if !state.visible || state.closing {
                        state.visible = true;
                        state.closing = false;
                        state.measured = None;
                        state.generation = state.generation.wrapping_add(1);
                    }
                } else if state.visible && !state.closing {
                    state.closing = true;
                    state.generation = state.generation.wrapping_add(1);
                    start_close = true;
                }
                (
                    state.visible,
                    state.closing,
                    state.generation,
                    start_close,
                )
            };
            if start_close {
                let handle = window.window_handle();
                let timer_state = panel_state.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(
                            MotionDuration::Normal.ms(),
                        ))
                        .await;
                    let finished = {
                        let mut state = timer_state.borrow_mut();
                        if state.generation == panel_generation && state.closing {
                            state.visible = false;
                            state.closing = false;
                            true
                        } else {
                            false
                        }
                    };
                    if finished {
                        handle
                            .update(cx, |_, window, _| window.refresh())
                            .ok();
                    }
                })
                .detach();
            }

            if panel_visible {
                let padding = size.padding_h();
                let panel_id = ElementId::NamedChild(
                    Arc::new(ElementId::Name(format!("{id}-accordion").into())),
                    format!("panel-{index}").into(),
                );
                let measured_for_children = panel_state.clone();
                let measured_for_animation = panel_state.clone();
                item_wrapper = item_wrapper.child(
                    div()
                        .on_children_prepainted(move |bounds, window, _cx| {
                            let Some(bounds) = bounds.first() else {
                                return;
                            };
                            let height = bounds.size.height.as_f32();
                            let mut state = measured_for_children.borrow_mut();
                            if state
                                .measured
                                .is_none_or(|measured| (measured - height).abs() > 0.5)
                            {
                                state.measured = Some(height);
                                drop(state);
                                // 也请求一帧:reduce_motion 下 with_animation
                                // 不会自行续帧,需要主动让视图带上新高度。
                                window.request_animation_frame();
                                window.refresh();
                            }
                        })
                        .id(panel_id.clone())
                        .debug_selector(|| "accordion-panel".into())
                        .style_with(|s| {
                            // 高度动画期间裁剪内容,避免溢出到相邻项。
                            s.overflow.x = Some(gpui::Overflow::Hidden);
                            s.overflow.y = Some(gpui::Overflow::Hidden);
                        })
                        .with_animation(
                            ElementId::NamedChild(
                                Arc::new(ElementId::Name(
                                    format!("{id}-accordion").into(),
                                )),
                                format!("panel-motion-{index}-{panel_generation}")
                                    .into(),
                            ),
                            Animation::new(std::time::Duration::from_millis(
                                MotionDuration::Normal.ms(),
                            ))
                            .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                            move |el, delta| {
                                let measured = measured_for_animation
                                    .borrow()
                                    .measured
                                    .unwrap_or(0.0);
                                let progress = if panel_closing {
                                    1.0 - delta
                                } else {
                                    delta
                                };
                                el.opacity(progress).style_with(move |s| {
                                    s.size.height =
                                        Some(px(measured * progress).into());
                                })
                            },
                        )
                        .child(
                            div()
                                .flex_none()
                                .style_with(move |s| {
                                    s.background = Some(panel_bg.hsla().into());
                                    s.padding.bottom = Some(px(padding).into());
                                    s.padding.left = Some(px(padding).into());
                                    s.padding.right = Some(px(padding).into());
                                })
                                .child(item.content),
                        ),
                );
            }

            root = root.child(item_wrapper);
        }

        root
    }
}
