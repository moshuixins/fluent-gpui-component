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
//! 这也意味着**不需要自己实现浮出层宿主** —— 之前判断 Tooltip 卡在宿主上,
//! 是因为只看了 `gpui_base::Tooltip`(那是个无样式容器),没看到 gpui 自己的
//! tooltip 管线。
//!
//! ### Fluent 的气泡是深色的
//!
//! Fluent 2 的 Tooltip 用 `colorNeutralBackgroundInverted`(light 下近黑)配
//! 反色文字,而不是浅色卡片 —— 这与 Popover/Dialog 的浅色面板相反。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, padding_refinement};
use fluent_tokens::{Radius, TextRole};
use gpui::{
    AnyView, AppContext as _, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    point, px,
};

/// Fluent 工具提示气泡。由 gpui 的 tooltip 管线显示,不需要手动挂载。
pub struct FluentTooltip {
    text: SharedString,
}

impl FluentTooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl Render for FluentTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Medium);
        let role = TextRole::Caption1.style();
        let bg = theme.colors.neutral_background_inverted;
        let fg = theme.colors.neutral_foreground_inverted;
        let shadow = theme.colors.shadow_key;
        let family = theme.font_family;

        div()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(4.0, 8.0);
                s.max_size.width = Some(px(320.0).into());
                s.box_shadow = Some(vec![gpui::BoxShadow {
                    color: shadow.hsla(),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(8.0),
                    spread_radius: px(0.0),
                    inset: false,
                }]);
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
    /// 鼠标悬停时显示 Fluent 工具提示。
    fn tooltip_text(self, text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        self.tooltip(move |_, cx| {
            let tooltip = FluentTooltip::new(text.clone());
            AnyView::from(cx.new(|_| tooltip))
        })
    }
}

impl<T: gpui::StatefulInteractiveElement> TooltipExt for T {}
