//! Fluent 2 对话框。
//!
//! `gpui-base` 的 [`gpui_base::Dialog`] 已经是完整的模态实现:全屏遮罩、
//! 居中、焦点陷阱(`focus_trap`)、无障碍 `modal` 标记、Esc 与遮罩关闭、
//! 回调顺序。它甚至不需要宿主 —— `open` 时以 `absolute` 覆盖视口。
//!
//! 我们只负责 Fluent 的外观与内容结构:
//!
//! ```text
//! ┌─────────────────────────────┐  Surface:背景 + 8px 圆角 + shadow64 + 1px 描边
//! │ Title                       │  Subtitle2
//! │ Description / body          │  Body1
//! │                             │
//! │              [Cancel][OK]   │  Actions:右对齐
//! └─────────────────────────────┘
//! ```

use fluent_base::{
    ActiveTheme, BaseDialog, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
    padding_refinement,
};
use fluent_tokens::{Curve, Duration as MotionDuration, Radius, TextRole, Theme};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, ClickEvent, FontWeight, IntoElement,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, point,
    prelude::FluentBuilder as _, px,
};

type CloseHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Fluent 对话框。
#[derive(IntoElement)]
pub struct Dialog {
    open: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    body: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    on_close: Option<CloseHandler>,
}

impl Dialog {
    pub fn new() -> Self {
        Self {
            open: true,
            title: None,
            description: None,
            body: Vec::new(),
            actions: Vec::new(),
            on_close: None,
        }
    }

    /// 受控开合。调用方持有状态,关闭时通过 [`Dialog::on_close`] 收回。
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// 标题与描述之外的内容(表单、列表等)。
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body.push(body.into_any_element());
        self
    }

    /// 底部操作按钮,按加入顺序从右往左排列。
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Esc、遮罩点击或关闭按钮触发时调用。
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }
}

impl Default for Dialog {
    fn default() -> Self {
        Self::new()
    }
}

fn text(
    value: SharedString,
    role: TextRole,
    color: gpui::Hsla,
    theme: &Theme,
) -> impl IntoElement {
    let style = role.style();
    div()
        .font_family(theme.font_family)
        .text_size(px(style.size()))
        .line_height(px(style.line_height()))
        .font_weight(FontWeight::from(style.weight.value() as f32))
        .text_color(color)
        .child(value)
}

impl RenderOnce for Dialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::XLarge);
        let fg = theme.colors.neutral_foreground_1;

        let title = self.title.clone();
        let description = self.description.clone();

        let content = div()
            .flex()
            .flex_col()
            .style_with(|s| s.gap = fluent_base::gap_refinement(0.0, 8.0))
            .when_some(title, |this, title| {
                this.child(text(title, TextRole::Subtitle1, fg.hsla(), &theme))
            })
            .when_some(description, |this, description| {
                this.child(text(
                    description,
                    TextRole::Body1,
                    fg.hsla(),
                    &theme,
                ))
            })
            .children(self.body)
            .when(!self.actions.is_empty(), |this| {
                this.child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_end()
                        .style_with(|s| s.gap = fluent_base::gap_refinement(8.0, 0.0))
                        .children(self.actions),
                )
            });

        // 遮罩:overlay 色(light 下 black 40%)。
        // DialogBackdropMotion:遮罩淡入(250ms)。
        let backdrop = div()
            .size_full()
            .bg(theme.colors.background_overlay.hsla())
            .with_animation(
                "fluent-dialog-backdrop",
                Animation::new(std::time::Duration::from_millis(
                    MotionDuration::Gentle.ms(),
                ))
                .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                |el, delta| el.opacity(delta),
            )
            .into_any_element();

        // Fluent Surface:8px 圆角、1px 描边、shadow64。
        // 注意样式必须落在 popup 上,而不是 Dialog 本身 —— Dialog 的根是全屏
        // 定位容器,给它上背景会把整块视口涂满。
        let panel = div()
            .style_with(move |s| {
            s.background = Some(theme.colors.neutral_background_1.hsla().into());
            s.corner_radii = corners_refinement(radius);
            s.border_widths = border_refinement(1.0);
            // Fluent:1px 透明描边占位、padding 24、maxWidth 600。
            s.border_color = Some(fluent_tokens::Color::TRANSPARENT.hsla());
            s.padding = padding_refinement(24.0, 24.0);
            s.max_size.width = Some(px(600.0).into());
            s.box_shadow = Some(vec![
                BoxShadow {
                    color: theme.colors.shadow_key.hsla(),
                    offset: point(px(0.0), px(32.0)),
                    blur_radius: px(64.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
                BoxShadow {
                    color: theme.colors.shadow_ambient.hsla(),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(8.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
            ])
            })
            .child(content)
            // DialogSurfaceMotion:250ms 淡入 + 缩放(0.85→1)。gpui 的普通元素
            // 没有 transform,这里只能做淡入;缩放差异记录在 README。
            .with_animation(
                "fluent-dialog-surface",
                Animation::new(std::time::Duration::from_millis(
                    MotionDuration::Gentle.ms(),
                ))
                .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                |el, delta| el.opacity(delta),
            )
            .into_any_element();

        BaseDialog::new(cx)
            .open(self.open)
            .backdrop(backdrop)
            .popup(panel)
            .when_some(self.on_close, |this, handler| {
                this.on_close(move |event, window, cx| handler(event, window, cx))
            })
    }
}
