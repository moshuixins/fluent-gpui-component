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
//! | `appearance` | outline(默认)/ filled-darker / filled-lighter |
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
use gpui::{
    AnimationExt as _, Entity, Focusable as _, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use fluent_tokens::Duration;

use crate::input_appearance::{self, InputAppearance};

/// Fluent 多行文本域。
pub struct Textarea {
    /// 外层容器 id。同一窗口内必须唯一。
    id: SharedString,
    state: Entity<TextareaState>,
    rows: Option<usize>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    appearance: InputAppearance,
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
            appearance: InputAppearance::Outline,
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

    /// `appearance`:outline(默认)/ filled-darker / filled-lighter。
    ///
    /// Fluent 的 Textarea 没有 underline;传 Underline 会得到无描边的透明框。
    pub fn appearance(mut self, appearance: InputAppearance) -> Self {
        self.appearance = appearance;
        self
    }
}

impl Render for Textarea {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        // Fluent:minHeight 40/52/64,垂直 padding 4/6/8,水平 8/12/14。
        let (vertical_padding, horizontal_padding, min_height, max_height) = match self.size {
            ControlSize::Small => (4.0, 8.0, 40.0, 200.0),
            ControlSize::Medium => (6.0, 12.0, 52.0, 260.0),
            ControlSize::Large => (8.0, 14.0, 64.0, 320.0),
        };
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

        // 显式 rows 时按实测行高(gpui-base 内部约 30px)覆盖。
        let line_height = 30.0;
        let height = self
            .rows
            .map(|rows| rows as f32 * line_height + (vertical_padding + frame.border_width) * 2.0)
            .unwrap_or(min_height);

        // 投影编辑器样式(默认全透明,必须显式给值)。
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

        let state_for_click = self.state.clone();
        let group: SharedString = format!("{}-textarea", self.id).into();

        let mut root = InputBase::new(gpui::ElementId::Name(self.id.clone()))
            .semantic_owner(self.state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .relative()
            .group(group.clone())
            .style_with(move |s| {
                s.background = Some(frame.bg.hsla().into());
                s.border_widths = border_refinement(frame.border_width);
                s.border_color = Some(frame.border.hsla());
                s.corner_radii = corners_refinement(frame.radius);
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
            });

        if let Some(color) = hover_border {
            root = root.hover(move |mut s| {
                s.border_color = Some(color.hsla());
                s
            });
        }

        root = root.child(BaseTextarea::new(&self.state));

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
