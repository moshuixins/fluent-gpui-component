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
use fluent_tokens::{Color, Radius, TextRole, Theme};
use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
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

/// 标签相对控件的位置。对应 Fluent 的 `labelPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LabelPosition {
    #[default]
    After,
    Before,
}

type ChangeHandler = Box<dyn Fn(bool, &mut App) + 'static>;
type CheckedHandler = Box<dyn Fn(Checked, &mut App) + 'static>;

fn label_element(label: Option<SharedString>, color: fluent_tokens::Color, theme: &Theme) -> Option<AnyElement> {
    let label = label?;
    let style = TextRole::Body1.style();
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

/// 按 labelPosition 组装"控件 + 标签"。
///
/// 对齐 React v9:indicator/track 四周 8px 外边距;label 上下左右 8px 内边距,
/// 靠控件一侧再收 4px,并用 `(控件高 - 行高) / 2` 的负外边距抵消高度差。
/// 结果就是一个 32px 高的可点击行(switch track 20px 时总高 36px)。
fn compose(
    control: AnyElement,
    control_height: f32,
    label: Option<SharedString>,
    position: LabelPosition,
    theme: &Theme,
    color: fluent_tokens::Color,
) -> AnyElement {
    let text = label_element(label, color, theme);
    let line_height = TextRole::Body1.style().line_height();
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

    let mut row = div().flex().flex_row().items_center();
    match (position, text) {
        (LabelPosition::Before, Some(text)) => {
            row = row
                .child(padded_label(text, position, nudge))
                .child(control_wrap(control))
        }
        (_, Some(text)) => {
            row = row
                .child(control_wrap(control))
                .child(padded_label(text, position, nudge))
        }
        (_, None) => row = row.child(control_wrap(control)),
    }
    row.into_any_element()
}

fn padded_label(text: AnyElement, position: LabelPosition, nudge: f32) -> gpui::Div {
    div()
        .style_with(move |s| {
            s.padding = padding_refinement(8.0, 8.0);
            match position {
                LabelPosition::Before => s.padding.right = Some(px(4.0).into()),
                LabelPosition::After => s.padding.left = Some(px(4.0).into()),
            }
            s.margin.top = Some(px(nudge).into());
            s.margin.bottom = Some(px(nudge).into());
        })
        .child(text)
}

// ---------------------------------------------------------------------------
// Checkbox
// ---------------------------------------------------------------------------

/// Fluent 复选框。
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: Checked,
    disabled: bool,
    label: Option<SharedString>,
    label_position: LabelPosition,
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

    pub fn on_change(mut self, handler: impl Fn(Checked, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;

        // Fluent 的三种状态配色:
        // checked  — 品牌色填充 + 反色勾;
        // mixed    — **透明底** + 品牌色边框 + 品牌色减号;
        // unchecked— 浅底 + 可访问描边。
        let (box_bg, box_border, mark) = if disabled {
            (
                theme.colors.neutral_background_disabled,
                theme.colors.neutral_stroke_disabled,
                theme.colors.neutral_foreground_disabled,
            )
        } else if checked == Checked::Mixed {
            (
                Color::TRANSPARENT,
                theme.colors.compound_brand_stroke,
                theme.colors.compound_brand_foreground_1,
            )
        } else if checked == Checked::Checked {
            (
                theme.colors.compound_brand_background,
                theme.colors.compound_brand_background,
                theme.colors.neutral_foreground_on_brand,
            )
        } else {
            (
                theme.colors.neutral_background_1,
                theme.colors.neutral_stroke_accessible,
                Color::TRANSPARENT,
            )
        };

        let size = 16.0;
        let radius = theme.radius(Radius::Small);
        let handler = self.on_change;
        let label = self.label.clone();
        let position = self.label_position;
        let mark_style = TextRole::Caption2Strong.style();
        let family = theme.font_family;
        let state = checked.to_state();

        // 勾与减号都是品牌前景色;mixed 用减号 —— 这是 Fluent 的半选表达。
        let symbol = match checked {
            Checked::Checked => "✓",
            Checked::Mixed => "−",
            Checked::Unchecked => "",
        };

        let indicator = BaseCheckboxIndicator::new()
            .state(state)
            .disabled(disabled)
            .style_with(move |s| {
                s.background = Some(box_bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(box_border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(px(size).into());
                s.size.height = Some(px(size).into());
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_full()
                    .font_family(family)
                    .text_size(px(mark_style.size()))
                    .line_height(px(mark_style.line_height()))
                    .text_color(mark.hsla())
                    .child(symbol),
            );

        let control = BaseCheckbox::new(self.id)
            .state(state)
            .disabled(disabled)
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
        compose(control, 16.0, label, position, &theme, label_color)
    }
}

// ---------------------------------------------------------------------------
// Switch
// ---------------------------------------------------------------------------

/// Fluent 开关。
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    label_position: LabelPosition,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            label: None,
            label_position: LabelPosition::After,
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

    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = position;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;

        let track = if disabled {
            theme.colors.neutral_stroke_disabled
        } else if checked {
            theme.colors.compound_brand_background
        } else {
            theme.colors.neutral_stroke_accessible
        };
        let thumb = if disabled {
            theme.colors.neutral_background_disabled
        } else {
            Color::WHITE
        };

        // Fluent:轨道 40x20,thumb = 轨道高 - 2 = 18,两侧各留 1px。
        let track_w = 40.0;
        let track_h = 20.0;
        let thumb_size = track_h - 2.0;
        let inset = 1.0;
        let radius = theme.radius(Radius::Circular);
        let handler = self.on_change;
        let label = self.label.clone();
        let position = self.label_position;

        let indicator = SwitchTrack::new(self.id.clone())
            .checked(checked)
            .disabled(disabled)
            .style_with(move |s| {
                s.background = Some(track.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(px(track_w).into());
                s.size.height = Some(px(track_h).into());
                s.padding = fluent_base::padding_refinement(inset, inset);
            })
            .flex()
            .items_center()
            .when(checked, |this| this.justify_end())
            .when(!checked, |this| this.justify_start())
            .child(
                SwitchThumb::new(checked)
                    .disabled(disabled)
                    .style_with(move |s| {
                        s.background = Some(thumb.hsla().into());
                        s.corner_radii = corners_refinement(radius);
                        s.size.width = Some(px(thumb_size).into());
                        s.size.height = Some(px(thumb_size).into());
                    }),
            );

        let control = BaseSwitch::new(self.id)
            .checked(checked)
            .disabled(disabled)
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
        compose(control, 20.0, label, position, &theme, label_color)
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
    label_position: LabelPosition,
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
            label_position: LabelPosition::After,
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

    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = position;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Radio {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let disabled = self.disabled;

        let border = if disabled {
            theme.colors.neutral_stroke_disabled
        } else if checked {
            theme.colors.compound_brand_stroke
        } else {
            theme.colors.neutral_stroke_accessible
        };
        let dot = if disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.compound_brand_foreground_1
        };

        // Fluent:indicator 16px、边框始终 1px,内部圆点是 16 * 0.625 = 10px。
        let size = 16.0;
        let dot_size = size * 0.625;
        let radius = theme.radius(Radius::Circular);
        let handler = self.on_change;
        let label = self.label.clone();
        let position = self.label_position;
        let bg = theme.colors.neutral_background_1;

        let indicator = div()
            .flex()
            .items_center()
            .justify_center()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.size.width = Some(px(size).into());
                s.size.height = Some(px(size).into());
            })
            .when(checked, |this| {
                this.child(div().style_with(move |s| {
                    s.background = Some(dot.hsla().into());
                    s.corner_radii = corners_refinement(radius);
                    s.size.width = Some(px(dot_size).into());
                    s.size.height = Some(px(dot_size).into());
                }))
            });

        let control = BaseRadio::new(self.id)
            .checked(checked)
            .disabled(disabled)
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
        compose(control, 16.0, label, position, &theme, label_color)
    }
}
