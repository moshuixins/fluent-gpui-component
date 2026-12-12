//! Checkbox / Switch / Radio 的 Fluent 视觉。
//!
//! 交互行为全部来自 `gpui-base`(状态机、role、禁用、键盘、焦点),这里只决定
//! 形状与颜色,公开属性按 Fluent UI 2 文档:
//!
//! - `checked`:`false` / `true` / `mixed`(半选);
//! - `labelPosition`:`after`(默认)/ `before`。

use fluent_base::{
    ActiveTheme, BaseCheckbox, BaseCheckboxIndicator, BaseRadio, BaseSwitch, CheckboxState,
    ColorExt, StyleBuilderExt, SwitchThumb, SwitchTrack, border_refinement, corners_refinement,
    padding_refinement,
};
use fluent_tokens::{Color, Duration, Radius, TextRole, Theme};
use crate::icon::{Icon, IconName};
use std::cell::Cell;
use std::rc::Rc;
use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, Entity, FontWeight, InteractiveElement,
    IntoElement, MouseButton, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

/// Fluent 的 `checked` 三态。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Checked {
    #[default]
    Unchecked,
    Checked,
    /// Fluent 的 `checked="mixed"`:部分选中。
    Mixed,
}

impl Checked {
    pub fn is_checked(self) -> bool {
        matches!(self, Checked::Checked | Checked::Mixed)
    }

    fn to_state(self) -> CheckboxState {
        match self {
            Checked::Unchecked => CheckboxState::Unchecked,
            Checked::Checked => CheckboxState::Checked,
            Checked::Mixed => CheckboxState::Indeterminate,
        }
    }

    fn from_state(state: CheckboxState) -> Self {
        match state {
            CheckboxState::Checked => Checked::Checked,
            CheckboxState::Unchecked => Checked::Unchecked,
            CheckboxState::Indeterminate => Checked::Mixed,
        }
    }
}

impl From<bool> for Checked {
    fn from(checked: bool) -> Self {
        if checked {
            Checked::Checked
        } else {
            Checked::Unchecked
        }
    }
}

/// Checkbox 的标签位置。对应 Fluent Checkbox 的 `labelPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LabelPosition {
    #[default]
    After,
    Before,
}

/// Switch 的标签位置。对应 Fluent Switch 的 `labelPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SwitchLabelPosition {
    /// 标签在轨道上方。
    Above,
    #[default]
    After,
    Before,
}

/// Radio 的标签位置。对应 Fluent Radio 的 `labelPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RadioLabelPosition {
    #[default]
    After,
    /// 标签在圆点下方。
    Below,
}

/// 内部统一的四向布局。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LabelLayout {
    Above,
    After,
    Before,
    Below,
}

impl From<LabelPosition> for LabelLayout {
    fn from(value: LabelPosition) -> Self {
        match value {
            LabelPosition::After => LabelLayout::After,
            LabelPosition::Before => LabelLayout::Before,
        }
    }
}

impl From<SwitchLabelPosition> for LabelLayout {
    fn from(value: SwitchLabelPosition) -> Self {
        match value {
            SwitchLabelPosition::Above => LabelLayout::Above,
            SwitchLabelPosition::After => LabelLayout::After,
            SwitchLabelPosition::Before => LabelLayout::Before,
        }
    }
}

impl From<RadioLabelPosition> for LabelLayout {
    fn from(value: RadioLabelPosition) -> Self {
        match value {
            RadioLabelPosition::After => LabelLayout::After,
            RadioLabelPosition::Below => LabelLayout::Below,
        }
    }
}

type ChangeHandler = Box<dyn Fn(bool, &mut App) + 'static>;
type CheckedHandler = Box<dyn Fn(Checked, &mut App) + 'static>;

fn label_element(
    label: Option<SharedString>,
    color: fluent_tokens::Color,
    theme: &Theme,
    role: TextRole,
) -> Option<AnyElement> {
    let label = label?;
    let style = role.style();
    Some(
        div()
            .font_family(theme.font_family)
            .text_size(px(style.size()))
            .line_height(px(style.line_height()))
            .font_weight(FontWeight::from(style.weight.value() as f32))
            .text_color(color.hsla())
            .child(label)
            .into_any_element(),
    )
}

type PressedCell = Entity<Rc<Cell<bool>>>;

