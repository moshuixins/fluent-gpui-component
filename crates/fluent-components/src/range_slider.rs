//! Fluent 2 范围滑块。
//!
//! 对应 `@fluentui/react-range-slider-preview` 的 `RangeSlider`:
//!
//! - `value` / `default_value`:`{ start, end }`(默认 min..max)
//! - `min` / `max` / `step`:默认 0 / 100 / 1
//! - `size` small / medium、`vertical`、`disabled`
//! - `on_change`:拖动或键盘改变时回调
//!
//! 视觉与 [`crate::Slider`] 共用 Fluent 轨道:未填充 `NeutralStroke1`,
//! 两拇指之间 `CompoundBrandBackground`;拇指白底 + 品牌描边,聚焦外圈 2px。
//! 两个拇指都是 `role=slider`,方向键步进、Home/End 到端点、PageUp/Down
//! 大步进;拖动时按最近拇指决定拾取,保持 start ≤ end。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, StyleBuilderExt, border_refinement,
    corners_refinement,
};
use gpui::{
    App, Bounds, ElementId, FocusHandle, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::slider::SliderSize;

/// 范围值。`start` 不大于 `end`。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct RangeSliderValue {
    pub start: f32,
    pub end: f32,
}

impl RangeSliderValue {
    pub fn new(start: f32, end: f32) -> Self {
        Self {
            start: start.min(end),
            end: start.max(end),
        }
    }
}

