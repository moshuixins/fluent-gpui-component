//! Fluent 2 颜色选择器与色板选择器。
//!
//! `ColorPicker` 的行为(已提交颜色 / 预览色、hex 输入、HSLA 滑杆、受控
//! 开合)复用 gpui-base 的 [`ColorPickerState`](fluent_base::ColorPickerState);
//! 这里叠加 Fluent 触发器与弹出面板:
//!
//! - 触发器 24/32/40 的色块,圆角/圆形;
//! - 面板 12px 内边距:44px 预览色块 + hex 输入 + H/S/L/A 四条滑杆;
//! - `value` / `default_value`、`on_color_change`、`on_open_change`。
//!
//! `ColorSwatch` / `SwatchPicker` 是独立色板:大小 20/24/32、rounded/
//! circular/square,选中显示对比色 ✓,整组 `role=radiogroup`、每个色块
//! 都是可聚焦的 `radio`。

use fluent_base::{
    ActiveTheme, BaseInput, BaseSlider, ColorExt, ColorPickerEvent, ColorPickerState, InputBase,
    InputEditorStyle, SliderIndicator, SliderState, SliderThumb, SliderTrack, StyleBuilderExt,
    border_refinement, corners_refinement, gap_refinement, padding_refinement,
};
use gpui::{
    AnyElement, App, AppContext as _, ElementId, Entity, FocusHandle, Focusable as _, Hsla,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, Window, div, hsla,
    prelude::FluentBuilder as _, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::icon::{Icon, IconName};
use crate::popover::Popover;

type ChangeHandler = Rc<dyn Fn(Option<Hsla>, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type SwatchClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type SwatchSelectHandler = Rc<dyn Fn(Hsla, &mut Window, &mut App)>;

/// 触发器尺寸。对应 ColorPicker 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorPickerSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ColorPickerSize {
    fn px(self) -> f32 {
        match self {
            ColorPickerSize::Small => 24.0,
            ColorPickerSize::Medium => 32.0,
            ColorPickerSize::Large => 40.0,
        }
    }
}

/// 色块形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorSwatchShape {
    #[default]
    Rounded,
    Circular,
    Square,
}

/// 独立色板的尺寸。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorSwatchSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ColorSwatchSize {
    fn px(self) -> f32 {
        match self {
            ColorSwatchSize::Small => 20.0,
            ColorSwatchSize::Medium => 24.0,
            ColorSwatchSize::Large => 32.0,
        }
    }
}

fn default_color() -> Hsla {
    hsla(0.56, 0.83, 0.42, 1.0)
}

fn color_hex(color: Hsla) -> SharedString {
    let rgba = Rgba::from(color);
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02X}{:02X}{:02X}",
        channel(rgba.r),
        channel(rgba.g),
        channel(rgba.b)
    )
    .into()
}

fn contrast_glyph(color: Hsla) -> gpui::Hsla {
    if color.l > 0.55 {
        gpui::black()
    } else {
        gpui::white()
    }
}

fn shape_radius(theme: &fluent_tokens::Theme, shape: ColorSwatchShape, size: f32) -> f32 {
    match shape {
        ColorSwatchShape::Rounded => theme.radius(fluent_tokens::Radius::Medium),
        ColorSwatchShape::Circular => size / 2.0,
        ColorSwatchShape::Square => 0.0,
    }
}

fn swatch_box(
    theme: &fluent_tokens::Theme,
    color: Hsla,
    selected: bool,
    size: f32,
    shape: ColorSwatchShape,
    disabled: bool,
) -> gpui::Div {
    let c = &theme.colors;
    let radius = shape_radius(theme, shape, size);
    let border = if selected {
        c.compound_brand_stroke
    } else {
        c.neutral_stroke_accessible
    };
    let ring = c.neutral_background_1;
    let mut swatch = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            s.size.width = Some(px(size).into());
            s.size.height = Some(px(size).into());
            s.background = Some(color.into());
            s.corner_radii = corners_refinement(radius);
            s.border_widths = border_refinement(if selected { 2.0 } else { 1.0 });
            s.border_color = Some(border.hsla());
            if selected {
                s.box_shadow = Some(vec![gpui::BoxShadow {
                    color: ring.hsla(),
                    offset: gpui::point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(1.0),
                    inset: false,
                }]);
            }
            if disabled && !theme.is_high_contrast() {
                s.opacity = Some(0.5);
            }
        })
        .text_size(px((size * 0.55).max(10.0)))
        .line_height(gpui::relative(1.0))
        .text_color(contrast_glyph(color));
    if selected {
        swatch = swatch.child(
            Icon::new(IconName::Checkmark)
                .filled(true)
                .size((size * 0.55).max(10.0))
                .hsla(contrast_glyph(color)),
        );
    }
    swatch
}