/// 每个控件实例的按下状态。gpui 的 `group_active` 只对实现
/// StatefulInteractiveElement 的元素可用,Div 不行;所以这里用 keyed state
/// 自己记录 mouse down/up,再 `window.refresh()` 触发重绘。
fn pressed_cell(window: &mut Window, cx: &mut App, id: ElementId) -> PressedCell {
    window.use_keyed_state(
        ElementId::NamedChild(std::sync::Arc::new(id), "pressed".into()),
        cx,
        |_, _| Rc::new(Cell::new(false)),
    )
}

fn bind_pressed<E: StatefulInteractiveElement>(el: E, cell: PressedCell) -> E {
    let down = cell.clone();
    let up = cell.clone();
    let out = cell;
    el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
        down.update(cx, |pressed, _| pressed.set(true));
        window.refresh();
    })
    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
        up.update(cx, |pressed, _| pressed.set(false));
        window.refresh();
    })
    .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
        out.update(cx, |pressed, _| pressed.set(false));
        window.refresh();
    })
}

/// 按 labelPosition 组装"控件 + 标签"。
///
/// 对齐 React v9:indicator/track 四周 8px 外边距;after/before 时 label 上下
/// 左右 8px 内边距,靠控件一侧再收 4px,并用 `(控件高 - 行高) / 2` 的负外边距
/// 抵消高度差(得到 32px / switch 36px 的整行);above/below 时改为纵向堆叠,
/// 标签上下 4px。
fn compose(
    control: AnyElement,
    control_height: f32,
    label: Option<SharedString>,
    layout: LabelLayout,
    role: TextRole,
    theme: &Theme,
    color: fluent_tokens::Color,
) -> AnyElement {
    let text = label_element(label, color, theme, role);
    let line_height = role.style().line_height();
    let nudge = (control_height - line_height) / 2.0;

    let control_wrap = move |control: AnyElement| {
        div()
            .style_with(move |s| {
                s.margin.left = Some(px(8.0).into());
                s.margin.right = Some(px(8.0).into());
                s.margin.top = Some(px(8.0).into());
                s.margin.bottom = Some(px(8.0).into());
            })
            .child(control)
    };

    let side_label = move |text: AnyElement, layout: LabelLayout| {
        div()
            .style_with(move |s| {
                s.padding = padding_refinement(8.0, 8.0);
                match layout {
                    LabelLayout::Before => s.padding.right = Some(px(4.0).into()),
                    _ => s.padding.left = Some(px(4.0).into()),
                }
                s.margin.top = Some(px(nudge).into());
                s.margin.bottom = Some(px(nudge).into());
            })
            .child(text)
    };

    match (layout, text) {
        (LabelLayout::Above, Some(text)) => div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .style_with(|s| {
                        s.padding.top = Some(px(4.0).into());
                        s.padding.bottom = Some(px(4.0).into());
                        s.padding.left = Some(px(8.0).into());
                        s.padding.right = Some(px(8.0).into());
                    })
                    .child(text),
            )
            .child(control_wrap(control))
            .into_any_element(),
        (LabelLayout::Below, Some(text)) => div()
            .flex()
            .flex_col()
            .items_center()
            .child(control_wrap(control))
            .child(
                div()
                    .style_with(|s| s.padding.top = Some(px(4.0).into()))
                    .text_center()
                    .child(text),
            )
            .into_any_element(),
        (LabelLayout::Before, Some(text)) => div()
            .flex()
            .flex_row()
            .items_center()
            .child(side_label(text, LabelLayout::Before))
            .child(control_wrap(control))
            .into_any_element(),
        (_, Some(text)) => div()
            .flex()
            .flex_row()
            .items_center()
            .child(control_wrap(control))
            .child(side_label(text, LabelLayout::After))
            .into_any_element(),
        (_, None) => div().flex().flex_row().child(control_wrap(control)).into_any_element(),
    }
}

// ---------------------------------------------------------------------------
// Checkbox
// ---------------------------------------------------------------------------

/// Checkbox 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CheckboxSize {
    /// indicator 16×16(默认)。
    #[default]
    Medium,
    /// indicator 20×20。
    Large,
}

impl CheckboxSize {
    const fn indicator(self) -> f32 {
        match self {
            CheckboxSize::Medium => 16.0,
            CheckboxSize::Large => 20.0,
        }
    }
}

