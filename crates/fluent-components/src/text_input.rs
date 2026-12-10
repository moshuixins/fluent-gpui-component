//! Fluent 2 文本输入框。
//!
//! 编辑内核复用 `gpui-base`(rope、光标、选区、鼠标定位、IME、撤销),这里负责
//! Fluent 的外观。
//!
//! ### 底部强调线(这是 Fluent 2 的关键特征)
//!
//! Fluent 的 TextField 不是"聚焦时整圈换色",而是:
//!
//! - 未聚焦:四边 1px `colorNeutralStroke1`,**底边**用更深的
//!   `colorNeutralStrokeAccessible`;
//! - 聚焦:**底边加粗到 2px 并转为品牌色** `colorBrandStroke1`,其余三边不变。
//!
//! gpui 的 `border_color` 只有单色,做不了"只有底边不同",所以底边单独用一个
//! 绝对定位的覆盖条来画。
//!
//! ### 为什么是 Entity 而不是 RenderOnce
//!
//! 强调线要跟随焦点变化。焦点是 `InputState` 内部状态,`RenderOnce` 的父级不会
//! 因为输入框获得焦点而重绘,所以这里用 `observe(&state)` 让组件在状态变化时
//! 自行重绘。

use fluent_base::{
    ActiveTheme, BaseInput, ColorExt, ControlSize, InputBase, InputEditorStyle, InputState,
    StyleBuilderExt, border_refinement, corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    Entity, Focusable as _, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};

/// Fluent 输入框。
pub struct TextInput {
    /// 外层容器 id。**同一窗口内必须唯一** —— 它是输入元素的 id 命名空间边界。
    id: SharedString,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    /// 状态变化时让自身重绘(焦点、内容、选区)。
    _observed: Subscription,
}

impl TextInput {
    pub fn new(
        id: impl Into<SharedString>,
        state: Entity<InputState>,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let observed = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            id: id.into(),
            state,
            disabled: false,
            invalid: false,
            size: ControlSize::Medium,
            _observed: observed,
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

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let radius = theme.radius(Radius::Medium);

        let (bg, border, fg) = if self.disabled {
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

        let focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !self.disabled;

        // 底部强调线:
        // - 聚焦时永远是 2px `colorCompoundBrandStroke`(invalid 也如此);
        // - 未聚焦且 invalid 时是 1px `colorPaletteRedBorder2`;
        // - 其余 1px `colorNeutralStrokeAccessible`。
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
            .flex()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, size.input_padding_horizontal());
                s.size.height = Some(px(size.height()).into());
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
            .child(
                div()
                    .relative()
                    .flex_1()
                    .child(BaseInput::new(&self.state)),
            )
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
