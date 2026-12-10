//! Fluent 2 数字输入。
//!
//! 数字解析、步进、掩码、上下键都由 gpui-base 的 `NumberInput` 负责(它内部
//! 复用同一个输入引擎),这里只做 Fluent 外观:
//!
//! - 外框仍是 `InputBase`(唯一 id、焦点、禁用);
//! - 增减按钮通过它的装饰器改成本库的 Fluent 小按钮。

use fluent_base::{
    ActiveTheme, BaseInput, BaseNumberInput, ColorExt, ControlSize, InputEditorStyle, InputState,
    StyleBuilderExt, border_refinement, corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    App, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, px,
};

/// Fluent 数字输入。
#[derive(IntoElement)]
pub struct NumberInput {
    id: SharedString,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    stepper: bool,
}

impl NumberInput {
    pub fn new(id: impl Into<SharedString>, state: Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state,
            disabled: false,
            invalid: false,
            size: ControlSize::Medium,
            stepper: true,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// 是否显示增减按钮。关闭后仍可用上下键步进。
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }
}

/// 增减按钮的 Fluent 外观:透明底,hover 浮出浅底,方形圆角。
fn stepper_style(color: Hsla, hover: Hsla, radius: f32) -> impl FnOnce(&mut gpui::StyleRefinement) {
    move |s: &mut gpui::StyleRefinement| {
        s.background = Some(gpui::transparent_black().into());
        s.corner_radii = corners_refinement(radius);
        s.size.width = Some(px(24.0).into());
        s.size.height = Some(px(24.0).into());
        let _ = (color, hover);
    }
}


/// 增减按钮里的字形。
fn stepper_glyph(glyph: &'static str, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .text_color(color)
        .font_weight(FontWeight::from(600.0))
        .child(glyph)
}

impl RenderOnce for NumberInput {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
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

        // 注意:这里**不能**用 InputBase。NumberInput 自己就是完整的输入控件
        // (自带焦点与键盘),再套一层输入框架会互相干扰 —— 表现为什么都不渲染。
        // InputBase 只用于裸的 Input(那是引擎需要外框的情况)。
        let muted = theme.colors.neutral_foreground_2.hsla();
        let hover = theme.colors.subtle_background_hover.hsla();
        let btn_radius = radius;

        div()
            .id(gpui::ElementId::Name(self.id.clone()))
            .flex()
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, self.size.input_padding_horizontal());
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            .child(
                // 必须 size_full:按钮与文本区都在它内部,不撑满会被压成零宽。
                // 还必须有 .input():NumberInput 的文本区由调用方提供编辑器元素,
                // 不传就是空壳 —— 表现为什么都不显示(没有数字也没有按钮)。
                BaseNumberInput::new(&self.state)
                    .size_full()
                    .stepper(self.stepper)
                    .input(BaseInput::new(&self.state))
                    .decrement_button(move |button| {
                        // 装饰器只改样式;按钮内容(字形)必须我们自己给,
                        // 否则是一个空的透明块 —— 看起来就是"没有增减按钮"。
                        button
                            .style_with(stepper_style(muted, hover, btn_radius))
                            .child(stepper_glyph("−", muted))
                    })
                    .increment_button(move |button| {
                        button
                            .style_with(stepper_style(muted, hover, btn_radius))
                            .child(stepper_glyph("+", muted))
                    }),
            )
    }
}
