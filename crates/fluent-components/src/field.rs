//! Fluent 2 表单字段。
//!
//! 把 label、控件、校验消息、提示文本编排在一起 —— Fluent 的 `Field`。
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `label` | 标签文本 |
//! | `required` | 必填(标签追加红色 `*`) |
//! | `validation_state` | none(默认)/ error / warning / success |
//! | `validation_message` | 校验消息(颜色随状态) |
//! | `hint` | 辅助说明(常驻,灰色) |
//! | `orientation` | vertical(默认)/ horizontal |

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};

use crate::label::{Label, LabelSize};

/// 校验状态。对应 Fluent 的 `validationState`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ValidationState {
    #[default]
    None,
    Error,
    Warning,
    Success,
}

/// 排布方向。对应 Fluent 的 `orientation`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Fluent 表单字段。
#[derive(IntoElement)]
pub struct Field {
    label: Option<SharedString>,
    required: bool,
    validation_state: ValidationState,
    validation_message: Option<SharedString>,
    hint: Option<SharedString>,
    orientation: FieldOrientation,
    label_size: LabelSize,
    children: Vec<AnyElement>,
}

impl Field {
    pub fn new() -> Self {
        Self {
            label: None,
            required: false,
            validation_state: ValidationState::None,
            validation_message: None,
            hint: None,
            orientation: FieldOrientation::Vertical,
            label_size: LabelSize::Medium,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn validation_state(mut self, state: ValidationState) -> Self {
        self.validation_state = state;
        self
    }

    pub fn validation_message(mut self, message: impl Into<SharedString>) -> Self {
        self.validation_message = Some(message.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn orientation(mut self, orientation: FieldOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn label_size(mut self, size: LabelSize) -> Self {
        self.label_size = size;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn message(
    content: SharedString,
    color: gpui::Hsla,
    theme: &Theme,
    role: TextRole,
) -> impl IntoElement {
    let metrics = role.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(metrics.size()))
        .line_height(px(metrics.line_height()))
        .font_weight(FontWeight::from(metrics.weight.value() as f32))
        .text_color(color)
        .child(content)
}

impl RenderOnce for Field {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let horizontal = self.orientation == FieldOrientation::Horizontal;

        let label = self.label.map(|text| {
            Label::new(text)
                .required(self.required)
                .size(self.label_size)
                .into_any_element()
        });

        // 校验消息优先于提示;颜色随状态。
        let (state_color, state_message) = match self.validation_state {
            ValidationState::Error => (
                Some(theme.colors.danger_foreground),
                self.validation_message.clone(),
            ),
            ValidationState::Warning => (
                Some(theme.colors.warning_foreground),
                self.validation_message.clone(),
            ),
            ValidationState::Success => (
                Some(theme.colors.success_foreground),
                self.validation_message.clone(),
            ),
            ValidationState::None => (None, None),
        };

        let mut messages = div().flex().flex_col().style_with(|s| {
            s.gap = gap_refinement(0.0, 2.0);
        });

        if let (Some(color), Some(text)) = (state_color, state_message) {
            messages = messages.child(message(
                text,
                color.hsla(),
                &theme,
                TextRole::Caption1,
            ));
        }
        if let Some(hint) = self.hint {
            messages = messages.child(message(
                hint,
                theme.colors.neutral_foreground_3.hsla(),
                &theme,
                TextRole::Caption1,
            ));
        }

        // 控件 + 消息的竖向组合。
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .style_with(|s| s.gap = gap_refinement(0.0, 4.0))
            .children(self.children)
            .child(messages);

        match (horizontal, label) {
            (true, Some(label)) => div()
                .flex()
                .flex_row()
                .items_start()
                .style_with(|s| s.gap = gap_refinement(12.0, 0.0))
                .child(div().style_with(|s| s.size.width = Some(px(120.0).into())).child(label))
                .child(body)
                .into_any_element(),
            (_, label) => {
                let mut column = div()
                    .flex()
                    .flex_col()
                    .style_with(|s| s.gap = gap_refinement(0.0, 4.0));
                if let Some(label) = label {
                    column = column.child(label);
                }
                column.child(body).into_any_element()
            }
        }
    }
}
