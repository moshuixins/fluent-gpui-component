//! Fluent 2 多行文本域。
//!
//! 与 [`crate::TextInput`] 同构:外层 `InputBase`(唯一 id、焦点、禁用、padding
//! 点击转发),内部是 gpui-base 的多行编辑引擎 `Textarea`。选区、光标、滚动、
//! IME 全部由上游负责。
//!
//! 属性按 Fluent 文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `rows` | 初始可见行数(默认 3) |
//! | `resize` | none(默认)/ vertical — 是否允许纵向拖拽(暂以固定高度实现) |
//! | `size` | 控件尺寸 |

use fluent_base::{
    ActiveTheme, BaseTextarea, ColorExt, ControlSize, InputBase, InputEditorStyle,
    StyleBuilderExt, TextareaState, border_refinement, corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    App, Entity, Focusable as _, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString,
    Window, prelude::FluentBuilder as _, px,
};

/// Fluent 多行文本域。
#[derive(IntoElement)]
pub struct Textarea {
    /// 外层容器 id。同一窗口内必须唯一。
    id: SharedString,
    state: Entity<TextareaState>,
    rows: usize,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
}

impl Textarea {
    pub fn new(id: impl Into<SharedString>, state: Entity<TextareaState>) -> Self {
        Self {
            id: id.into(),
            state,
            rows: 3,
            disabled: false,
            invalid: false,
            size: ControlSize::Medium,
        }
    }

    /// 初始可见行数。
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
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

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Medium);
        let vertical_padding = 8.0;
        let border = 1.0;
        // gpui-base 的输入引擎没有对外暴露行高设置,内部行高比 Body1 的 20px 高
        // (实测 76px 只放下 2 行,即每行约 30px)。按这个值算才与实际渲染一致。
        let line_height = 30.0;
        let height = self.rows as f32 * line_height + (vertical_padding + border) * 2.0;

        let (bg, border, fg) = if self.disabled {
            (
                theme.colors.neutral_background_disabled,
                theme.colors.neutral_stroke_disabled,
                theme.colors.neutral_foreground_disabled,
            )
        } else if self.invalid {
            (
                theme.colors.neutral_background_1,
                theme.colors.danger_foreground,
                theme.colors.neutral_foreground_1,
            )
        } else {
            (
                theme.colors.neutral_background_1,
                theme.colors.neutral_stroke_1,
                theme.colors.neutral_foreground_1,
            )
        };

        // 投影编辑器样式(默认全透明,必须显式给值)。
        self.state.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: fg.hsla(),
                muted_foreground: theme.colors.neutral_foreground_4.hsla(),
                background: bg.hsla(),
                border: border.hsla(),
                selection: theme.colors.brand_background.alpha(0.35).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });

        let focus_handle = self.state.read(cx).focus_handle(cx).clone();
        let focused = focus_handle.is_focused(window);
        let state_for_click = self.state.clone();

        InputBase::new(gpui::ElementId::Name(self.id.clone()))
            .semantic_owner(self.state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(vertical_padding, self.size.padding_horizontal());
                s.size.height = Some(px(height).into());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            .when(!self.disabled, |this| {
                this.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        state_for_click.update(cx, |state, cx| {
                            if !state.focus_handle(cx).is_focused(window) {
                                state.focus(window, cx);
                            }
                        });
                        window.prevent_default();
                    }
                })
            })
            .child(BaseTextarea::new(&self.state))
    }
}
