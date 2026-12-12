//! Fluent System Icons 内置子集。
//!
//! 只打包组件内部实际使用的图标(16px regular / filled),通过 gpui 的
//! `svg().data(...)` 渲染,并用 `text_color` 着色。完整图标集请由调用方
//! 通过 [`crate::Button::icon`] 等图标槽位注入。
//!
//! 图标来自 [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)
//! (MIT),固定到 commit `e4d15eae757a9b04c9b22186c0b1806f7a7134cc`。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt};
use fluent_tokens::Color;
use gpui::{App, Hsla, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, svg};

/// 内置图标名称。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum IconName {
    Checkmark,
    Dismiss,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    MoreHorizontal,
    Search,
    Info,
    Warning,
    ErrorCircle,
    CheckmarkCircle,
    Clock,
    Subtract,
    ArrowRight,
    Question,
    Calendar,
}

impl IconName {
    fn asset(self, filled: bool) -> &'static [u8] {
        match (self, filled) {
            (IconName::Checkmark, false) => {
                include_bytes!("../assets/icons/checkmark_16_regular.svg")
            }
            (IconName::Checkmark, true) => {
                include_bytes!("../assets/icons/checkmark_16_filled.svg")
            }
            (IconName::Dismiss, false) => include_bytes!("../assets/icons/dismiss_16_regular.svg"),
            (IconName::Dismiss, true) => include_bytes!("../assets/icons/dismiss_16_filled.svg"),
            (IconName::ChevronDown, false) => {
                include_bytes!("../assets/icons/chevron_down_16_regular.svg")
            }
            (IconName::ChevronDown, true) => {
                include_bytes!("../assets/icons/chevron_down_16_filled.svg")
            }
            (IconName::ChevronUp, false) => {
                include_bytes!("../assets/icons/chevron_up_16_regular.svg")
            }
            (IconName::ChevronUp, true) => {
                include_bytes!("../assets/icons/chevron_up_16_filled.svg")
            }
            (IconName::ChevronLeft, false) => {
                include_bytes!("../assets/icons/chevron_left_16_regular.svg")
            }
            (IconName::ChevronLeft, true) => {
                include_bytes!("../assets/icons/chevron_left_16_filled.svg")
            }
            (IconName::ChevronRight, false) => {
                include_bytes!("../assets/icons/chevron_right_16_regular.svg")
            }
            (IconName::ChevronRight, true) => {
                include_bytes!("../assets/icons/chevron_right_16_filled.svg")
            }
            (IconName::MoreHorizontal, false) => {
                include_bytes!("../assets/icons/more_horizontal_16_regular.svg")
            }
            (IconName::MoreHorizontal, true) => {
                include_bytes!("../assets/icons/more_horizontal_16_filled.svg")
            }
            (IconName::Search, false) => include_bytes!("../assets/icons/search_16_regular.svg"),
            (IconName::Search, true) => include_bytes!("../assets/icons/search_16_filled.svg"),
            (IconName::Info, false) => include_bytes!("../assets/icons/info_16_regular.svg"),
            (IconName::Info, true) => include_bytes!("../assets/icons/info_16_filled.svg"),
            (IconName::Warning, false) => include_bytes!("../assets/icons/warning_16_regular.svg"),
            (IconName::Warning, true) => include_bytes!("../assets/icons/warning_16_filled.svg"),
            (IconName::ErrorCircle, false) => {
                include_bytes!("../assets/icons/error_circle_16_regular.svg")
            }
            (IconName::ErrorCircle, true) => {
                include_bytes!("../assets/icons/error_circle_16_filled.svg")
            }
            (IconName::CheckmarkCircle, false) => {
                include_bytes!("../assets/icons/checkmark_circle_16_regular.svg")
            }
            (IconName::CheckmarkCircle, true) => {
                include_bytes!("../assets/icons/checkmark_circle_16_filled.svg")
            }
            (IconName::Clock, false) => include_bytes!("../assets/icons/clock_16_regular.svg"),
            (IconName::Clock, true) => include_bytes!("../assets/icons/clock_16_filled.svg"),
            (IconName::Subtract, false) => {
                include_bytes!("../assets/icons/subtract_16_regular.svg")
            }
            (IconName::Subtract, true) => include_bytes!("../assets/icons/subtract_16_filled.svg"),
            (IconName::ArrowRight, false) => {
                include_bytes!("../assets/icons/arrow_right_16_regular.svg")
            }
            (IconName::ArrowRight, true) => {
                include_bytes!("../assets/icons/arrow_right_16_filled.svg")
            }
            (IconName::Question, false) => {
                include_bytes!("../assets/icons/question_16_regular.svg")
            }
            (IconName::Question, true) => include_bytes!("../assets/icons/question_16_filled.svg"),
            (IconName::Calendar, false) => {
                include_bytes!("../assets/icons/calendar_16_regular.svg")
            }
            (IconName::Calendar, true) => include_bytes!("../assets/icons/calendar_16_filled.svg"),
        }
    }
}

/// Fluent System Icon。
///
/// 默认 20px、regular、`NeutralForeground1`。图标是装饰性的;纯图标控件请
/// 在外层按钮上设置 `aria_label`。
#[derive(IntoElement)]
pub struct Icon {
    name: IconName,
    size: f32,
    filled: bool,
    color: Option<Hsla>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: 20.0,
            filled: false,
            color: None,
        }
    }

    /// 渲染尺寸(正方形)。
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(1.0);
        self
    }

    /// 使用 filled 变体。
    pub fn filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    /// 覆盖颜色;默认 `NeutralForeground1`。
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
            .child(
                svg()
                    .data(self.name.asset(self.filled))
                    .size(px(size))
                    .text_color(color),
            )
    }
}
