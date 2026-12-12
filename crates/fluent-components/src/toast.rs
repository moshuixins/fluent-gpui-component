//! Fluent 2 通知(Toast)。
//!
//! React v9 的 `Toaster` / `Toast` 是命令式通知:宿主维护队列,toast 自动
//! 消失、可手动关闭、可带一个操作。这里用一个持有队列的 [`ToastHost`]
//! Entity:
//!
//! ```ignore
//! let toaster = cx.new(|_| ToastHost::new());
//! // 根视图里渲染 toaster.clone()(放在 size_full 容器内)
//! toaster.update(cx, |host, cx| {
//!     host.show(
//!         ToastOptions::new("Changes saved")
//!             .intent(ToastIntent::Success)
//!             .body("Your profile is up to date."),
//!         cx,
//!     );
//! });
//! ```
//!
//! 视觉:320px 宽、`NeutralBackground1` 底、1px `NeutralStroke1`、4px 圆角、
//! shadow8;intent 图标用字形近似;默认 5s 自动消失,关闭时 200ms 淡出。
//! 已知差异:没有高度/位移动画,悬停暂停自动消失尚未实现。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement, gap_refinement,
    padding_refinement,
};
use fluent_tokens::{Curve, Duration as MotionDuration, TextRole};
use gpui::{
    Animation, AnimationExt as _, App, Context, ElementId, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, px,
};
use std::rc::Rc;
use std::time::Duration;

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

use crate::button::Button;

/// 语义。对应 Fluent 的 Toast intent。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToastIntent {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl ToastIntent {
    fn glyph(self) -> &'static str {
        match self {
            ToastIntent::Info => "ⓘ",
            ToastIntent::Success => "✓",
            ToastIntent::Warning => "⚠",
            ToastIntent::Error => "✕",
        }
    }
}

/// Toaster 停靠位置。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToastPosition {
    TopStart,
    #[default]
    TopEnd,
    BottomStart,
    BottomEnd,
}

/// toast 上的单个操作。
#[derive(Clone)]
pub struct ToastAction {
    label: SharedString,
    handler: ActionHandler,
}

impl ToastAction {
    pub fn new(
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            handler: Rc::new(handler),
        }
    }
}

/// 一条 toast 的内容与行为。
#[derive(Clone)]
pub struct ToastOptions {
    intent: ToastIntent,
    title: SharedString,
    body: Option<SharedString>,
    action: Option<ToastAction>,
    timeout: Option<Duration>,
}

impl ToastOptions {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            intent: ToastIntent::Info,
            title: title.into(),
            body: None,
            action: None,
            timeout: Some(Duration::from_millis(5000)),
        }
    }

    pub fn intent(mut self, intent: ToastIntent) -> Self {
        self.intent = intent;
        self
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn action(mut self, action: ToastAction) -> Self {
        self.action = Some(action);
        self
    }

    /// 自动消失时间;传 `None` 表示常驻。
    pub fn timeout(mut self, timeout: Option<Duration>) -> Self {
        self.timeout = timeout;
        self
    }
}

struct ToastEntry {
    id: u64,
    options: ToastOptions,
    closing: bool,
}

/// 持有 toast 队列的宿主。
pub struct ToastHost {
    toasts: Vec<ToastEntry>,
    next_id: u64,
    position: ToastPosition,
}

