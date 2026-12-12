//! Fluent 2 数字输入(SpinButton)。
//!
//! 数字解析、步进、掩码、上下键都由 gpui-base 的 `NumberInput` 负责(它内部
//! 复用同一个输入引擎),这里只做 Fluent 外观。
//!
//! 与 React v9 的 `SpinButton`(`useSpinButtonStyles`)对齐:
//!
//! - 高度 small 24 / medium 32,左内边距 8 / 10,右侧步进列宽 24px(无右内边距);
//! - `appearance`:outline(默认)/ underline / filled-darker / filled-lighter;
//! - 描边 1px `colorNeutralStroke1`,底边 `colorNeutralStrokeAccessible`;
//! - 聚焦时底边 2px `colorCompoundBrandStroke`;invalid 未聚焦时描边
//!   `colorPaletteRedBorder2`;
//! - 步进按钮各占一半高、宽 24,文字 `colorNeutralForeground3`,
//!   hover `Foreground3Hover` + `SubtleBackgroundHover`,
//!   按下 `Foreground3Pressed` + `SubtleBackgroundPressed`。
//!
//! 因为底边要跟随焦点变化,组件是 Entity(Render),不是 RenderOnce。

use fluent_base::{
    ActiveTheme, BaseInput, BaseNumberInput, ColorExt, ControlSize, InputEditorStyle, InputState,
    StyleBuilderExt, border_refinement, corners_refinement, padding_refinement,
};
use fluent_tokens::TextRole;
use gpui::{
    AnimationExt as _, Entity, Focusable as _, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, StatefulInteractiveElement as _, Styled, Subscription,
    Window, div, px,
};
use fluent_tokens::Duration;

use crate::input_appearance::{self, InputAppearance};

/// Fluent 数字输入。
pub struct NumberInput {
    id: SharedString,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    appearance: InputAppearance,
    stepper: bool,
    /// 状态变化时让自身重绘(焦点、内容)。
    _observed: Subscription,
}

impl NumberInput {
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
            appearance: InputAppearance::Outline,
            stepper: true,
            _observed: observed,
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

    /// `appearance`:outline(默认)/ underline / filled-darker / filled-lighter。
    pub fn appearance(mut self, appearance: InputAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 是否显示增减按钮。关闭后仍可用上下键步进。
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }
}

/// 步进按钮外观:透明底、右侧圆角、hover/按下浮出浅底。
///
/// 按钮由 gpui-base 用 `flex_1` 平分右侧列高,所以这里不写死高度,只给宽度。
fn stepper_style(height: f32, radius: f32, increment: bool) -> impl FnOnce(&mut gpui::StyleRefinement) {
    move |s: &mut gpui::StyleRefinement| {
        s.background = Some(gpui::transparent_black().into());
        s.corner_radii = corners_refinement(0.0);
        if increment {
            s.corner_radii.top_right = Some(px(radius).into());
        } else {
            s.corner_radii.bottom_right = Some(px(radius).into());
        }
        s.size.width = Some(px(24.0).into());
        // small 的按钮只有 12px 高,medium 16px;row 由 flex 决定。
        s.min_size.height = Some(px(height).into());
    }
}

/// 增减按钮里的字形。颜色随它自己的 group hover 变化。
fn stepper_glyph(glyph: &'static str, color: Hsla, hover: Hsla, group: SharedString) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .text_color(color)
        .font_weight(FontWeight::from(600.0))
        .text_size(px(TextRole::Caption1.style().size()))
        .group_hover(group, move |mut s| {
            s.text.color = Some(hover);
            s
        })
        .child(glyph)
}