/// Fluent 颜色选择器。
#[derive(IntoElement)]
pub struct ColorPicker {
    id: SharedString,
    value: Option<Hsla>,
    default_value: Hsla,
    disabled: bool,
    size: ColorPickerSize,
    shape: ColorSwatchShape,
    aria_label: Option<SharedString>,
    on_color_change: Option<ChangeHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl ColorPicker {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: default_color(),
            disabled: false,
            size: ColorPickerSize::Medium,
            shape: ColorSwatchShape::Rounded,
            aria_label: None,
            on_color_change: None,
            on_open_change: None,
        }
    }

    pub fn value(mut self, value: Hsla) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: Hsla) -> Self {
        self.default_value = value;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ColorPickerSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: ColorSwatchShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_color_change(
        mut self,
        handler: impl Fn(Option<Hsla>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_color_change = Some(Rc::new(handler));
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

struct PickerOwned {
    state: Entity<ColorPickerState>,
    change: Rc<RefCell<Option<ChangeHandler>>>,
    _observed: Subscription,
    _events: Subscription,
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let initial = self.value.unwrap_or(self.default_value);
        let owned = window.use_keyed_state(
            ElementId::Name(format!("{}-color-picker-owned", self.id).into()),
            cx,
            move |window, cx| {
                let state =
                    cx.new(|cx| ColorPickerState::new(window, cx).default_value(initial));
                let change: Rc<RefCell<Option<ChangeHandler>>> = Rc::new(RefCell::new(None));
                let handle = window.window_handle();
                let observe_handle = window.window_handle();
                let observed = cx.observe(&state, move |_, _, cx| {
                    observe_handle
                        .update(cx, |_, window, _| window.refresh())
                        .ok();
                });
                let events = {
                    let change = change.clone();
                    cx.subscribe(&state, move |_, _, event: &ColorPickerEvent, cx| {
                        let ColorPickerEvent::Change(value) = event;
                        let handler = change.borrow().clone();
                        if let Some(handler) = handler {
                            let value = *value;
                            handle
                                .update(cx, |_, window, cx| handler(value, window, cx))
                                .ok();
                        }
                    })
                };
                PickerOwned {
                    state,
                    change,
                    _observed: observed,
                    _events: events,
                }
            },
        );
        let (state, change_cell) = {
            let owned = owned.read(cx);
            (owned.state.clone(), owned.change.clone())
        };
        *change_cell.borrow_mut() = self.on_color_change.clone();

        // 受控值同步 + 首次默认值落到输入框/滑杆。
        let controlled = self.value;
        state.update(cx, |state, cx| {
            if let Some(value) = controlled
                && state.value() != Some(value)
            {
                state.set_value(value, window, cx);
            }
            state.sync_pending_value(window, cx);
        });

        let open = state.read(cx).is_open();
        let color = state.read(cx).displayed_color().unwrap_or(initial);
        let size = self.size.px();
        let shape = self.shape;
        let disabled = self.disabled;

        let trigger = div()
            .id(ElementId::Name(format!("{}-color-picker-trigger", self.id).into()))
            .debug_selector(|| "color-picker-trigger".into())
            .role(Role::Button)
            .aria_label(
                self.aria_label
                    .clone()
                    .unwrap_or_else(|| "Color picker".into()),
            )
            .flex()
            .items_center()
            .justify_center()
            .when(!disabled, |this| {
                let hover_ring = c.neutral_stroke_1_hover;
                this.cursor_pointer().hover(move |mut s| {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: hover_ring.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(2.0),
                        inset: false,
                    }]);
                    s
                })
            })
            .child(swatch_box(&theme, color, false, size, shape, disabled))
            .into_any_element();

        if disabled {
            return trigger;
        }

        let this_id = self.id.clone();
        let panel = {
            let state = state.clone();
            let panel_id = this_id.clone();
            move |window: &mut Window, cx: &mut App| {
                let c = &theme.colors;
                let color = state.read(cx).displayed_color().unwrap_or(initial);
                let hex_input = state.read(cx).hex_input().clone();
                hex_input.update(cx, |input, _| {
                    input.set_editor_style(InputEditorStyle {
                        foreground: c.neutral_foreground_1.hsla(),
                        muted_foreground: c.neutral_foreground_4.hsla(),
                        background: c.neutral_background_1.hsla(),
                        border: c.neutral_stroke_1.hsla(),
                        selection: c.text_selection(theme.is_high_contrast()).hsla(),
                        caret: c.neutral_foreground_1.hsla(),
                        ..Default::default()
                    });
                });
                let focused = hex_input.read(cx).focus_handle(cx).is_focused(window);
                let field = InputBase::new(ElementId::Name(
                    format!("{panel_id}-hex-input").into(),
                ))
                .semantic_owner(hex_input.entity_id())
                .focused(focused)
                .relative()
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.height = Some(px(32.0).into());
                    s.background = Some(c.neutral_background_1.hsla().into());
                    s.border_widths = border_refinement(1.0);
                    s.border_color = Some(c.neutral_stroke_1.hsla());
                    s.corner_radii = corners_refinement(theme.radius(fluent_tokens::Radius::Medium));
                    s.padding = padding_refinement(0.0, 8.0);
                })
                .child(div().flex_1().child(BaseInput::new(&hex_input)));

                let mut panel = div()
                    .id(ElementId::Name(format!("{panel_id}-color-panel").into()))
                    .debug_selector(|| "color-picker-panel".into())
                    .flex()
                    .flex_col()
                    .style_with(|s| {
                        s.gap = gap_refinement(12.0, 0.0);
                        s.size.width = Some(px(248.0).into());
                    });

                let mut header = div()
                    .flex()
                    .items_center()
                    .style_with(|s| s.gap = gap_refinement(12.0, 0.0));
                header = header.child(swatch_box(
                    &theme,
                    color,
                    false,
                    44.0,
                    shape,
                    false,
                ));
                let mut hex_column = div().flex_1().flex().flex_col().style_with(|s| {
                    s.gap = gap_refinement(4.0, 0.0);
                });
                hex_column = hex_column.child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(gpui::FontWeight::from(600.0))
                        .text_color(c.neutral_foreground_2.hsla())
                        .child("Hex"),
                );
                hex_column = hex_column.child(field);
                header = header.child(hex_column);
                panel = panel.child(header);

                let sliders = state.read(cx).sliders().clone();
                let components = [
                    ("H", sliders.hue().clone(), color.h),
                    ("S", sliders.saturation().clone(), color.s),
                    ("L", sliders.lightness().clone(), color.l),
                    ("A", sliders.alpha().clone(), color.a),
                ];
                for (index, (label, slider_state, value)) in components.into_iter().enumerate() {
                    let focus = window
                        .use_keyed_state(
                            ElementId::NamedChild(
                                std::sync::Arc::new(ElementId::Name(
                                    format!("{panel_id}-color-panel").into(),
                                )),
                                format!("slider-focus-{index}").into(),
                            ),
                            cx,
                            |_, cx| cx.focus_handle(),
                        )
                        .read(cx)
                        .clone()
                        .tab_stop(true);
                    panel = panel.child(component_slider(
                        &theme,
                        label,
                        &slider_state,
                        &focus,
                        value,
                        cx,
                    ));
                }
                panel.into_any_element()
            }
        };

        let state_for_open = state.clone();
        let on_open_change = self.on_open_change.clone();
        Popover::new(this_id.clone())
            .padding(12.0)
            .open(open)
            .on_open_change(move |is_open, window, cx| {
                state_for_open.update(cx, |state, cx| state.set_open(*is_open, cx));
                if let Some(handler) = on_open_change.as_ref() {
                    handler(*is_open, window, cx);
                }
                window.refresh();
            })
            .trigger(move |_, _, _| trigger)
            .content(move |window, cx| panel(window, cx))
            .into_any_element()
    }
}

