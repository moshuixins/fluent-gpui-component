//! Fluent 文本输入框。
//!
//! 编辑内核直接复用 `gpui-base`(gpui-kit 的 base 层,Apache-2.0):它是完整的
//! 文本编辑器引擎 —— rope 存储、光标、选区、鼠标定位、IME、撤销栈、词级移动。
//! 自己重写这部分既没有收益,也几乎不可能做对中文输入法。
//!
//! 这一层只负责 Fluent 的外观:背景、描边、圆角、内边距、尺寸与校验态。

use fluent_base::{
    ActiveTheme, BaseInput, ColorExt, ControlSize, InputState, StyleBuilderExt, border_refinement,
    corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled,
    Window, div, px,
};

/// Fluent 输入框。
#[derive(IntoElement)]
pub struct TextInput {
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
}

impl TextInput {
    pub fn new(state: Entity<InputState>) -> Self {
        Self {
            state,
            disabled: false,
            invalid: false,
            size: ControlSize::Medium,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 校验失败态:描边转为危险色。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for TextInput {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let radius = theme.radius(Radius::Medium);

        let (bg, border) = if self.disabled {
            (
                theme.colors.neutral_background_disabled,
                theme.colors.neutral_stroke_disabled,
            )
        } else if self.invalid {
            (
                theme.colors.neutral_background_1,
                // 与 Fluent 一致:无效态用较强的红,而不是浅底色。
                theme.colors.danger_foreground,
            )
        } else {
            (
                theme.colors.neutral_background_1,
                theme.colors.neutral_stroke_1,
            )
        };

        div()
            .id(gpui::ElementId::View(self.state.entity_id()))
            .flex()
            .items_center()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, size.padding_horizontal());
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            // 文本、光标、选区、IME 全部由 gpui-base 的输入引擎绘制。
            .child(BaseInput::new(&self.state))
    }
}
