//! Fluent 2 工具提示(属性式)。
//!
//! 用法是一个扩展方法,挂在任何可交互元素上:
//!
//! ```ignore
//! Button::new("save").label("保存").tooltip_text("保存到本地")
//! ```
//!
//! ### 为什么是属性式
//!
//! gpui 的 tooltip 机制(`StatefulInteractiveElement::tooltip`)本身就是属性式的:
//! 由框架负责 hover 检测、显示延迟、鼠标跟随与销毁。它接受一个 `AnyView`,所以
//! 我们只需要提供一个 Fluent 风格的气泡视图([`FluentTooltip`])。
//!
//! ### 默认是浅色气泡
//!
//! Fluent v9 的 Tooltip 默认 `appearance="normal"`:浅色底
//! `colorNeutralBackground1` 配 `colorNeutralForeground1` 文字;深色气泡是
//! `appearance="inverted"`,用 `colorNeutralBackgroundStatic` 配
//! `ForegroundStaticInverted`。
//!
//! 与 React v9 (`useTooltipStyles`) 对齐:最大宽 240px、padding
//! `4px 11px 6px`、12/16 字号、4px 圆角、shadow16 的双层阴影。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, padding_refinement};
use fluent_tokens::{Radius, TextRole};
use gpui::{
    AnyView, AppContext as _, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    point, px,
};

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TooltipAppearance {
    /// 浅色气泡(默认)。
    #[default]
    Normal,
    /// 深色气泡。
    Inverted,
}

/// Fluent 工具提示气泡。由 gpui 的 tooltip 管线显示,不需要手动挂载。
pub struct FluentTooltip {
    text: SharedString,
    appearance: TooltipAppearance,
}

impl FluentTooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            appearance: TooltipAppearance::Normal,
        }
    }

    pub fn appearance(mut self, appearance: TooltipAppearance) -> Self {
        self.appearance = appearance;
        self
    }
}

impl Render for FluentTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Medium);
        let role = TextRole::Caption1.style();
        let (bg, fg) = match self.appearance {
            TooltipAppearance::Normal => (
                theme.colors.neutral_background_1,
                theme.colors.neutral_foreground_1,
            ),
            TooltipAppearance::Inverted => (
                theme.colors.neutral_background_static,
                theme.colors.neutral_foreground_static_inverted,
            ),
        };
        let shadow_ambient = theme.colors.shadow_ambient;
        let shadow_key = theme.colors.shadow_key;
        let family = theme.font_family;

        div()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                // Fluent:padding: 4px 11px 6px 11px。
                s.padding = padding_refinement(0.0, 11.0);
                s.padding.top = Some(px(4.0).into());
                s.padding.bottom = Some(px(6.0).into());
                s.max_size.width = Some(px(240.0).into());
                // shadow8:0 0 2 ambient + 0 4 8 key。
                s.box_shadow = Some(vec![
                    gpui::BoxShadow {
                        color: shadow_key.hsla(),
                        offset: point(px(0.0), px(4.0)),
                        blur_radius: px(8.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                    gpui::BoxShadow {
                        color: shadow_ambient.hsla(),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(2.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                ]);
            })
            .child(
                div()
                    .font_family(family)
                    .text_size(px(role.size()))
                    .line_height(px(role.line_height()))
                    .text_color(fg.hsla())
                    .child(self.text.clone()),
            )
    }
}

/// 把 tooltip 挂到元素上的扩展方法。
///
/// 覆盖了 `StatefulInteractiveElement` 的所有实现者 —— 我们的按钮、复选框、
/// 输入框底层都是它。
pub trait TooltipExt: gpui::StatefulInteractiveElement + Sized {
    /// 鼠标悬停时显示 Fluent 工具提示(浅色,默认外观)。
    ///
    /// 默认显示延迟 250ms,与 Fluent 的 `showDelay` 一致。
    fn tooltip_text(self, text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        self.tooltip(move |_, cx| {
            let tooltip = FluentTooltip::new(text.clone());
            AnyView::from(cx.new(|_| tooltip))
        })
        .tooltip_show_delay(std::time::Duration::from_millis(250))
    }

    /// 鼠标悬停时显示深色 Fluent 工具提示(`appearance="inverted"`)。
    fn tooltip_inverted(self, text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        self.tooltip(move |_, cx| {
            let tooltip =
                FluentTooltip::new(text.clone()).appearance(TooltipAppearance::Inverted);
            AnyView::from(cx.new(|_| tooltip))
        })
        .tooltip_show_delay(std::time::Duration::from_millis(250))
    }
}

impl<T: gpui::StatefulInteractiveElement> TooltipExt for T {}