fn component_slider(
    theme: &fluent_tokens::Theme,
    label: &'static str,
    state: &Entity<SliderState>,
    focus: &FocusHandle,
    value: f32,
    cx: &mut App,
) -> AnyElement {
    let c = &theme.colors;
    let percentage = state.read(cx).percentage().end.clamp(0.0, 1.0);
    let rail_color = c.neutral_stroke_1;
    let fill_color = match label {
        "H" => hsla(percentage, 0.8, 0.5, 1.0),
        _ => c.brand_background.hsla(),
    };
    let thumb_bg = c.neutral_background_1;
    let thumb_border = c.compound_brand_stroke;
    let thumb_size = 14.0;
    let row_height = 20.0;
    let rail_height = 4.0;
    let rail = div().absolute().style_with(move |s| {
        s.inset.left = Some(px(0.0).into());
        s.inset.right = Some(px(0.0).into());
        s.inset.top = Some(px((row_height - rail_height) / 2.0).into());
        s.size.height = Some(px(rail_height).into());
        s.background = Some(rail_color.hsla().into());
        s.corner_radii = corners_refinement(2.0);
    });
    let fill = div().absolute().style_with(move |s| {
        s.inset.left = Some(px(0.0).into());
        s.inset.top = Some(px((row_height - rail_height) / 2.0).into());
        s.size.height = Some(px(rail_height).into());
        s.size.width = Some(gpui::relative(percentage).into());
        s.background = Some(fill_color.into());
        s.corner_radii = corners_refinement(2.0);
    });
    let thumb = SliderThumb::new(state)
        .absolute()
        .style_with(move |s| {
            s.size.width = Some(px(thumb_size).into());
            s.size.height = Some(px(thumb_size).into());
            s.background = Some(thumb_bg.hsla().into());
            s.border_widths = border_refinement(1.0);
            s.border_color = Some(thumb_border.hsla());
            s.corner_radii = corners_refinement(thumb_size / 2.0);
            s.inset.left = Some(gpui::relative(percentage).into());
            s.inset.top = Some(px((row_height - thumb_size) / 2.0).into());
            s.margin.left = Some(px(-thumb_size / 2.0).into());
        });
    let indicator = SliderIndicator::new(state)
        .relative()
        .size_full()
        .child(rail)
        .child(fill)
        .child(thumb);
    let track = SliderTrack::new(state)
        .relative()
        .size_full()
        .child(indicator);
    let slider = BaseSlider::new(state)
        .track_focus(focus)
        .style_with(|s| {
            s.size.height = Some(px(row_height).into());
            s.flex_grow = Some(1.0);
        })
        .child(track);
    div()
        .flex()
        .items_center()
        .style_with(|s| s.gap = gap_refinement(8.0, 0.0))
        .font_family(theme.font_family)
        .text_size(px(12.0))
        .text_color(c.neutral_foreground_2.hsla())
        .child(div().style_with(|s| s.size.width = Some(px(12.0).into())).child(label))
        .child(slider)
        .child(
            div()
                .style_with(|s| s.size.width = Some(px(30.0).into()))
                .child(format!("{:.0}%", value * 100.0)),
        )
        .into_any_element()
}

