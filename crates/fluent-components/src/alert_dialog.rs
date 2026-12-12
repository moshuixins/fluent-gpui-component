//! Fluent 2 警告对话框。
//!
//! 与 [`crate::Dialog`] 的区别来自 Fluent 规范:
//! - 语义角色是 `alertdialog`(读屏器会立即播报,而不是等焦点进入);
//! - **点遮罩不能关闭** —— 用户必须显式选择一个动作;
//! - 只有两个动作:确认与取消,且确认通常是危险色。
//!
//! 这些行为都由 `gpui_base::AlertDialog` 提供(`role=AlertDialog` +
//! `close_on_backdrop_press(false)` + `on_ok`/`on_cancel` 决策),我们只做外观。

use fluent_base::{
    ActiveTheme, BaseAlertDialog, ColorExt, StyleBuilderExt, border_refinement, corners_refinement,
    gap_refinement, padding_refinement,
};
use fluent_tokens::{Curve, Duration as MotionDuration, Radius, TextRole, Theme};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight,
    IntoElement, InteractiveElement as _, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, point, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::dialog::{OverlayVisualState, overlay_visibility};

type CloseHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Fluent 警告对话框。
#[derive(IntoElement)]
pub struct AlertDialog {
    open: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    body: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    on_close: Option<CloseHandler>,
}

impl AlertDialog {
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

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body.push(body.into_any_element());
        self
    }

    /// 底部动作。第一个通常是取消,第二个是确认。
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }
}

impl Default for AlertDialog {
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

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let visual = window
            .use_keyed_state(
                ElementId::Name("fluent-alert-dialog-visual".into()),
                cx,
                |_, _| {
                    Rc::new(RefCell::new(OverlayVisualState {
                        visible: self.open,
                        closing: false,
                        generation: 0,
                    }))
                },
            )
            .read(cx)
            .clone();
        let (visible, closing, generation) = overlay_visibility(
            &visual,
            self.open,
            std::time::Duration::from_millis(MotionDuration::Gentle.ms()),
            window,
            cx,
        );
        let radius = theme.radius(Radius::XLarge);
        let fg = theme.colors.neutral_foreground_1;

        let title = self.title.clone();
        let description = self.description.clone();

        let content = div()
            .flex()
            .flex_col()
            .style_with(|s| s.gap = gap_refinement(0.0, 8.0))
            .when_some(title, |this, title| {
                this.child(text(title, TextRole::Subtitle1, fg.hsla(), &theme))
            })
            .when_some(description, |this, description| {
                this.child(text(description, TextRole::Body1, fg.hsla(), &theme))
            })
            .children(self.body)
            .when(!self.actions.is_empty(), |this| {
                // Fluent 的 AlertDialog 动作是**右对齐**的两个按钮。
                this.child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_end()
                        .style_with(|s| s.gap = gap_refinement(8.0, 0.0))
                        .children(self.actions),
                )
            });

        // DialogBackdropMotion:遮罩淡入(250ms)。
        let backdrop = div()
            .size_full()
            .bg(theme.colors.background_overlay.hsla())
            .with_animation(
                ElementId::Name(
                    format!("fluent-alert-dialog-backdrop-{generation}").into(),
                ),
                Animation::new(std::time::Duration::from_millis(
                    MotionDuration::Gentle.ms(),
                ))
                .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                move |el, delta| {
                    el.opacity(if closing { 1.0 - delta } else { delta })
                },
            )
            .into_any_element();

        let panel = div()
            .debug_selector(|| "alert-dialog".into())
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
                ]);
            })
            .child(content)
            // DialogSurfaceMotion:250ms 淡入(无法缩放,见 README)。
            .with_animation(
                ElementId::Name(
                    format!("fluent-alert-dialog-surface-{generation}").into(),
                ),
                Animation::new(std::time::Duration::from_millis(
                    MotionDuration::Gentle.ms(),
                ))
                .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                move |el, delta| {
                    el.opacity(if closing { 1.0 - delta } else { delta })
                },
            )
            .into_any_element();

        BaseAlertDialog::new(cx)
            .open(visible)
            .backdrop(backdrop)
            .popup(panel)
            .when_some(self.on_close, |this, handler| {
                this.on_close(move |event, window, cx| handler(event, window, cx))
            })
    }
}
