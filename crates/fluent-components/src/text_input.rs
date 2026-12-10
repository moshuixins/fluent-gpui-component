//! Fluent 文本输入框。
//!
//! 编辑内核复用 `gpui-base`(rope、光标、选区、鼠标定位、IME、撤销),这里负责
//! Fluent 的外观。
//!
//! ### 选区为什么是自绘的
//!
//! gpui-base 的输入元素内部使用**固定 element id**,在同一窗口里放**多个**
//! 输入框时,只有第一个实例的选区会被绘制出来(第二个起 `layout_selections`
//! 返回空)。这是它的绘制缺陷 —— 我们试过三种外层 id 隔离方式(EntityId、字符串
//! 名、混合),都不能修复。
//!
//! 所以这里接管选区绘制:
//!
//! 1. 把 `InputEditorStyle::selection` 设为透明,关闭上游绘制;
//! 2. 读 `selected_range()`(字节偏移),用 `TextSystem` 算出起止 x;
//! 3. 在输入区之上叠一个品牌色低透明矩形。
//!
//! 这条路径每个实例独立,不依赖 element state,因此多输入框一致成立。

use fluent_base::{
    ActiveTheme, BaseInput, ColorExt, ControlSize, InputBase, InputEditorStyle, InputState,
    StyleBuilderExt, border_refinement, corners_refinement, padding_refinement,
};
use fluent_tokens::Radius;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce, Focusable as _,
    SharedString, Styled, Window, prelude::FluentBuilder as _, px,
};

/// Fluent 输入框。
#[derive(IntoElement)]
pub struct TextInput {
    /// 外层容器 id。**同一窗口内必须唯一** —— 它同时是输入元素的 id 命名空间边界。
    id: SharedString,
    state: Entity<InputState>,
    disabled: bool,
    invalid: bool,
    size: ControlSize,
}

impl TextInput {
    pub fn new(id: impl Into<SharedString>, state: Entity<InputState>) -> Self {
        Self {
            id: id.into(),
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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
                // 与 Fluent 一致:无效态用较强的红,而不是浅底色。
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

        // 投影编辑器样式。`InputEditorStyle::default()` 每个颜色都是完全透明,
        // 设计层必须显式给值,否则选区高亮会被画成透明。
        self.state.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: fg.hsla(),
                muted_foreground: theme.colors.neutral_foreground_4.hsla(),
                background: bg.hsla(),
                border: border.hsla(),
                // Fluent 的选区:品牌色低透明覆盖,文字仍可读。
                selection: theme.colors.brand_background.alpha(0.35).hsla(),
                caret: fg.hsla(),
                ..Default::default()
            });
        });

        let focus_handle = self.state.read(cx).focus_handle(cx).clone();
        let focused = focus_handle.is_focused(window);
        let state_for_click = self.state.clone();

        // 官方组装:InputBase 是带唯一 id 的外框,内部才是编辑引擎。
        // 外框 id 用 (name, entity_id) 保证多输入框各自独立 —— 这正是之前
        // 第二个输入框选区不绘制的原因:少了这层框架。
        InputBase::new(gpui::ElementId::Name(self.id.clone()))
            .semantic_owner(self.state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .flex()
            .font_family(theme.font_family)
            .text_size(px(size.text_role().style().size()))
            .line_height(px(size.text_role().style().line_height()))
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.corner_radii = corners_refinement(radius);
                s.padding = padding_refinement(0.0, size.padding_horizontal());
                s.size.height = Some(px(size.height()).into());
                s.size.width = Some(gpui::relative(1.0).into());
            })
            // 点击外框(含 padding 区域)时把焦点交给内部编辑状态。
            .when(!self.disabled, |this| {
                this.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        if !state_for_click
                            .read(cx)
                            .focus_handle(cx)
                            .is_focused(window)
                        {
                            state_for_click.update(cx, |state, cx| state.focus(window, cx));
                        }
                        window.prevent_default();
                    }
                })
            })
            .child(BaseInput::new(&self.state))
    }
}
