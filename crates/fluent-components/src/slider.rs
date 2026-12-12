//! Fluent 2 滑块。
//!
//! 行为来自 `gpui-base` 的 [`BaseSlider`](fluent_base::BaseSlider)(拖动、键盘、
//! 无障碍数值语义),这里只叠加 Fluent 的轨道与拇指:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `size` | small(轨道 2 / 拇指 16 / 高 24)/ medium(4 / 20 / 32) |
//! | `vertical` | 纵向滑块(默认高度 200,可用 `length` 覆盖) |
//! | `min` / `max` / `step` | 默认 0 / 100 / 1 |
//! | `value` / `default_value` | 受控 / 非受控 |
//! | `on_change` / `on_release` | 拖动中 / 松手或键盘步进 |
//!
//! 轨道未填充部分 `NeutralStroke1`,填充部分 `CompoundBrandBackground`;
//! 拇指是白底 + 1px `CompoundBrandStroke` 圆环,hover 加深,聚焦时外圈 2px
//! 焦点色。滑块状态(`SliderState`)按 id 缓存在组件内部,调用方无需持有。

use fluent_base::{
    ActiveTheme, BaseSlider, ColorExt, SliderEvent, SliderIndicator, SliderState, SliderThumb,
    SliderTrack, SliderValue, StyleBuilderExt, corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    App, AppContext as _, Axis, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SliderSize {
    Small,
    #[default]
    Medium,
}

impl SliderSize {
    pub(crate) fn rail(self) -> f32 {
        match self {
            SliderSize::Small => 2.0,
            SliderSize::Medium => 4.0,
        }
    }

    pub(crate) fn thumb(self) -> f32 {
        match self {
            SliderSize::Small => 16.0,
            SliderSize::Medium => 20.0,
        }
    }

    pub(crate) fn height(self) -> f32 {
        match self {
            SliderSize::Small => 24.0,
            SliderSize::Medium => 32.0,
        }
    }
}

type ValueHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

struct SliderOwned {
    state: Entity<SliderState>,
    change: Rc<RefCell<Option<ValueHandler>>>,
    release: Rc<RefCell<Option<ValueHandler>>>,
    _subscribed: Subscription,
}

/// Fluent 滑块。
#[derive(IntoElement)]
pub struct Slider {
    id: SharedString,
    size: SliderSize,
    vertical: bool,
    /// 纵向时的长度;横向忽略(宽度撑满)。
    length: f32,
    min: f32,
    max: f32,
    step: f32,
    value: Option<f32>,
    default_value: f32,
    disabled: bool,
    aria_label: Option<SharedString>,
    on_change: Option<ValueHandler>,
    on_release: Option<ValueHandler>,
}

impl Slider {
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
            default_value: 0.0,
            disabled: false,
            aria_label: None,
            on_change: None,
            on_release: None,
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
        self.step = step;
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: f32) -> Self {
        self.default_value = value;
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

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn on_release(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_release = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let min = self.min;
        let max = self.max.max(min + f32::EPSILON);
        let step = self.step.max(f32::EPSILON);
        let default_value = self.default_value.clamp(min, max);
        let vertical = self.vertical;

        let owned = window.use_keyed_state(
            ElementId::Name(format!("{}-slider-owned", self.id).into()),
            cx,
            move |window, cx| {
                let state = cx.new(|_| {
                    SliderState::new()
                        .min(min)
                        .max(max)
                        .step(step)
                        .default_value(default_value)
                });
                let change: Rc<RefCell<Option<ValueHandler>>> = Rc::new(RefCell::new(None));
                let release: Rc<RefCell<Option<ValueHandler>>> = Rc::new(RefCell::new(None));
                let handle = window.window_handle();
                let subscribed = {
                    let change = change.clone();
                    let release = release.clone();
                    cx.subscribe(&state, move |_, _, event: &SliderEvent, cx| {
                        let (cell, value) = match event {
                            SliderEvent::Change(value) => (&change, value.end()),
                            SliderEvent::Release(value) => (&release, value.end()),
                        };
                        let handler = cell.borrow().clone();
                        if let Some(handler) = handler {
                            handle
                                .update(cx, |_, window, cx| handler(value, window, cx))
                                .ok();
                        }
                    })
                };
                SliderOwned {
                    state,
                    change,
                    release,
                    _subscribed: subscribed,
                }
            },
        );
        let (state, change_cell, release_cell) = {
            let owned = owned.read(cx);
            (
                owned.state.clone(),
                owned.change.clone(),
                owned.release.clone(),
            )
        };
        *change_cell.borrow_mut() = self.on_change.clone();
        *release_cell.borrow_mut() = self.on_release.clone();

        // 受控值、范围变化只在真的不同的时候写回,避免每帧 notify。
        {
            let (old_min, old_max, old_step, old_value) = {
                let state = state.read(cx);
                (
                    state.min_value(),
                    state.max_value(),
                    state.step_value(),
                    state.value().end(),
                )
            };
            if (old_max - max).abs() > f32::EPSILON {
                state.update(cx, |state, cx| state.set_max(max, window, cx));
            }
            if (old_min - min).abs() > f32::EPSILON {
                state.update(cx, |state, cx| state.set_min(min, window, cx));
            }
            if (old_step - step).abs() > f32::EPSILON {
                state.update(cx, |state, cx| state.set_step(step, window, cx));
            }
            if let Some(value) = self.value {
                let value = value.clamp(min, max);
                if (old_value - value).abs() > f32::EPSILON {
                    state.update(cx, |state, cx| {
                        state.set_value(SliderValue::Single(value), window, cx)
                    });
                }
            }
        }

        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-slider-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!self.disabled);
        let focused = focus.is_focused(window);
        let percentage = state.read(cx).percentage();
        let end = percentage.end.clamp(0.0, 1.0);

        let rail_size = self.size.rail();
        let thumb_size = self.size.thumb();
        let root_h = self.size.height();
        let rail_color = if self.disabled {
            c.neutral_stroke_disabled
        } else {
            c.neutral_stroke_1
        };
        let fill_color = if self.disabled {
            c.neutral_stroke_disabled
        } else {
            c.compound_brand_background
        };
        let thumb_bg = if self.disabled {
            c.neutral_background_disabled
        } else {
            c.neutral_background_1
        };
        let thumb_border = if self.disabled {
            c.neutral_stroke_disabled
        } else {
            c.compound_brand_stroke
        };
        let thumb_border_hover = c.compound_brand_stroke_hover;
        let focus_color = c.stroke_focus_2;
        let shadow_ambient = c.shadow_ambient;
        let shadow_key = c.shadow_key;
        let axis = if vertical {
            Axis::Vertical
        } else {
            Axis::Horizontal
        };
        let rail_radius = theme.radius(Radius::Circular);
        let length = self.length;

        let rail = div().absolute().style_with(move |s| {
            s.background = Some(rail_color.hsla().into());
            s.corner_radii = corners_refinement(rail_radius);
            if vertical {
                s.inset.top = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
                s.inset.left = Some(px((root_h - rail_size) / 2.0).into());
                s.size.width = Some(px(rail_size).into());
            } else {
                s.inset.left = Some(px(0.0).into());
                s.inset.right = Some(px(0.0).into());
                s.inset.top = Some(px((root_h - rail_size) / 2.0).into());
                s.size.height = Some(px(rail_size).into());
            }
        });

        let fill = div().absolute().style_with(move |s| {
            s.background = Some(fill_color.hsla().into());
            s.corner_radii = corners_refinement(rail_radius);
            if vertical {
                s.inset.bottom = Some(px(0.0).into());
                s.inset.left = Some(px((root_h - rail_size) / 2.0).into());
                s.size.width = Some(px(rail_size).into());
                s.size.height = Some(gpui::relative(end).into());
            } else {
                s.inset.left = Some(px(0.0).into());
                s.inset.top = Some(px((root_h - rail_size) / 2.0).into());
                s.size.height = Some(px(rail_size).into());
                s.size.width = Some(gpui::relative(end).into());
            }
        });

        let mut thumb = SliderThumb::new(&state)
            .axis(axis)
            .disabled(self.disabled)
            .absolute()
            .style_with(move |s| {
                s.size.width = Some(px(thumb_size).into());
                s.size.height = Some(px(thumb_size).into());
                s.background = Some(thumb_bg.hsla().into());
                s.corner_radii = corners_refinement(theme.radius(Radius::Circular));
                s.border_widths = fluent_base::border_refinement(1.0);
                s.border_color = Some(thumb_border.hsla());
                s.box_shadow = Some(vec![
                    gpui::BoxShadow {
                        color: shadow_ambient.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(2.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                    gpui::BoxShadow {
                        color: shadow_key.hsla(),
                        offset: gpui::point(px(0.0), px(1.0)),
                        blur_radius: px(2.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                ]);
                if focused {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(2.0),
                        inset: false,
                    }]);
                }
                if vertical {
                    s.inset.bottom = Some(gpui::relative(end).into());
                    s.inset.left = Some(px((root_h - thumb_size) / 2.0).into());
                    s.margin.bottom = Some(px(-thumb_size / 2.0).into());
                } else {
                    s.inset.left = Some(gpui::relative(end).into());
                    s.inset.top = Some(px((root_h - thumb_size) / 2.0).into());
                    s.margin.left = Some(px(-thumb_size / 2.0).into());
                }
            });
        if !self.disabled {
            thumb = thumb.hover(move |mut s| {
                s.border_color = Some(thumb_border_hover.hsla());
                s
            });
        }

        let indicator = SliderIndicator::new(&state)
            .relative()
            .size_full()
            .child(rail)
            .child(fill)
            .child(thumb);
        let track = SliderTrack::new(&state)
            .axis(axis)
            .disabled(self.disabled)
            .debug_selector(|| "slider-track".into())
            .relative()
            .size_full()
            .child(indicator);

        let mut root = BaseSlider::new(&state)
            .axis(axis)
            .disabled(self.disabled)
            .track_focus(&focus)
            .when_some(self.aria_label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .style_with(move |s| {
                if vertical {
                    s.size.width = Some(px(root_h).into());
                    s.size.height = Some(px(length).into());
                    s.padding = padding_refinement(thumb_size / 2.0, 0.0);
                } else {
                    s.size.width = Some(gpui::relative(1.0).into());
                    s.size.height = Some(px(root_h).into());
                    s.padding = padding_refinement(0.0, thumb_size / 2.0);
                }
            })
            .child(track);
        if self.disabled && !theme.is_high_contrast() {
            root = root.opacity(0.6);
        }

        root
    }
}
