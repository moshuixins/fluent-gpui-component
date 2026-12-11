//! Fluent 2 表单标签。
//!
//! 属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `required` | 是否必填(追加红色 `*`) |
//! | `disabled` | 关联控件禁用时标签转灰 |
//! | `size` | small / medium(默认)/ large |
//! | `weight` | regular(默认)/ semibold |
//!
//! 与 React v9 (`useLabelStyles`) 对齐的要点:尺寸直接对应字号/行高
//! (small 12/16、medium 14/20、large 16/22);large 固定 semibold;必填星号用
//! `colorPaletteRedForeground3` 并左移 4px;默认字重是 regular。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt};
use fluent_tokens::palette::RED;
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
    /// Fluent 的 Label 尺寸直接对应字号/行高(small 12/16、medium 14/20、
    /// large 16/22),不是 Strong 字阶;字重由 `weight` 单独控制。
    fn role(self) -> TextRole {
        match self {
            LabelSize::Small => TextRole::Caption1,
            LabelSize::Medium => TextRole::Body1,
            LabelSize::Large => TextRole::Body2,
        }
    }
}

/// 字重。对应 Fluent 的 `weight`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LabelWeight {
    #[default]
    Regular,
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
    required_text: Option<SharedString>,
    disabled: bool,
    size: LabelSize,
    weight: LabelWeight,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            required: false,
            required_text: None,
            disabled: false,
            size: LabelSize::Medium,
            weight: LabelWeight::Regular,
        }
    }

    /// 必填:在文字后追加红色 `*`。
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// 自定义必填标记文本(Fluent 允许 `required` 是字符串)。
    pub fn required_text(mut self, marker: impl Into<SharedString>) -> Self {
        self.required_text = Some(marker.into());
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
        // Fluent 的必填星号是 palette red foreground3(light/dark 都是 #d13438),
        // 不是 status 的 danger。
        let required_color = RED.primary.hsla();
        let required_marker = self
            .required_text
            .clone()
            .unwrap_or_else(|| SharedString::from("*"));
        // large 固定 semibold(React 的 `large` 规则里直接带了 fontWeight)。
        let weight = if self.size == LabelSize::Large {
            LabelWeight::Semibold.value()
        } else {
            self.weight.value()
        };

        div()
            .flex()
            .flex_row()
            .child(text_style(role, weight, color, &theme).child(self.text))
            .when(self.required, |this| {
                // Fluent:`paddingLeft: spacingHorizontalXS`(4px)。
                this.child(
                    text_style(role, weight, required_color, &theme)
                        .style_with(|s| s.padding.left = Some(px(4.0).into()))
                        .child(required_marker),
                )
            })
    }
}
