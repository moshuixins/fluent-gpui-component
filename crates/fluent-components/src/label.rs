//! Fluent 2 表单标签。
//!
//! 属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `required` | 是否必填(追加红色 `*`) |
//! | `disabled` | 关联控件禁用时标签转灰 |
//! | `size` | small / medium(默认)/ large |
//! | `weight` | regular / semibold(默认) |

use fluent_base::{ActiveTheme, ColorExt};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

/// 标签尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LabelSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl LabelSize {
    fn role(self) -> TextRole {
        match self {
            LabelSize::Small => TextRole::Caption1Strong,
            LabelSize::Medium => TextRole::Body1Strong,
            LabelSize::Large => TextRole::Subtitle2,
        }
    }
}

/// 字重。对应 Fluent 的 `weight`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LabelWeight {
    Regular,
    #[default]
    Semibold,
}

impl LabelWeight {
    fn value(self) -> u16 {
        match self {
            LabelWeight::Regular => 400,
            LabelWeight::Semibold => 600,
        }
    }
}

/// Fluent 表单标签。
#[derive(IntoElement)]
pub struct Label {
    text: SharedString,
    required: bool,
    disabled: bool,
    size: LabelSize,
    weight: LabelWeight,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            required: false,
            disabled: false,
            size: LabelSize::Medium,
            weight: LabelWeight::Semibold,
        }
    }

    /// 必填:在文字后追加红色 `*`。
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: LabelSize) -> Self {
        self.size = size;
        self
    }

    pub fn weight(mut self, weight: LabelWeight) -> Self {
        self.weight = weight;
        self
    }
}

fn text_style(role: TextRole, weight: u16, color: gpui::Hsla, theme: &Theme) -> gpui::Div {
    let metrics = role.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(metrics.size()))
        .line_height(px(metrics.line_height()))
        .font_weight(FontWeight::from(weight as f32))
        .text_color(color)
}

impl RenderOnce for Label {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let role = self.size.role();
        let color = if self.disabled {
            theme.colors.neutral_foreground_disabled.hsla()
        } else {
            theme.colors.neutral_foreground_1.hsla()
        };
        let required_color = theme.colors.danger_foreground.hsla();
        let weight = self.weight.value();

        div()
            .flex()
            .flex_row()
            .child(text_style(role, weight, color, &theme).child(self.text))
            .when(self.required, |this| {
                // Fluent 的必填标记是紧跟文字的红色 `*`,不额外加空格。
                this.child(text_style(role, weight, required_color, &theme).child("*"))
            })
    }
}