/// Checkbox 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CheckboxShape {
    /// 2px 圆角(默认)。
    #[default]
    Square,
    /// 全圆。
    Circular,
}

/// Fluent 复选框。
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: Checked,
    disabled: bool,
    label: Option<SharedString>,
    label_position: LabelPosition,
    size: CheckboxSize,
    shape: CheckboxShape,
    on_change: Option<CheckedHandler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: Checked::Unchecked,
            disabled: false,
            label: None,
            label_position: LabelPosition::After,
            size: CheckboxSize::Medium,
            shape: CheckboxShape::Square,
            on_change: None,
        }
    }

    /// `checked`:接受 `bool` 或 [`Checked::Mixed`]。
    pub fn checked(mut self, checked: impl Into<Checked>) -> Self {
        self.checked = checked.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `labelPosition`:标签在控件之前还是之后。
    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// `size`:indicator 16 或 20px。
    pub fn size(mut self, size: CheckboxSize) -> Self {
        self.size = size;
        self
    }

    /// `shape`:方形或圆形。
    pub fn shape(mut self, shape: CheckboxShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(Checked, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;
        let pressed_state = pressed_cell(window, cx, self.id.clone());
        let pressed = !disabled && pressed_state.read(cx).get();

        // Fluent 的三种状态配色:
        // checked  — 品牌色填充 + 反色勾;
        // mixed    — **透明底** + 品牌色边框 + 品牌色减号;
        // unchecked— 浅底 + 可访问描边。
        let c = &theme.colors;
        let (box_bg, box_border, mark) = if disabled {
            (
                c.neutral_background_disabled,
                c.neutral_stroke_disabled,
                c.neutral_foreground_disabled,
            )
        } else if checked == Checked::Mixed {
            (
                Color::TRANSPARENT,
                c.compound_brand_stroke,
                c.compound_brand_foreground_1,
            )
        } else if checked == Checked::Checked {
            (
                c.compound_brand_background,
                c.compound_brand_background,
                c.neutral_foreground_on_brand,
            )
        } else {
            (
                c.neutral_background_1,
                c.neutral_stroke_accessible,
                Color::TRANSPARENT,
            )
        };
        // hover / pressed 用对应 token,disabled 时保持基础态。
        let (hover_bg, hover_border, hover_mark) = if disabled {
            (box_bg, box_border, mark)
        } else if checked == Checked::Mixed {
            (
                Color::TRANSPARENT,
                c.compound_brand_stroke_hover,
                c.compound_brand_foreground_1_hover,
            )
        } else if checked == Checked::Checked {
            (
                c.compound_brand_background_hover,
                c.compound_brand_background_hover,
                c.neutral_foreground_on_brand,
            )
        } else {
            (
                c.neutral_background_1_hover,
                c.neutral_stroke_accessible_hover,
                Color::TRANSPARENT,
            )
        };
        let (press_bg, press_border, press_mark) = if disabled {
            (box_bg, box_border, mark)
        } else if checked == Checked::Mixed {
            (
                Color::TRANSPARENT,
                c.compound_brand_stroke_pressed,
                c.compound_brand_foreground_1_pressed,
            )
        } else if checked == Checked::Checked {
            (
                c.compound_brand_background_pressed,
                c.compound_brand_background_pressed,
                c.neutral_foreground_on_brand,
            )
        } else {
            (
                c.neutral_background_1_pressed,
                c.neutral_stroke_accessible_pressed,
                Color::TRANSPARENT,
            )
        };

        let size = self.size.indicator();
        let radius = match self.shape {
            CheckboxShape::Square => theme.radius(Radius::Small),
            CheckboxShape::Circular => theme.radius(Radius::Circular),
        };
        let handler = self.on_change;
        let label = self.label.clone();
        let layout = LabelLayout::from(self.label_position);
        let state = checked.to_state();
        let group: SharedString = format!("{:?}-checkbox", self.id).into();

        // 勾与减号都是品牌前景色;mixed 用减号 —— 这是 Fluent 的半选表达。
        let symbol = match checked {
            Checked::Checked => Some(IconName::Checkmark),
            Checked::Mixed => Some(IconName::Subtract),
            Checked::Unchecked => None,
        };

        // 外框自己画(这样 hover/pressed 能改边框和底色),
        // gpui-base 的 indicator 只保留状态语义与勾内容。
        let (state_bg, state_border, state_mark) = if pressed {
            (press_bg, press_border, press_mark)
        } else {
            (box_bg, box_border, mark)
        };
        let hover_group = group.clone();
        let mut indicator = div().relative();
        if !pressed && !disabled {
            indicator = indicator.group_hover(hover_group, move |mut s| {
                s.background = Some(hover_bg.hsla().into());
                s.border_color = Some(hover_border.hsla());
                s.text.color = Some(hover_mark.hsla());
                s
            });
        }
        let indicator = indicator
            .style_with(move |s| {
                s.background = Some(state_bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(state_border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(px(size).into());
                s.size.height = Some(px(size).into());
                s.text.color = Some(state_mark.hsla());
            })
            .child(
                BaseCheckboxIndicator::new()
                    .state(state)
                    .disabled(disabled)
                    .size_full()
                    .style_with(|s| {
                        s.background = Some(gpui::transparent_black().into());
                        s.border_widths = border_refinement(0.0);
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size_full()
                            .when_some(symbol, |this, icon| {
                                this.child(
                                    Icon::new(icon)
                                        .filled(true)
                                        .size(size * 0.75)
                                        .color(state_mark),
                                )
                            }),
                    ),
            );

        let control = bind_pressed(BaseCheckbox::new(self.id).state(state).disabled(disabled), pressed_state)
            .group(group)
            .when_some(label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .when_some(handler, |this, handler| {
                this.on_change(move |next, _, _, cx| handler(Checked::from_state(next), cx))
            })
            .flex()
            .flex_row()
            .items_center()
            .child(indicator)
            .into_any_element();

        // Fluent 的复选框标签随状态变深浅:未选中 foreground3,选中或半选 foreground1。
        let label_color = if disabled {
            theme.colors.neutral_foreground_disabled
        } else if checked.is_checked() {
            theme.colors.neutral_foreground_1
        } else {
            theme.colors.neutral_foreground_3
        };
        compose(control, size, label, layout, TextRole::Body1, &theme, label_color)
    }
}

// ---------------------------------------------------------------------------
// Switch
// ---------------------------------------------------------------------------

/// Switch 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SwitchSize {
    /// 32×16 轨道。
    Small,
    /// 40×20 轨道(默认)。
    #[default]
    Medium,
}

impl SwitchSize {
    const fn track(self) -> (f32, f32) {
        match self {
            SwitchSize::Small => (32.0, 16.0),
            SwitchSize::Medium => (40.0, 20.0),
        }
    }

    const fn label_role(self) -> TextRole {
        match self {
            SwitchSize::Small => TextRole::Caption1,
            SwitchSize::Medium => TextRole::Body1,
        }
    }
}

/// Fluent 开关。
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    label_position: SwitchLabelPosition,
    size: SwitchSize,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            label: None,
            label_position: SwitchLabelPosition::After,
            size: SwitchSize::Medium,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `labelPosition`:above / after(默认)/ before。
    pub fn label_position(mut self, position: SwitchLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// `size`:small / medium(默认)。
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;
        let pressed_state = pressed_cell(window, cx, self.id.clone());
        let pressed = !disabled && pressed_state.read(cx).get();
        let c = &theme.colors;

        // Fluent 的开关:未选中是 1px 描边的透明胶囊(thumb 也是描边色),
        // 选中才是品牌填充 + 反色 thumb;disabled 有单独的底色/描边。
        let (track_bg, track_border, thumb_color) = if disabled {
            if checked {
                (
                    c.neutral_background_disabled,
                    Color::TRANSPARENT,
                    c.neutral_foreground_disabled,
                )
            } else {
                (
                    Color::TRANSPARENT,
                    c.neutral_stroke_disabled,
                    c.neutral_foreground_disabled,
                )
            }
        } else if checked {
            (
                c.compound_brand_background,
                Color::TRANSPARENT,
                c.neutral_foreground_inverted,
            )
        } else {
            (
                Color::TRANSPARENT,
                c.neutral_stroke_accessible,
                c.neutral_stroke_accessible,
            )
        };
        let (hover_bg, hover_border, hover_thumb) = if disabled {
            (track_bg, track_border, thumb_color)
        } else if checked {
            (
                c.compound_brand_background_hover,
                Color::TRANSPARENT,
                c.neutral_foreground_inverted,
            )
        } else {
            (
                Color::TRANSPARENT,
                c.neutral_stroke_accessible_hover,
                c.neutral_stroke_accessible_hover,
            )
        };
        let (press_bg, press_border, press_thumb) = if disabled {
            (track_bg, track_border, thumb_color)
        } else if checked {
            (
                c.compound_brand_background_pressed,
                Color::TRANSPARENT,
                c.neutral_foreground_inverted,
            )
        } else {
            (
                Color::TRANSPARENT,
                c.neutral_stroke_accessible_pressed,
                c.neutral_stroke_accessible_pressed,
            )
        };
        let (state_bg, state_border, state_thumb) = if pressed {
            (press_bg, press_border, press_thumb)
        } else {
            (track_bg, track_border, thumb_color)
        };

        // Fluent:medium 轨道 40×20、small 32×16;thumb = 轨道高 - 2,两侧各留 1px。
        let (track_w, track_h) = self.size.track();
        let thumb_size = track_h - 2.0;
        let inset = 1.0;
        let travel = track_w - thumb_size - inset * 2.0;
        let radius = theme.radius(Radius::Circular);
        let handler = self.on_change;
        let label = self.label.clone();
        let layout = LabelLayout::from(self.label_position);
        let label_role = self.size.label_role();
        let group: SharedString = format!("{:?}-switch", self.id).into();
        let thumb_id = gpui::ElementId::NamedChild(
            std::sync::Arc::new(self.id.clone()),
            "thumb".into(),
        );

        // thumb 用 spring 定位:target 随 checked 变化,spring 保留当前位置/速度,
        // 因此切换是一次 200ms 的平滑滑动(对应 Fluent 的
        // `transition: transform 200ms curveEasyEase`)。
        let mut thumb_el = div().absolute().style_with(move |s| {
            s.inset.top = Some(px(inset).into());
            s.size.width = Some(px(thumb_size).into());
            s.size.height = Some(px(thumb_size).into());
            s.corner_radii = corners_refinement(radius);
            s.background = Some(state_thumb.hsla().into());
        });
        if !pressed && !disabled {
            thumb_el = thumb_el.group_hover(group.clone(), move |mut s| {
                s.background = Some(hover_thumb.hsla().into());
                s
            });
        }
        let thumb_el = thumb_el
            .with_spring(
                thumb_id,
                gpui::SpringAnimation::new(fluent_base::spring(Duration::Normal))
                    .to(if checked { 1.0 } else { 0.0 }),
                move |el, progress| {
                    el.style_with(move |s| {
                        s.inset.left = Some(px(inset + progress * travel).into());
                    })
                },
            )
            .child(
                SwitchThumb::new(checked)
                    .disabled(disabled)
                    .size_full()
                    .style_with(|s| {
                        s.background = Some(gpui::transparent_black().into());
                    }),
            );

        let mut indicator = SwitchTrack::new(self.id.clone())
            .checked(checked)
            .disabled(disabled);
        if !pressed && !disabled {
            indicator = indicator.group_hover(group.clone(), move |mut s| {
                s.background = Some(hover_bg.hsla().into());
                s.border_color = Some(hover_border.hsla());
                s
            });
        }
        let indicator = indicator
            .style_with(move |s| {
                s.background = Some(state_bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(state_border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(px(track_w).into());
                s.size.height = Some(px(track_h).into());
            })
            .child(thumb_el);

        let control = bind_pressed(
            BaseSwitch::new(self.id).checked(checked).disabled(disabled),
            pressed_state,
        )
            .group(group)
            .when_some(label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .when_some(handler, |this, handler| {
                this.on_change(move |next, _, _, cx| handler(next, cx))
            })
            .flex()
            .flex_row()
            .items_center()
            .child(indicator)
            .into_any_element();

        // 与 Checkbox 一致:未选中标签用 foreground3,选中用 foreground1。
        let label_color = if disabled {
            theme.colors.neutral_foreground_disabled
        } else if checked {
            theme.colors.neutral_foreground_1
        } else {
            theme.colors.neutral_foreground_3
        };
        compose(control, track_h, label, layout, label_role, &theme, label_color)
    }
}

// ---------------------------------------------------------------------------
// Radio
// ---------------------------------------------------------------------------

/// Fluent 单选按钮。
#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    checked: bool,
    /// 组内标识。配合 [`crate::RadioGroup::value`] 的受控模式使用。
    value: Option<SharedString>,
    disabled: bool,
    label: Option<SharedString>,
    label_position: RadioLabelPosition,
    on_change: Option<ChangeHandler>,
}

impl Radio {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            value: None,
            disabled: false,
            label: None,
            label_position: RadioLabelPosition::After,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// 组内标识。配合 [`crate::RadioGroup::value`] 的受控模式使用。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub(crate) fn value_ref(&self) -> Option<&SharedString> {
        self.value.as_ref()
    }

    pub(crate) fn is_checked(&self) -> bool {
        self.checked
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `labelPosition`:after(默认)/ below。
    pub fn label_position(mut self, position: RadioLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;
        let pressed_state = pressed_cell(window, cx, self.id.clone());
        let pressed = !disabled && pressed_state.read(cx).get();
        let c = &theme.colors;

        let (border, dot) = if disabled {
            (c.neutral_stroke_disabled, c.neutral_foreground_disabled)
        } else if checked {
            (c.compound_brand_stroke, c.compound_brand_foreground_1)
        } else {
            (c.neutral_stroke_accessible, Color::TRANSPARENT)
        };
        let (hover_border, hover_dot) = if disabled {
            (border, dot)
        } else if checked {
            (
                c.compound_brand_stroke_hover,
                c.compound_brand_foreground_1_hover,
            )
        } else {
            (c.neutral_stroke_accessible_hover, Color::TRANSPARENT)
        };
        let (press_border, press_dot) = if disabled {
            (border, dot)
        } else if checked {
            (
                c.compound_brand_stroke_pressed,
                c.compound_brand_foreground_1_pressed,
            )
        } else {
            (c.neutral_stroke_accessible_pressed, Color::TRANSPARENT)
        };
        let (state_border, state_dot) = if pressed {
            (press_border, press_dot)
        } else {
            (border, dot)
        };

        // Fluent:indicator 16px、边框始终 1px,内部圆点是 16 * 0.625 = 10px。
        let size = 16.0;
        let dot_size = size * 0.625;
        let radius = theme.radius(Radius::Circular);
        let handler = self.on_change;
        let label = self.label.clone();
        let layout = LabelLayout::from(self.label_position);
        let bg = theme.colors.neutral_background_1;
        let group: SharedString = format!("{:?}-radio", self.id).into();

        let mut indicator = div().flex().items_center().justify_center();
        if !pressed && !disabled {
            indicator = indicator.group_hover(group.clone(), move |mut s| {
                s.border_color = Some(hover_border.hsla());
                s
            });
        }
        let indicator = indicator
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(state_border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(px(size).into());
                s.size.height = Some(px(size).into());
            })
            .when(checked, |this| {
                let mut dot_el = div();
                if !pressed && !disabled {
                    dot_el = dot_el.group_hover(group.clone(), move |mut s| {
                        s.background = Some(hover_dot.hsla().into());
                        s
                    });
                }
                this.child(dot_el.style_with(move |s| {
                    s.background = Some(state_dot.hsla().into());
                    s.corner_radii = corners_refinement(radius);
                    s.size.width = Some(px(dot_size).into());
                    s.size.height = Some(px(dot_size).into());
                }))
            });

        let control = bind_pressed(
            BaseRadio::new(self.id).checked(checked).disabled(disabled),
            pressed_state,
        )
            .group(group)
            .when_some(label.clone(), |this, label| {
                this.accessibility_label(label)
            })
            .when_some(handler, |this, handler| {
                this.on_change(move |next, _, _, cx| handler(next, cx))
            })
            .flex()
            .flex_row()
            .items_center()
            .child(indicator)
            .into_any_element();

        // 与 Checkbox 一致:未选中标签用 foreground3,选中用 foreground1。
        let label_color = if disabled {
            theme.colors.neutral_foreground_disabled
        } else if checked {
            theme.colors.neutral_foreground_1
        } else {
            theme.colors.neutral_foreground_3
        };
        compose(control, size, label, layout, TextRole::Body1, &theme, label_color)
    }
}