/// 独立色块。
#[derive(IntoElement)]
pub struct ColorSwatch {
    id: SharedString,
    color: Hsla,
    selected: bool,
    disabled: bool,
    size: ColorSwatchSize,
    shape: ColorSwatchShape,
    aria_label: Option<SharedString>,
    on_click: Option<SwatchClickHandler>,
}

impl ColorSwatch {
    pub fn new(id: impl Into<SharedString>, color: Hsla) -> Self {
        Self {
            id: id.into(),
            color,
            selected: false,
            disabled: false,
            size: ColorSwatchSize::Medium,
            shape: ColorSwatchShape::Circular,
            aria_label: None,
            on_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ColorSwatchSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: ColorSwatchShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorSwatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size.px();
        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-swatch-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!self.disabled);
        let color = self.color;
        let on_click = self.on_click;
        let mut swatch = div()
            .id(ElementId::Name(format!("{}-swatch", self.id).into()))
            .debug_selector(|| "color-swatch".into())
            .role(Role::RadioButton)
            .aria_label(
                self.aria_label
                    .clone()
                    .unwrap_or_else(|| color_hex(color)),
            )
            .aria_selected(self.selected)
            .track_focus(&focus)
            .when(!self.disabled, |this| {
                this.cursor_pointer()
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = on_click.as_ref() {
                            handler(window, cx);
                        }
                    })
            })
            .child(swatch_box(
                &theme,
                color,
                self.selected,
                size,
                self.shape,
                self.disabled,
            ));
        swatch = swatch.on_mouse_down(gpui::MouseButton::Left, {
            let focus = focus.clone();
            move |_, window, cx| focus.focus(window, cx)
        });
        swatch
    }
}

