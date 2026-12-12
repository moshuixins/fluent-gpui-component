//! Fluent System Icons 图标组件。
//!
//! 图标数据由 [`fluent_icons`] 提供，默认只嵌入组件内部使用的核心子集；
//! 完整图标集或按需选择见该 crate 的构建选项。渲染使用 gpui 的
//! `svg().data(...)`，颜色通过 `text_color` 注入。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt};
use fluent_tokens::Color;
use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    prelude::FluentBuilder as _, px, svg,
};

pub use fluent_icons::{IconName, IconStyle};

/// Fluent System Icon。
///
/// 默认 20px、regular、`NeutralForeground1`。图标是装饰性的；纯图标控件请
/// 在外层按钮上设置 `aria_label`。
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: f32,
    style: IconStyle,
    color: Option<Hsla>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: 20.0,
            style: IconStyle::Regular,
            color: None,
        }
    }

    /// 渲染尺寸（正方形）。取最接近的 Fluent 资源尺寸。
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(1.0);
        self
    }

    /// 使用 filled 变体（`false` 回到 regular）。
    pub fn filled(mut self, filled: bool) -> Self {
        self.style = if filled {
            IconStyle::Filled
        } else {
            IconStyle::Regular
        };
        self
    }

    /// 直接指定 regular / filled / color。
    pub fn style(mut self, style: IconStyle) -> Self {
        self.style = style;
        self
    }

    /// 覆盖颜色；默认 `NeutralForeground1`。
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color.hsla());
        self
    }

    /// 用 gpui 的 `Hsla` 覆盖颜色。
    pub fn hsla(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let color = self
            .color
            .unwrap_or_else(|| theme.colors.neutral_foreground_1.hsla());
        let size = self.size;
        let data = self.name.asset_style(size, self.style);
        let colorful = self.style == IconStyle::Color;
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .line_height(gpui::relative(1.0))
            .style_with(move |s| {
                s.size.width = Some(px(size).into());
                s.size.height = Some(px(size).into());
            })
            .when_some(data, |this, data| {
                let icon = svg().data(data).size(px(size));
                if colorful {
                    this.child(icon)
                } else {
                    this.child(icon.text_color(color))
                }
            })
    }
}