impl Render for NumberInput {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window) && !self.disabled;
        let frame = input_appearance::frame(
            &theme,
            self.appearance,
            self.disabled,
            self.invalid,
            focused,
        );
        let fg = if self.disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.neutral_foreground_1
        };
        let hover_border = input_appearance::hover_border(
            &theme,
            self.appearance,
            self.disabled,
            self.invalid,
            focused,
        );
        let hover_underline = input_appearance::hover_underline(
            &theme,
            self.appearance,
            self.disabled,
            self.invalid,
            focused,
        );

        self.state.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: fg.hsla(),
                muted_foreground: theme.colors.neutral_foreground_4.hsla(),
                background: frame.bg.hsla(),
                border: frame.border.hsla(),
                selection: theme.colors.text_selection(theme.is_high_contrast()).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });

        let muted = if self.disabled {
            theme.colors.neutral_foreground_disabled.hsla()
        } else {
            theme.colors.neutral_foreground_3.hsla()
        };
        let hover_fg = theme.colors.neutral_foreground_3_hover.hsla();
        let hover_bg = theme.colors.subtle_background_hover.hsla();
        let pressed_bg = theme.colors.subtle_background_pressed.hsla();
        let btn_radius = frame.radius;
        let btn_height = size.height() / 2.0;
        // SpinButton 的左右内边距不对称:左侧 8/10/12,右侧留给步进列。
        let left_padding = match size {
            ControlSize::Small => 8.0,
            ControlSize::Medium => 10.0,
            ControlSize::Large => 12.0,
        };

        let group: SharedString = format!("{}-number", self.id).into();
        let group_inc: SharedString = format!("{}-stepper-inc", self.id).into();
        let group_dec: SharedString = format!("{}-stepper-dec", self.id).into();
        let inc_group = group_inc.clone();
        let dec_group = group_dec.clone();

        let mut root = div()
            .id(gpui::ElementId::Name(self.id.clone()))
            .relative()
            .flex()
            .group(group.clone())
            .style_with(move |s| {
                s.background = Some(frame.bg.hsla().into());
                s.border_widths = border_refinement(frame.border_width);
                s.border_color = Some(frame.border.hsla());
                s.corner_radii = corners_refinement(frame.radius);
                s.padding = padding_refinement(0.0, left_padding);
                s.padding.right = Some(px(0.0).into());
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(gpui::relative(1.0).into());
            });

        if let Some(color) = hover_border {
            root = root.hover(move |mut s| {
                s.border_color = Some(color.hsla());
                s
            });
        }

        root = root.child(
            // 必须 size_full + input():文本区由调用方提供编辑器元素。
            // 不能再套 InputBase:NumberInput 内部已经有一个。
            BaseNumberInput::new(&self.state)
                .size_full()
                .stepper(self.stepper)
                .input(BaseInput::new(&self.state))
                .decrement_button(move |button| {
                    button
                        .group(dec_group.clone())
                        .style_with(stepper_style(btn_height, btn_radius, false))
                        .hover(move |mut s| {
                            s.background = Some(hover_bg.into());
                            s
                        })
                        .active(move |mut s| {
                            s.background = Some(pressed_bg.into());
                            s
                        })
                        .child(stepper_glyph("−", muted, hover_fg, dec_group.clone()))
                })
                .increment_button(move |button| {
                    button
                        .group(inc_group.clone())
                        .style_with(stepper_style(btn_height, btn_radius, true))
                        .hover(move |mut s| {
                            s.background = Some(hover_bg.into());
                            s
                        })
                        .active(move |mut s| {
                            s.background = Some(pressed_bg.into());
                            s
                        })
                        .child(stepper_glyph("+", muted, hover_fg, inc_group.clone()))
                }),
        );

        // 静态底边(outline/underline):1px,hover 时变深。
        if let Some((color, underline_height)) = frame.base_underline {
            let mut bar = div().absolute();
            if let Some(hover) = hover_underline {
                bar = bar.group_hover(group.clone(), move |mut s| {
                    s.background = Some(hover.hsla().into());
                    s
                });
            }
            root = root.child(bar.style_with(move |s| {
                s.inset.left = Some(px(0.0).into());
                s.inset.right = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
                s.size.height = Some(px(underline_height).into());
                s.background = Some(color.hsla().into());
            }));
        }

        // 聚焦的 2px 品牌强调条:spring 从中心展开/收回(200ms,同 Input)。
        if !self.disabled {
            let brand = theme.colors.compound_brand_stroke;
            let focus_target = if focused { 1.0 } else { 0.0 };
            let bar_id = gpui::ElementId::Name(format!("{}-focus-underline", self.id).into());
            root = root.child(
                div()
                    .absolute()
                    .with_spring(
                        bar_id,
                        gpui::SpringAnimation::new(fluent_base::spring_with_damping(
                            Duration::Normal,
                            1.0,
                        ))
                        .to(focus_target),
                        move |el, value| {
                            let f = 0.5 * (1.0 - value);
                            el.style_with(move |s| {
                                s.inset.left = Some(gpui::relative(f).into());
                                s.inset.right = Some(gpui::relative(f).into());
                                s.inset.bottom = Some(px(0.0).into());
                                s.size.height = Some(px(2.0).into());
                                s.background = Some(brand.hsla().into());
                            })
                        },
                    ),
            );
        }

        root
    }
}
