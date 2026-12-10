//! Fluent 2 验证码输入。
//!
//! **Fluent 2 本身没有 OTP 组件**(React v9 与 WinUI 3 都没有),所以这里没有
//! 上游可对照,按通用输入框规则自定:
//!
//! `gpui_base::OtpInput` 只是容器(焦点 + 键盘处理),每个格子由调用方绘制 ——
//! 所以这里画 N 个等宽格子:
//!
//! - 40×48、4px 圆角、1px `colorNeutralStroke1` 描边;
//! - 当前输入格用 2px 品牌色描边(与输入框的聚焦规则一致);
//! - 已填字符用 Body2、居中。

use fluent_base::{
    ActiveTheme, BaseOtpInput, ColorExt, OtpState, StyleBuilderExt, border_refinement,
    corners_refinement,
};
use fluent_tokens::{Radius, TextRole};
use gpui::{
    App, Entity, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};

/// Fluent 验证码输入。
#[derive(IntoElement)]
pub struct OtpInput {
    id: SharedString,
    state: Entity<OtpState>,
    disabled: bool,
}

impl OtpInput {
    pub fn new(id: impl Into<SharedString>, state: Entity<OtpState>) -> Self {
        Self {
            id: id.into(),
            state,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for OtpInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Medium);

        // cursor_visible 已经包含"有焦点 + 闪烁相位"的判断,不需要再读私有的
        // focus_handle。
        let (len, chars, cursor_visible) = {
            let state = self.state.read(cx);
            (
                state.len(),
                state.value().chars().collect::<Vec<_>>(),
                state.cursor_visible(cx),
            )
        };
        let _ = window;

        let role = TextRole::Body2.style();
        let border = theme.colors.neutral_stroke_1;
        let active = theme.colors.brand_stroke_1;
        let text = if self.disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.neutral_foreground_1
        };
        let family = theme.font_family;
        let fill = theme.colors.neutral_background_1;

        let cells = (0..len).map(|index| {
            let ch = chars.get(index).copied().unwrap_or(' ');
            // 当前输入位置:有焦点、光标可见、且这一格是下一个待填的。
            let is_active = cursor_visible && index == chars.len();

            div()
                .flex()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    s.background = Some(fill.hsla().into());
                    s.border_widths = border_refinement(if is_active { 2.0 } else { 1.0 });
                    s.border_color = Some(if is_active { active.hsla() } else { border.hsla() });
                    s.corner_radii = corners_refinement(radius);
                    s.size.width = Some(px(40.0).into());
                    s.size.height = Some(px(48.0).into());
                })
                .child(
                    div()
                        .font_family(family)
                        .text_size(px(role.size()))
                        .line_height(px(role.line_height()))
                        .font_weight(FontWeight::from(role.weight.value() as f32))
                        .text_color(text.hsla())
                        .child(ch.to_string()),
                )
        });

        let _ = &self.id;
        BaseOtpInput::new(&self.state)
            .disabled(self.disabled)
            .flex()
            .flex_row()
            .style_with(|s| s.gap = fluent_base::gap_refinement(8.0, 0.0))
            .children(cells)
    }
}
