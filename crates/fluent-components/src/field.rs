//! Fluent 2 表单字段。
//!
//! 把 label、控件、校验消息、提示文本编排在一起 —— Fluent 的 `Field`。
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `label` | 标签文本 |
//! | `required` | 必填(标签追加红色 `*`) |
//! | `size` | small / medium(默认)/ large,决定标签留白 |
//! | `validation_state` | none(默认)/ error / warning / success |
//! | `validation_message` | 校验消息(颜色随状态) |
//! | `hint` | 辅助说明(常驻,灰色) |
//! | `orientation` | vertical(默认)/ horizontal |
//!
//! 与 React v9 (`useFieldStyles`) 对齐的要点:
//!
//! - 横向布局是 `gridTemplateColumns: 33% 1fr`,不是固定宽度;
//! - 竖向标签上下各 2px 内边距 + 2px 下外边距(large 为 1px + 4px);
//! - 横向标签(medium)上下 6px、右外边距 12px;small 4px、large 9px;
//! - 校验消息/提示用 caption1(12/16),顶部间距 2px;
//! - 校验色是 palette 前景色(error=red.shade10、warning=darkOrange.shade10、
//!   success=green.shade10),不是 status 的 danger/success/warning。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
    gap_refinement, padding_refinement,
};
use fluent_tokens::palette::{DARK_ORANGE, GREEN, RED};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, relative, px,
};

use crate::label::{Label, LabelSize};

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FieldSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl FieldSize {
    fn label_size(self) -> LabelSize {
        match self {
            FieldSize::Small => LabelSize::Small,
            FieldSize::Medium => LabelSize::Medium,
            FieldSize::Large => LabelSize::Large,
        }
    }

    /// 竖向标签的(上下内边距, 下外边距)。
    fn vertical_label(self) -> (f32, f32) {
        match self {
            FieldSize::Small | FieldSize::Medium => (2.0, 2.0),
            FieldSize::Large => (1.0, 4.0),
        }
    }

    /// 横向标签的上下内边距。
    fn horizontal_label_padding(self) -> f32 {
        match self {
            FieldSize::Small => 4.0,
            FieldSize::Medium => 6.0,
            FieldSize::Large => 9.0,
        }
    }
}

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
    size: FieldSize,
    validation_state: ValidationState,
    validation_message: Option<SharedString>,
    hint: Option<SharedString>,
    orientation: FieldOrientation,
    children: Vec<AnyElement>,
}

impl Field {
    pub fn new() -> Self {
        Self {
            label: None,
            required: false,
            size: FieldSize::Medium,
            validation_state: ValidationState::None,
            validation_message: None,
            hint: None,
            orientation: FieldOrientation::Vertical,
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

    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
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

fn message(content: SharedString, color: gpui::Hsla, theme: &Theme) -> impl IntoElement {
    let metrics = TextRole::Caption1.style();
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
        let size = self.size;

        let label = self.label.map(|text| {
            Label::new(text)
                .required(self.required)
                .size(size.label_size())
                .into_any_element()
        });

        // 校验消息优先于提示;颜色是 palette 前景色。
        let (state_color, state_message) = match self.validation_state {
            ValidationState::Error => (Some(RED.shade10), self.validation_message.clone()),
            ValidationState::Warning => {
                (Some(DARK_ORANGE.shade10), self.validation_message.clone())
            }
            ValidationState::Success => (Some(GREEN.shade10), self.validation_message.clone()),
            ValidationState::None => (None, None),
        };

        let mut messages = div().flex().flex_col().style_with(|s| {
            s.gap = gap_refinement(0.0, 2.0);
        });

        if let (Some(color), Some(text)) = (state_color, state_message) {
            // Fluent 的校验消息前面有 12px 状态图标 + 4px gutter;
            // 没有图标集,用带圈的文字字形代替。
            let glyph = if self.validation_state == ValidationState::Success {
                "✓"
            } else {
                "!"
            };
            let icon_color = color.hsla();
            messages = messages.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .style_with(|s| s.gap = gap_refinement(4.0, 0.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .style_with(move |s| {
                                s.size.width = Some(px(12.0).into());
                                s.size.height = Some(px(12.0).into());
                                s.margin.top = Some(px(2.0).into());
                                s.border_widths = border_refinement(1.0);
                                s.border_color = Some(icon_color);
                                s.corner_radii = corners_refinement(6.0);
                            })
                            .text_size(px(8.0))
                            .text_color(icon_color)
                            .child(glyph),
                    )
                    .child(div().flex_1().child(message(text, icon_color, &theme))),
            );
        }
        if let Some(hint) = self.hint {
            messages = messages.child(message(
                hint,
                theme.colors.neutral_foreground_3.hsla(),
                &theme,
            ));
        }

        // 控件 + 消息的竖向组合,消息与控件间距 2px。
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .style_with(|s| s.gap = gap_refinement(0.0, 2.0))
            .children(self.children)
            .child(messages);

        match (horizontal, label) {
            (true, Some(label)) => {
                let pv = size.horizontal_label_padding();
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .child(
                        div()
                            .style_with(move |s| {
                                s.size.width = Some(relative(1.0 / 3.0).into());
                                s.flex_shrink = Some(0.0);
                                s.padding = padding_refinement(pv, 0.0);
                                s.margin.right = Some(px(12.0).into());
                            })
                            .child(label),
                    )
                    .child(body)
                    .into_any_element()
            }
            (true, None) => div()
                .flex()
                .flex_row()
                .items_start()
                .child(
                    div().style_with(|s| {
                        s.size.width = Some(relative(1.0 / 3.0).into());
                        s.flex_shrink = Some(0.0);
                    }),
                )
                .child(body)
                .into_any_element(),
            (false, label) => {
                let (pv, mb) = size.vertical_label();
                let mut column = div().flex().flex_col();
                if let Some(label) = label {
                    column = column.child(
                        div()
                            .style_with(move |s| {
                                s.padding = padding_refinement(pv, 0.0);
                                s.margin.bottom = Some(px(mb).into());
                            })
                            .child(label),
                    );
                }
                column.child(body).into_any_element()
            }
        }
    }
}