impl ToastHost {
    pub fn new() -> Self {
        Self {
            toasts: Vec::new(),
            next_id: 0,
            position: ToastPosition::TopEnd,
        }
    }

    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = position;
        self
    }

    /// 追加一条 toast,返回它的 id。超过 5 条时移除最旧的一条。
    pub fn show(&mut self, options: ToastOptions, cx: &mut Context<Self>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let timeout = options.timeout;
        self.toasts.push(ToastEntry {
            id,
            options,
            closing: false,
        });
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
        cx.notify();
        if let Some(timeout) = timeout {
            let this = cx.entity().downgrade();
            cx.spawn(async move |_, cx| {
                cx.background_executor().timer(timeout).await;
                this.update(cx, |host, cx| host.begin_close(id, cx)).ok();
            })
            .detach();
        }
        id
    }

    /// 开始关闭(200ms 淡出后移除)。
    pub fn dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        self.begin_close(id, cx);
    }

    pub fn dismiss_all(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<u64> = self.toasts.iter().map(|toast| toast.id).collect();
        for id in ids {
            self.begin_close(id, cx);
        }
    }

    fn begin_close(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(toast) = self.toasts.iter_mut().find(|toast| toast.id == id) else {
            return;
        };
        if toast.closing {
            return;
        }
        toast.closing = true;
        cx.notify();
        let this = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            this.update(cx, |host, cx| {
                host.toasts.retain(|toast| toast.id != id);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Default for ToastHost {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for ToastHost {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let title_role = TextRole::Body1Strong.style();
        let body_role = TextRole::Caption1.style();
        let family = theme.font_family;
        let frame_bg = c.neutral_background_1;
        // Fluent Toast:1px colorTransparentStroke(高对比主题下才可见)。
        let frame_border = fluent_tokens::Color::TRANSPARENT;
        let shadow_ambient = c.shadow_ambient;
        let shadow_key = c.shadow_key;
        let title_color = c.neutral_foreground_1;
        let body_color = c.neutral_foreground_2;
        let position = self.position;

        let mut stack = div()
            .absolute()
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.gap = gap_refinement(8.0, 0.0);
                s.size.width = Some(px(320.0).into());
                match position {
                    ToastPosition::TopStart => {
                        s.inset.top = Some(px(16.0).into());
                        s.inset.left = Some(px(16.0).into());
                    }
                    ToastPosition::TopEnd => {
                        s.inset.top = Some(px(16.0).into());
                        s.inset.right = Some(px(16.0).into());
                    }
                    ToastPosition::BottomStart => {
                        s.inset.bottom = Some(px(16.0).into());
                        s.inset.left = Some(px(16.0).into());
                    }
                    ToastPosition::BottomEnd => {
                        s.inset.bottom = Some(px(16.0).into());
                        s.inset.right = Some(px(16.0).into());
                    }
                }
            });

        for toast in &self.toasts {
            let id = toast.id;
            let closing = toast.closing;
            let intent = toast.options.intent;
            let icon_color = match intent {
                ToastIntent::Info => c.neutral_foreground_2,
                ToastIntent::Success => c.success_foreground,
                ToastIntent::Warning => c.warning_foreground,
                ToastIntent::Error => c.danger_foreground,
            };
            let options = toast.options.clone();
            let action = options.action.clone();
            let host = cx.entity();
            let action_id = format!("toast-action-{id}");
            let close_id = format!("toast-close-{id}");

            let mut card = div()
                .id(ElementId::Name(format!("toast-{id}").into()))
                .debug_selector(|| "toast".into())
                .role(Role::Alert)
                .aria_label(options.title.clone())
                .flex()
                .items_start()
                .style_with(move |s| {
                    s.background = Some(frame_bg.hsla().into());
                    s.border_widths = border_refinement(1.0);
                    s.border_color = Some(frame_border.hsla());
                    s.corner_radii = corners_refinement(theme.radius(fluent_tokens::Radius::Medium));
                    s.padding = padding_refinement(12.0, 12.0);
                    s.gap = gap_refinement(12.0, 0.0);
                    s.box_shadow = Some(vec![
                        gpui::BoxShadow {
                            color: shadow_ambient.hsla(),
                            offset: gpui::point(px(0.0), px(0.0)),
                            blur_radius: px(2.0),
                            spread_radius: px(0.0),
                            inset: false,
                        },
                        gpui::BoxShadow {
                            color: shadow_key.hsla(),
                            offset: gpui::point(px(0.0), px(4.0)),
                            blur_radius: px(8.0),
                            spread_radius: px(0.0),
                            inset: false,
                        },
                    ]);
                });

            card = card.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .line_height(gpui::relative(1.0))
                    .text_size(px(20.0))
                    .text_color(icon_color.hsla())
                    .child(intent.glyph()),
            );

            let mut content = div().flex_1().flex().flex_col().style_with(|s| {
                s.gap = gap_refinement(2.0, 0.0);
            });
            content = content.child(
                div()
                    .font_family(family)
                    .text_size(px(title_role.size()))
                    .line_height(px(title_role.line_height()))
                    .font_weight(gpui::FontWeight::from(
                        title_role.weight.value() as f32,
                    ))
                    .text_color(title_color.hsla())
                    .child(options.title.clone()),
            );
            if let Some(body) = options.body.clone() {
                content = content.child(
                    div()
                        .font_family(family)
                        .text_size(px(body_role.size()))
                        .line_height(px(body_role.line_height()))
                        .text_color(body_color.hsla())
                        .child(body),
                );
            }
            if let Some(action) = action {
                let handler = action.handler.clone();
                content = content.child(
                    div().style_with(|s| s.margin.top = Some(px(4.0).into())).child(
                        Button::new(ElementId::Name(action_id.into()))
                            .label(action.label)
                            .subtle()
                            .size(fluent_base::ControlSize::Small)
                            .on_click(move |_, window, cx| handler(window, cx)),
                    ),
                );
            }
            card = card.child(content);

            card = card.child(
                Button::new(ElementId::Name(close_id.into()))
                    .icon(div().child("✕"))
                    .subtle()
                    .size(fluent_base::ControlSize::Small)
                    .on_click(move |_, _, cx| {
                        host.update(cx, |host, cx| host.dismiss(id, cx));
                    }),
            );

            // 进出场只做淡入淡出(无位移/高度动画)。
            let animation_id = ElementId::NamedChild(
                std::sync::Arc::new(ElementId::Name(format!("toast-motion-{id}").into())),
                if closing { "exit".into() } else { "enter".into() },
            );
            let duration = if closing {
                MotionDuration::Faster.ms()
            } else {
                MotionDuration::Normal.ms()
            };
            let animated = card.with_animation(
                animation_id,
                Animation::new(Duration::from_millis(duration))
                    .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                move |el, delta| {
                    if closing {
                        el.opacity(1.0 - delta)
                    } else {
                        el.opacity(delta)
                    }
                },
            );

            stack = stack.child(animated);
        }

        stack
    }
}
