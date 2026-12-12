//! Fluent 2 文本输入框。
//!
//! 编辑内核复用 `gpui-base`(rope、光标、选区、鼠标定位、IME、撤销),这里负责
//! Fluent 的外观。
//!
//! 属性:size、appearance(outline / underline / filled-darker / filled-lighter)、
//! disabled、invalid。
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
//! `input_type` 对应 Fluent `type`:password 启用 gpui-base 的字符遮蔽,
//! 其余类型保留语义标识(gpui 没有浏览器原生键盘/校验)。
//!
//! 强调线要跟随焦点变化。焦点是 `InputState` 内部状态,`RenderOnce` 的父级不会
//! 因为输入框获得焦点而重绘,所以这里用 `observe(&state)` 让组件在状态变化时
//! 自行重绘。

use fluent_base::{
    ActiveTheme, BaseInput, ColorExt, ControlSize, InputBase, InputEditorStyle, InputState,
    StyleBuilderExt, border_refinement, corners_refinement, padding_refinement,
};
use crate::icon::{Icon, IconName};
use crate::input_appearance::{self, InputAppearance};
use gpui::{
    AnimationExt as _, AnyElement, App, Entity, Focusable as _, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use fluent_tokens::Duration;

/// 输入类型。对应 Fluent `TextInput` 的 `type`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextInputType {
    #[default]
    Text,
    Email,
    Password,
    Number,
    Search,
    Tel,
    Url,
}

/// Fluent 输入框。
pub struct TextInput {
    /// 外层容器 id。**同一窗口内必须唯一** —— 它是输入元素的 id 命名空间边界。
    id: SharedString,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
    appearance: InputAppearance,
    input_type: TextInputType,
    content_before: Option<AnyElement>,
    content_after: Option<AnyElement>,
    /// SearchBox 模式:自动显示搜索图标与清除按钮。
    search: bool,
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
            appearance: InputAppearance::Outline,
            input_type: TextInputType::Text,
            content_before: None,
            content_after: None,
            search: false,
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

