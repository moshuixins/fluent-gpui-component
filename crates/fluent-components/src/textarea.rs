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
//! | `size` | small / medium(默认)/ large |
//!
//! 尺寸与 React v9 (`useTextareaStyles`) 对齐:
//! minHeight 40/52/64,maxHeight 200/260/320,
//! padding 垂直 4/6/8、水平 8/12/14。
//!
//! 焦点底边是 2px `colorCompoundBrandStroke`(invalid 时也一样);未聚焦的
//! invalid 底边/描边用 `colorPaletteRedBorder2`。这要求组件随焦点重绘,
//! 所以是 Entity(Render)而不是 RenderOnce。

use fluent_base::{
    ActiveTheme, BaseTextarea, ColorExt, ControlSize, InputBase, InputEditorStyle,
    StyleBuilderExt, TextareaState, border_refinement, corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    Entity, Focusable as _, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};

/// Fluent 多行文本域。
pub struct Textarea {
    /// 外层容器 id。同一窗口内必须唯一。
    id: SharedString,
    state: Entity<TextareaState>,
    rows: Option<usize>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    /// 状态变化时让自身重绘(焦点、内容)。
    _observed: Subscription,
}

impl Textarea {
    pub fn new(
        id: impl Into<SharedString>,
        state: Entity<TextareaState>,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let observed = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            id: id.into(),
            state,
            rows: None,
            disabled: false,
            invalid: false,
            size: ControlSize::Medium,
            _observed: observed,
        }
    }

    /// 显式按行数定高。不设置时用 Fluent 的 minHeight(40/52/64 按尺寸)。
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Some(rows.max(1));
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

impl Render for Textarea {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Medium);
        // Fluent:minHeight 40/52/64,垂直 padding 4/6/8,水平 8/12/14。
        let (vertical_padding, horizontal_padding, min_height, max_height) = match self.size {
            ControlSize::Small => (4.0, 8.0, 40.0, 200.0),
            ControlSize::Medium => (6.0, 12.0, 52.0, 260.0),
            ControlSize::Large => (8.0, 14.0, 64.0, 320.0),
        };
        let border = 1.0;
        // 显式 rows 时按实测行高(gpui-base 内部约 30px)覆盖。
        let line_height = 30.0;
        let height = self
            .rows
            .map(|rows| rows as f32 * line_height + (vertical_padding + border) * 2.0)
            .unwrap_or(min_height);

        let (bg, border_color, fg) = if self.disabled {
            (
                theme.colors.neutral_background_disabled,
                theme.colors.neutral_stroke_disabled,
                theme.colors.neutral_foreground_disabled,
            )
        } else if self.invalid {
            (
                theme.colors.neutral_background_1,
                theme.colors.danger_border_2,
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
                border: border_color.hsla(),
                selection: theme.colors.brand_background.alpha(0.35).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });

        let focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !self.disabled;

        // 底部强调线:聚焦 2px 品牌色;未聚焦 invalid 用红;其余可访问描边色。
        let (underline_color, underline_height) = if self.disabled {
            (theme.colors.neutral_stroke_disabled, 1.0)
        } else if focused {
            (theme.colors.compound_brand_stroke, 2.0)
        } else if self.invalid {
            (theme.colors.danger_border_2, 1.0)
        } else {
            (theme.colors.neutral_stroke_accessible, 1.0)
        };

        let state_for_click = self.state.clone();

        InputBase::new(gpui::ElementId::Name(self.id.clone()))
            .semantic_owner(self.state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .relative()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border_color.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(vertical_padding, horizontal_padding);
                s.size.height = Some(px(height).into());
                s.max_size.height = Some(px(max_height).into());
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
            // 强调线贴在底边内侧,盖住外框的 1px 底边。
            .child(div().absolute().style_with(move |s| {
                s.inset.left = Some(px(0.0).into());
                s.inset.right = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
                s.size.height = Some(px(underline_height).into());
                s.background = Some(underline_color.hsla().into());
            }))
    }
}