/// 色板选择器。
#[derive(IntoElement)]
pub struct SwatchPicker {
    id: SharedString,
    colors: Vec<Hsla>,
    selected: Option<Hsla>,
    default_selected: Option<Hsla>,
    size: ColorSwatchSize,
    shape: ColorSwatchShape,
    aria_label: Option<SharedString>,
    on_select: Option<SwatchSelectHandler>,
}

impl SwatchPicker {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            colors: Vec::new(),
            selected: None,
            default_selected: None,
            size: ColorSwatchSize::Medium,
            shape: ColorSwatchShape::Circular,
            aria_label: None,
            on_select: None,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.colors.push(color);
        self
    }

    pub fn colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.colors.extend(colors);
        self
    }

    pub fn selected(mut self, color: Hsla) -> Self {
        self.selected = Some(color);
        self
    }

    pub fn default_selected(mut self, color: Hsla) -> Self {
        self.default_selected = Some(color);
        self
    }

    pub fn size(mut self, size: ColorSwatchSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: ColorSwatchShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(Hsla, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SwatchPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let selected_cell = window
            .use_keyed_state(
                ElementId::Name(format!("{}-swatch-picker-selected", self.id).into()),
                cx,
                move |_, _| Rc::new(Cell::new(self.default_selected)),
            )
            .read(cx)
            .clone();
        let selected = self.selected.or_else(|| selected_cell.get());
        let size = self.size.px();
        let shape = self.shape;

        let mut root = div()
            .id(ElementId::Name(format!("{}-swatch-picker", self.id).into()))
            .role(Role::RadioGroup)
            .when_some(self.aria_label.clone(), |this, label| this.aria_label(label))
            .flex()
            .flex_wrap()
            .style_with(|s| s.gap = gap_refinement(8.0, 0.0));

        for (index, color) in self.colors.iter().copied().enumerate() {
            let focus = window
                .use_keyed_state(
                    ElementId::NamedChild(
                        std::sync::Arc::new(ElementId::Name(
                            format!("{}-swatch-picker", self.id).into(),
                        )),
                        format!("focus-{index}").into(),
                    ),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
                .tab_stop(true);
            let is_selected = selected == Some(color);
            let selected_cell = selected_cell.clone();
            let on_select = self.on_select.clone();
            let focus_for_press = focus.clone();
            root = root.child(
                div()
                    .id(ElementId::NamedChild(
                        std::sync::Arc::new(ElementId::Name(
                            format!("{}-swatch-picker", self.id).into(),
                        )),
                        format!("swatch-{index}").into(),
                    ))
                    .debug_selector(|| "swatch-picker-item".into())
                    .role(Role::RadioButton)
                    .aria_label(color_hex(color))
                    .aria_selected(is_selected)
                    .cursor_pointer()
                    .track_focus(&focus)
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        focus_for_press.focus(window, cx);
                    })
                    .on_click(move |_, window, cx| {
                        selected_cell.set(Some(color));
                        if let Some(handler) = on_select.as_ref() {
                            handler(color, window, cx);
                        }
                        window.refresh();
                    })
                    .child(swatch_box(
                        &theme, color, is_selected, size, shape, false,
                    )),
            );
        }

        root
    }
}