    /// `appearance`:outline(默认)/ underline / filled-darker / filled-lighter。
    pub fn appearance(mut self, appearance: InputAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 输入类型(对应 Fluent `type`)。`Password` 会启用字符遮蔽;
    /// Email/Number/Search/Tel/Url 保留语义类型,键盘与校验由调用方处理
    /// (gpui 没有原生 `<input type>` 的浏览器行为)。
    pub fn input_type(mut self, input_type: TextInputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// 输入框左侧内容(图标、前缀)。Fluent 的 `contentBefore`。
    pub fn content_before(mut self, content: impl IntoElement) -> Self {
        self.content_before = Some(content.into_any_element());
        self
    }

    /// 输入框右侧内容(图标、单位)。Fluent 的 `contentAfter`。
    pub fn content_after(mut self, content: impl IntoElement) -> Self {
        self.content_after = Some(content.into_any_element());
        self
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        render_text_input(self, window, cx)
    }
}

/// TextInput / SearchBox 共用的渲染。
pub(crate) fn render_text_input(
    input: &mut TextInput,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
        let masked = input.input_type == TextInputType::Password;
        if input.state.read(cx).presentation().is_masked() != masked {
            input
                .state
                .update(cx, |state, cx| state.set_masked(masked, window, cx));
        }
        let theme = *cx.theme();
        let size = input.size;
        let focused = input.state.read(cx).focus_handle(cx).is_focused(window) && !input.disabled;
        let frame = input_appearance::frame(
            &theme,
            input.appearance,
            input.disabled,
            input.invalid,
            focused,
        );
        let fg = if input.disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.neutral_foreground_1
        };
        let hover_border = input_appearance::hover_border(
            &theme,
            input.appearance,
            input.disabled,
            input.invalid,
            focused,
        );
        let hover_underline = input_appearance::hover_underline(
            &theme,
            input.appearance,
            input.disabled,
            input.invalid,
            focused,
        );

        input.state.update(cx, |state, _| {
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

        let state_for_click = input.state.clone();
        let group: SharedString = format!("{}-input", input.id).into();
        // Fluent:没有前后内容时用合并 padding(8/12/18);有内容时 root 用
        // 6/10/12,编辑器侧再补 2/2/6,内容与编辑器之间 gap 2。
        let search = input.search;
        let has_content = search || input.content_before.is_some() || input.content_after.is_some();
        let (combined_h, root_h, input_h) = match size {
            ControlSize::Small => (8.0, 6.0, 2.0),
            ControlSize::Medium => (12.0, 10.0, 2.0),
            ControlSize::Large => (18.0, 12.0, 6.0),
        };
        // SearchBox 的左右内边距是 6/8/10,编辑器再补 4。
        let search_padding = match size {
            ControlSize::Small => 6.0,
            ControlSize::Medium => 8.0,
            ControlSize::Large => 10.0,
        };
        let horizontal_padding = if search {
            search_padding
        } else if has_content {
            root_h
        } else {
            combined_h
        };
        let editor_pad = if search { 4.0 } else { input_h };
        let icon_size = match size {
            ControlSize::Small => 16.0,
            ControlSize::Medium => 20.0,
            ControlSize::Large => 24.0,
        };
        let content_color = if input.disabled {
            theme.colors.neutral_foreground_disabled
        } else {
            theme.colors.neutral_foreground_3
        };

        let dismiss = if search {
            !input.disabled && !input.state.read(cx).value().is_empty()
        } else {
            false
        };
        let before_content = if search {
            Some(
                Icon::new(IconName::Search)
                    .size(icon_size)
                    .color(content_color)
                    .into_any_element(),
            )
        } else {
            input.content_before.take()
        };
        let after_content = if search {
            dismiss.then(|| {
                let state = input.state.clone();
                let hover = theme.colors.neutral_foreground_3_hover;
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(px(icon_size))
                    .text_color(content_color.hsla())
                    .hover(move |mut s| {
                        s.text.color = Some(hover.hsla());
                        s
                    })
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        state.update(cx, |state, cx| state.set_value("", window, cx));
                        window.prevent_default();
                    })
                    .child(
                        Icon::new(IconName::Dismiss)
                            .size(icon_size)
                            .color(content_color),
                    )
                    .into_any_element()
            })
        } else {
            input.content_after.take()
        };

        let mut root = InputBase::new(gpui::ElementId::Name(input.id.clone()))
            .semantic_owner(input.state.entity_id())
            .focused(focused)
            .disabled(input.disabled)
            .relative()
            .flex()
            .group(group.clone())
            .style_with(move |s| {
                s.background = Some(frame.bg.hsla().into());
                s.border_widths = border_refinement(frame.border_width);
                s.border_color = Some(frame.border.hsla());
                s.corner_radii = corners_refinement(frame.radius);
                s.padding = padding_refinement(0.0, horizontal_padding);
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(gpui::relative(1.0).into());
                if search {
                    s.max_size.width = Some(px(468.0).into());
                }
            })
            .when(!input.disabled, |this| {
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

        root = root
            .when(has_content, |this| {
                let gap = if search { 0.0 } else { 2.0 };
                this.style_with(move |s| s.gap = fluent_base::gap_refinement(gap, 0.0))
            })
            .when_some(before_content, |this, content| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .text_size(px(icon_size))
                        .text_color(content_color.hsla())
                        .child(content),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .when(has_content, |this| {
                        this.style_with(move |s| {
                            s.padding.left = Some(px(editor_pad).into());
                            s.padding.right = Some(px(editor_pad).into());
                        })
                    })
                    .child(BaseInput::new(&input.state)),
            )
            .when_some(after_content, |this, content| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .text_size(px(icon_size))
                        .text_color(content_color.hsla())
                        .child(content),
                )
            });

        // 静态底边(outline/underline):1px,hover 时变深。
        if let Some((color, height)) = frame.base_underline {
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
                s.size.height = Some(px(height).into());
                s.background = Some(color.hsla().into());
            }));
        }

        // 聚焦的 2px 品牌强调条:spring 驱动左右 inset,从中心展开/收回,
        // 对应 Fluent 的 transform: scaleX(0→1) 200ms curveDecelerateMid。
        if !input.disabled {
            let brand = theme.colors.compound_brand_stroke;
            let focus_target = if focused { 1.0 } else { 0.0 };
            let bar_id = gpui::ElementId::Name(format!("{}-focus-underline", input.id).into());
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

        root.into_any_element()
}

/// Fluent 搜索框。
///
/// 在 `Input` 基础上加搜索图标与清除按钮(值非空时出现),外观/尺寸与
/// `Input` 一致;最大宽 468px。点击清除按钮会清空 `InputState`。
///
/// 搜索与清除使用 Fluent `Search` / `Dismiss` 图标。
pub struct SearchBox {
    inner: TextInput,
}

impl SearchBox {
    pub fn new(
        id: impl Into<SharedString>,
        state: Entity<InputState>,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let observed = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            inner: TextInput {
                id: id.into(),
                state,
                disabled: false,
                invalid: false,
                size: ControlSize::Medium,
                appearance: InputAppearance::Outline,
                input_type: TextInputType::Search,
                content_before: None,
                content_after: None,
                search: true,
                _observed: observed,
            },
        }
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.inner.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner.disabled = disabled;
        self
    }

    pub fn appearance(mut self, appearance: InputAppearance) -> Self {
        self.inner.appearance = appearance;
        self
    }
}

impl Render for SearchBox {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        render_text_input(&mut self.inner, window, cx)
    }
}