type ChangeHandler = Rc<dyn Fn(RangeSliderValue, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Thumb {
    Start,
    End,
}

struct RangeSliderState {
    value: RangeSliderValue,
    active: Thumb,
    dragging: Option<Thumb>,
    synced_value: Option<RangeSliderValue>,
}

/// Fluent 范围滑块。
#[derive(IntoElement)]
pub struct RangeSlider {
    id: SharedString,
    size: SliderSize,
    vertical: bool,
    length: f32,
    min: f32,
    max: f32,
    step: f32,
    value: Option<RangeSliderValue>,
    default_value: Option<RangeSliderValue>,
    disabled: bool,
    aria_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl RangeSlider {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: SliderSize::Medium,
            vertical: false,
            length: 200.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            value: None,
            default_value: None,
            disabled: false,
            aria_label: None,
            on_change: None,
        }
    }

    pub fn size(mut self, size: SliderSize) -> Self {
        self.size = size;
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step.max(0.0001);
        self
    }

    pub fn value(mut self, value: RangeSliderValue) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: RangeSliderValue) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(RangeSliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn clamp_value(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let clamped = value.clamp(min, max);
    let steps = ((clamped - min) / step).round();
    (min + steps * step).clamp(min, max)
}

impl RangeSlider {
    fn fraction(&self, value: f32) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let colors = theme.colors;
        let (min, max, step) = (self.min, self.max, self.step.max(0.0001));
        let initial = self.default_value.unwrap_or(RangeSliderValue::new(min, max));
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-range-slider-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(RangeSliderState {
                        value: initial,
                        active: Thumb::Start,
                        dragging: None,
                        synced_value: None,
                    }))
                },
            )
            .read(cx)
            .clone();
        if self.value != state.borrow().synced_value {
            let mut state = state.borrow_mut();
            state.synced_value = self.value;
            if let Some(value) = self.value {
                state.value = RangeSliderValue::new(
                    value.start.clamp(min, max),
                    value.end.clamp(min, max),
                );
            }
        }
        let value = state.borrow().value;
        let start_fraction = self.fraction(value.start);
        let end_fraction = self.fraction(value.end);
        let rail = self.size.rail();
        let thumb = self.size.thumb();
        let height = self.size.height();
        let vertical = self.vertical;
        let disabled = self.disabled;
        let length = self.length;
        let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let bounds_for_drag = bounds.clone();

        let start_focus = window
            .use_keyed_state(
                ElementId::NamedChild(
                    std::sync::Arc::new(ElementId::Name(
                        format!("{}-range-slider", self.id).into(),
                    )),
                    "start-focus".into(),
                ),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let end_focus = window
            .use_keyed_state(
                ElementId::NamedChild(
                    std::sync::Arc::new(ElementId::Name(
                        format!("{}-range-slider", self.id).into(),
                    )),
                    "end-focus".into(),
                ),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        let update = {
            let state = state.clone();
            let on_change = self.on_change.clone();
            Rc::new(move |thumb: Thumb, value: f32, window: &mut Window, cx: &mut App| {
                let mut state = state.borrow_mut();
                let next = match thumb {
                    Thumb::Start => RangeSliderValue::new(
                        value.clamp(min, state.value.end),
                        state.value.end,
                    ),
                    Thumb::End => RangeSliderValue::new(
                        state.value.start,
                        value.clamp(state.value.start, max),
                    ),
                };
                state.active = thumb;
                if state.value == next {
                    return;
                }
                state.value = next;
                drop(state);
                if let Some(handler) = on_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            })
        };

        let update_for_drag = update.clone();
        let state_for_down = state.clone();
        let state_for_move = state.clone();
        let state_for_up = state.clone();

        let thumb_el = |thumb_kind: Thumb, fraction: f32, focus: FocusHandle| {
            let this_value = match thumb_kind {
                Thumb::Start => value.start,
                Thumb::End => value.end,
            };
            let state_for_keys = state.clone();
            let update_for_keys = update.clone();
            let focus_color = colors.stroke_focus_2;
            let border_color = colors.compound_brand_stroke;
            let thumb_bg = colors.neutral_background_1;
            let state_for_thumb = state.clone();
            let focus_for_mouse = focus.clone();
            let mut el = div()
                .id(ElementId::NamedChild(
                    std::sync::Arc::new(ElementId::Name(
                        format!("{}-range-slider", self.id).into(),
                    )),
                    match thumb_kind {
                        Thumb::Start => "start-thumb".into(),
                        Thumb::End => "end-thumb".into(),
                    },
                ))
                .debug_selector(move || match thumb_kind {
                    Thumb::Start => "range-start-thumb".into(),
                    Thumb::End => "range-end-thumb".into(),
                })
                .track_focus(&focus)
                .tab_stop(!disabled)
                .role(Role::Slider)
                .aria_label(match thumb_kind {
                    Thumb::Start => "Range start",
                    Thumb::End => "Range end",
                })
                .aria_numeric_value(this_value as f64)
                .aria_min_numeric_value(min as f64)
                .aria_max_numeric_value(max as f64)
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.size.width = Some(px(thumb).into());
                    s.size.height = Some(px(thumb).into());
                    s.corner_radii = corners_refinement(thumb / 2.0);
                    s.background = Some(thumb_bg.hsla().into());
                    s.border_widths = border_refinement(2.0);
                    s.border_color = Some(border_color.hsla());
                    if vertical {
                        s.inset.bottom = Some(gpui::relative(fraction).into());
                        s.margin.bottom = Some(px(-(thumb / 2.0)).into());
                        s.inset.left = Some(gpui::relative(0.5).into());
                        s.margin.left = Some(px(-(thumb / 2.0)).into());
                    } else {
                        s.inset.left = Some(gpui::relative(fraction).into());
                        s.margin.left = Some(px(-(thumb / 2.0)).into());
                        s.inset.top = Some(gpui::relative(0.5).into());
                        s.margin.top = Some(px(-(thumb / 2.0)).into());
                    }
                })
                .focus_visible(move |mut s| {
                    s.border_color = Some(focus_color.hsla());
                    s
                });
            if !disabled {
                el = el
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        focus_for_mouse.focus(window, cx);
                        let mut state = state_for_thumb.borrow_mut();
                        state.active = thumb_kind;
                        state.dragging = Some(thumb_kind);
                    })
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let current = match thumb_kind {
                            Thumb::Start => state_for_keys.borrow().value.start,
                            Thumb::End => state_for_keys.borrow().value.end,
                        };
                        let target = match key {
                            "left" | "down" => current - step,
                            "right" | "up" => current + step,
                            "pageup" => current - step * 10.0,
                            "pagedown" => current + step * 10.0,
                            "home" => min,
                            "end" => max,
                            _ => current,
                        };
                        if target != current {
                            update_for_keys(
                                thumb_kind,
                                clamp_value(target, min, max, step),
                                window,
                                cx,
                            );
                            window.prevent_default();
                        }
                    });
            }
            if disabled {
                el.a11y_disabled(true).into_any_element()
            } else {
                el.into_any_element()
            }
        };

        let start_focus_for_rail = start_focus.clone();
        let end_focus_for_rail = end_focus.clone();
        let start_el = thumb_el(Thumb::Start, start_fraction, start_focus);
        let end_el = thumb_el(Thumb::End, end_fraction, end_focus);

        let rail_color = colors.neutral_stroke_1;
        let fill_color = colors.compound_brand_background;
        let mut root = div()
            .id(ElementId::Name(format!("{}-range-slider-root", self.id).into()))
            .debug_selector(|| "range-slider".into())
            .role(Role::Group)
            .aria_label(
                self.aria_label
                    .clone()
                    .unwrap_or_else(|| SharedString::from("Range slider")),
            )
            .relative()
            .style_with(move |s| {
                if vertical {
                    s.size.width = Some(px(height).into());
                    s.size.height = Some(px(length).into());
                } else {
                    s.size.width = Some(gpui::relative(1.0).into());
                    s.size.height = Some(px(height).into());
                }
            });
        if !disabled {
            let start_focus_for_down = start_focus_for_rail.clone();
            let end_focus_for_down = end_focus_for_rail.clone();
            let bounds_for_down = bounds_for_drag.clone();
            let bounds_for_move = bounds_for_drag.clone();
            let state_for_move = state_for_move.clone();
            let state_for_up_out = state_for_up.clone();
            root = root
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    // 点击轨道:按位置选择最近拇指并开始拖动。
                    let bounds = bounds_for_down.get();
                    let fraction = if vertical {
                        let usable = bounds.size.height.as_f32() - thumb;
                        1.0 - (event.position.y.as_f32() - bounds.origin.y.as_f32()
                            - thumb / 2.0)
                            / usable.max(1.0)
                    } else {
                        let usable = bounds.size.width.as_f32() - thumb;
                        (event.position.x.as_f32() - bounds.origin.x.as_f32() - thumb / 2.0)
                            / usable.max(1.0)
                    };
                    let fraction = fraction.clamp(0.0, 1.0);
                    let nearest = if (fraction - start_fraction).abs()
                        <= (fraction - end_fraction).abs()
                    {
                        Thumb::Start
                    } else {
                        Thumb::End
                    };
                    state_for_down.borrow_mut().dragging = Some(nearest);
                    match nearest {
                        Thumb::Start => start_focus_for_down.focus(window, cx),
                        Thumb::End => end_focus_for_down.focus(window, cx),
                    }
                    let raw = min + fraction * (max - min);
                    let target = clamp_value(raw, min, max, step);
                    update_for_drag(nearest, target, window, cx);
                    window.prevent_default();
                })
                .on_mouse_move(move |event, window, cx| {
                    let Some(dragging) = state_for_move.borrow().dragging else {
                        return;
                    };
                    let bounds = bounds_for_move.get();
                    let fraction = if vertical {
                        let usable = bounds.size.height.as_f32() - thumb;
                        1.0 - (event.position.y.as_f32() - bounds.origin.y.as_f32()
                            - thumb / 2.0)
                            / usable.max(1.0)
                    } else {
                        let usable = bounds.size.width.as_f32() - thumb;
                        (event.position.x.as_f32() - bounds.origin.x.as_f32() - thumb / 2.0)
                            / usable.max(1.0)
                    };
                    let raw = min + fraction.clamp(0.0, 1.0) * (max - min);
                    let target = clamp_value(raw, min, max, step);
                    update(dragging, target, window, cx);
                })
                .on_mouse_up(MouseButton::Left, move |_, window, _cx| {
                    state_for_up.borrow_mut().dragging = None;
                    window.refresh();
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, _cx| {
                    state_for_up_out.borrow_mut().dragging = None;
                    window.refresh();
                });
        }
        if vertical {
            root = root
                .child(div().absolute().style_with(move |s| {
                    s.inset.top = Some(px(thumb / 2.0).into());
                    s.inset.bottom = Some(px(thumb / 2.0).into());
                    s.inset.left = Some(gpui::relative(0.5).into());
                    s.margin.left = Some(px(-(rail / 2.0)).into());
                    s.size.width = Some(px(rail).into());
                    s.background = Some(rail_color.hsla().into());
                    s.corner_radii = corners_refinement(rail / 2.0);
                }))
                .child(div().absolute().style_with(move |s| {
                    s.inset.bottom = Some(gpui::relative(start_fraction).into());
                    s.inset.top = Some(gpui::relative(1.0 - end_fraction).into());
                    s.inset.left = Some(gpui::relative(0.5).into());
                    s.margin.left = Some(px(-(rail / 2.0)).into());
                    s.size.width = Some(px(rail).into());
                    s.background = Some(fill_color.hsla().into());
                    s.corner_radii = corners_refinement(rail / 2.0);
                }))
                .child(start_el)
                .child(end_el);
        } else {
            root = root
                .child(div().absolute().style_with(move |s| {
                    s.inset.left = Some(px(thumb / 2.0).into());
                    s.inset.right = Some(px(thumb / 2.0).into());
                    s.inset.top = Some(gpui::relative(0.5).into());
                    s.margin.top = Some(px(-(rail / 2.0)).into());
                    s.size.height = Some(px(rail).into());
                    s.background = Some(rail_color.hsla().into());
                    s.corner_radii = corners_refinement(rail / 2.0);
                }))
                .child(div().absolute().style_with(move |s| {
                    s.inset.left = Some(gpui::relative(start_fraction).into());
                    s.inset.right = Some(gpui::relative(1.0 - end_fraction).into());
                    s.inset.top = Some(gpui::relative(0.5).into());
                    s.margin.top = Some(px(-(rail / 2.0)).into());
                    s.size.height = Some(px(rail).into());
                    s.background = Some(fill_color.hsla().into());
                    s.corner_radii = corners_refinement(rail / 2.0);
                }))
                .child(start_el)
                .child(end_el);
        }

        div()
            .on_children_prepainted(move |children, _, _| {
                if let Some(bounds) = children.first() {
                    bounds_for_drag.set(*bounds);
                }
            })
            .child(root)
            .into_any_element()
    }
}
