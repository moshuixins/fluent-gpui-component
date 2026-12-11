//! Fluent 2 文本。
//!
//! 对应 Fluent 的 `Text` 组件。属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `size` | 100 / 200 / 300(默认)/ 400 / 500 / 600 |
//! | `weight` | regular(默认)/ medium / semibold / bold |
//! | `align` | start(默认)/ center / end / justify |
//! | `font` | base(默认)/ monospace / numeric |
//! | 装饰 | `italic` / `underline` / `strikethrough` / `truncate` / `block` / `wrap` |
//!
//! `size` 对应 Fluent 的 `fontSizeBase*` 档位(10/12/14/16/20/24),行高取同档
//! 的 `lineHeightBase*`(14/16/20/22/28/32),与官方 `typographyStyles` 逐档一致;
//! 字重与字族也按官方 token。唯一退化:gpui 没有 text-justify,`align="justify"`
//! 按 start 处理。

use fluent_base::{ActiveTheme, ColorExt};
use fluent_tokens::typography::{family, FONT_SIZE_BASE_100, FONT_SIZE_BASE_200, FONT_SIZE_BASE_300, FONT_SIZE_BASE_400, FONT_SIZE_BASE_500, FONT_SIZE_BASE_600};
use gpui::{
    App, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

/// 文本字号档位。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextSize {
    S100,
    S200,
    #[default]
    S300,
    S400,
    S500,
    S600,
}

impl TextSize {
    fn metrics(self) -> fluent_tokens::FontSize {
        match self {
            TextSize::S100 => FONT_SIZE_BASE_100,
            TextSize::S200 => FONT_SIZE_BASE_200,
            TextSize::S300 => FONT_SIZE_BASE_300,
            TextSize::S400 => FONT_SIZE_BASE_400,
            TextSize::S500 => FONT_SIZE_BASE_500,
            TextSize::S600 => FONT_SIZE_BASE_600,
        }
    }
}

/// 字重。对应 Fluent 的 `weight`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextWeight {
    #[default]
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl TextWeight {
    fn value(self) -> u16 {
        match self {
            TextWeight::Regular => 400,
            TextWeight::Medium => 500,
            TextWeight::Semibold => 600,
            TextWeight::Bold => 700,
        }
    }
}

/// 对齐方式。对应 Fluent 的 `align`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    End,
    Justify,
}

/// 字族。对应 Fluent 的 `font`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextFont {
    #[default]
    Base,
    Monospace,
    Numeric,
}

/// Fluent 文本。
#[derive(IntoElement)]
pub struct Text {
    content: SharedString,
    size: TextSize,
    weight: TextWeight,
    align: TextAlign,
    font: TextFont,
    color: Option<Hsla>,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    truncate: bool,
    block: bool,
    wrap: bool,
}

impl Text {
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            size: TextSize::S300,
            weight: TextWeight::Regular,
            align: TextAlign::Start,
            font: TextFont::Base,
            color: None,
            italic: false,
            underline: false,
            strikethrough: false,
            truncate: false,
            block: false,
            wrap: true,
        }
    }

    pub fn size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }

    pub fn weight(mut self, weight: TextWeight) -> Self {
        self.weight = weight;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn font(mut self, font: TextFont) -> Self {
        self.font = font;
        self
    }

    /// 覆盖颜色。默认取 `colorNeutralForeground1`。
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    /// 块级显示。Fluent 的 `block`。
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }

    /// 是否换行。Fluent 的 `wrap`,默认 true;false 时 white-space: nowrap。
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
}

impl RenderOnce for Text {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let metrics = self.size.metrics();
        let family_name = match self.font {
            TextFont::Base => theme.font_family,
            TextFont::Monospace => family::MONOSPACE,
            TextFont::Numeric => family::NUMERIC,
        };
        let color = self.color.unwrap_or_else(|| theme.colors.neutral_foreground_1.hsla());

        let mut el = div()
            .font_family(family_name)
            .text_size(px(metrics.size))
            .line_height(px(metrics.line_height))
            .font_weight(FontWeight::from(self.weight.value() as f32))
            .text_color(color)
            .when(self.italic, |this| this.italic())
            .when(self.underline, |this| this.underline())
            .when(self.strikethrough, |this| this.line_through())
            .when(self.truncate, |this| this.truncate())
            .when(!self.wrap, |this| this.whitespace_nowrap())
            .when(self.block, |this| this.block());

        el = match self.align {
            TextAlign::Start => el.text_left(),
            TextAlign::Center => el.text_center(),
            TextAlign::End => el.text_right(),
            TextAlign::Justify => el.text_left(),
        };

        el.child(self.content)
    }
}
