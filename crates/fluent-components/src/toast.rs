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
//! shadow8;intent 图标使用 Fluent filled 图标;默认 5s 自动消失,悬停时暂停计时、
//! 离开后按剩余时间继续。toast 以高度动画进出场,栈内其余项随高度变化
//! 平滑移动(对应 Fluent Toaster 的堆叠动画)。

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
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

use crate::button::Button;
use crate::icon::{Icon, IconName};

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
    fn icon(self) -> IconName {
        match self {
            ToastIntent::Info => IconName::Info,
            ToastIntent::Success => IconName::CheckmarkCircle,
            ToastIntent::Warning => IconName::Warning,
            ToastIntent::Error => IconName::ErrorCircle,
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
    /// 自动消失的剩余时间;`None` 表示常驻。
    remaining: Option<Duration>,
    /// 当前计时器的截止时刻(仅计时运行时存在)。
    deadline: Option<std::time::Instant>,
    /// 鼠标是否悬停在 toast 上(暂停自动消失)。
    paused: bool,
    /// 每次暂停/恢复/关闭都递增,用于作废旧计时器。
    timer_generation: u64,
}

/// 单个 toast 的高度测量缓存。
#[derive(Default)]
struct ToastMeasureState {
    measured: Option<f32>,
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
            remaining: timeout,
            deadline: None,
            paused: false,
            timer_generation: 0,
        });
        if self.toasts.len() > 5 {
            // 超过上限时让最旧的一条走退场动画,避免栈高度瞬间跳变。
            let oldest = self.toasts[0].id;
            self.begin_close(oldest, cx);
        }
        cx.notify();
        if timeout.is_some() {
            self.start_timer(id, cx);
        }
        id
    }

    /// 以剩余时间启动自动关闭计时器;暂停/关闭会通过 generation 作废旧计时器。
    fn start_timer(&mut self, id: u64, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some((remaining, generation)) = self
            .toasts
            .iter_mut()
            .find(|toast| toast.id == id)
            .and_then(|toast| {
                if toast.closing || toast.paused {
                    return None;
                }
                let remaining = toast.remaining?;
                let generation = toast.timer_generation.wrapping_add(1);
                toast.timer_generation = generation;
                toast.deadline = Some(now + remaining);
                Some((remaining, generation))
            })
        else {
            return;
        };
        let this = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(remaining).await;
            this.update(cx, |host, cx| host.on_timeout(id, generation, cx))
                .ok();
        })
        .detach();
    }

    fn on_timeout(&mut self, id: u64, generation: u64, cx: &mut Context<Self>) {
        let expired = {
            let Some(toast) = self.toasts.iter_mut().find(|toast| toast.id == id) else {
                return;
            };
            if toast.timer_generation != generation || toast.paused || toast.closing {
                false
            } else {
                toast.deadline = None;
                toast.remaining = Some(Duration::ZERO);
                true
            }
        };
        if expired {
            self.begin_close(id, cx);
        }
    }

    /// 悬停暂停/恢复自动消失。暂停时保存剩余时间,恢复后从剩余时间继续。
    fn set_hovered(&mut self, id: u64, hovered: bool, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let mut resume = false;
        {
            let Some(toast) = self.toasts.iter_mut().find(|toast| toast.id == id) else {
                return;
            };
            if toast.closing {
                return;
            }
            if hovered {
                if toast.paused {
                    return;
                }
                toast.paused = true;
                toast.timer_generation = toast.timer_generation.wrapping_add(1);
                if let Some(deadline) = toast.deadline.take() {
                    toast.remaining = Some(deadline.saturating_duration_since(now));
                }
            } else {
                if !toast.paused {
                    return;
                }
                toast.paused = false;
                resume = toast.remaining.is_some();
            }
        }
        if resume {
            self.start_timer(id, cx);
        }
    }

    /// 开始关闭(100ms 高度+透明度退场后移除)。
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
        toast.deadline = None;
        toast.timer_generation = toast.timer_generation.wrapping_add(1);
        cx.notify();
        let this = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(MotionDuration::Faster.ms()))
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .debug_selector(|| "toast-stack".into())
            .absolute()
            .flex()
            .flex_col()
            .style_with(move |s| {
                // 间距放进每个 toast 的高度动画里,收起时一起收缩。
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
                    .child(
                        Icon::new(intent.icon())
                            .filled(true)
                            .size(20.0)
                            .color(icon_color),
                    ),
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

            let host_for_close = host.clone();
            card = card.child(
                Button::new(ElementId::Name(close_id.into()))
                    .icon(
                        Icon::new(IconName::Dismiss)
                            .size(16.0)
                            .color(theme.colors.neutral_foreground_2),
                    )
                    .subtle()
                    .size(fluent_base::ControlSize::Small)
                    .on_click(move |_, _, cx| {
                        host_for_close
                            .update(cx, |host, cx| host.dismiss(id, cx));
                    }),
            );

            // 悬停暂停自动消失,离开后按剩余时间继续。
            let host_for_hover = host.clone();
            card = card.on_hover(move |hovered, _, cx| {
                host_for_hover.update(cx, |host, cx| {
                    host.set_hovered(id, *hovered, cx);
                });
            });

            let measure_state = window
                .use_keyed_state(
                    ElementId::Name(format!("toast-measure-{id}").into()),
                    cx,
                    |_, _| Rc::new(RefCell::new(ToastMeasureState::default())),
                )
                .read(cx)
                .clone();

            // 外层高度动画:进入 0 → 测量高度,退出测量高度 → 0。
            // 间距放在内层 padding-bottom,因此收起时栈内其余项平滑上移。
            let measured_for_children = measure_state.clone();
            let measured_for_animation = measure_state.clone();
            let animation_id = ElementId::NamedChild(
                std::sync::Arc::new(ElementId::Name(format!("toast-motion-{id}").into())),
                if closing { "exit".into() } else { "enter".into() },
            );
            let duration = if closing {
                MotionDuration::Faster.ms()
            } else {
                MotionDuration::Normal.ms()
            };
            let animated = div()
                .on_children_prepainted(move |bounds, window, _cx| {
                    let Some(bounds) = bounds.first() else {
                        return;
                    };
                    let height = bounds.size.height.as_f32();
                    let mut state = measured_for_children.borrow_mut();
                    if state
                        .measured
                        .is_none_or(|measured| (measured - height).abs() > 0.5)
                    {
                        state.measured = Some(height);
                        drop(state);
                        window.request_animation_frame();
                        window.refresh();
                    }
                })
                .id(ElementId::Name(format!("toast-wrap-{id}").into()))
                .debug_selector(|| "toast".into())
                .style_with(|s| {
                    s.overflow.x = Some(gpui::Overflow::Hidden);
                    s.overflow.y = Some(gpui::Overflow::Hidden);
                })
                .with_animation(
                    animation_id,
                    Animation::new(Duration::from_millis(duration))
                        .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                    move |el, delta| {
                        let measured =
                            measured_for_animation.borrow().measured.unwrap_or(0.0);
                        let progress = if closing { 1.0 - delta } else { delta };
                        el.opacity(progress).style_with(move |s| {
                            s.size.height = Some(px(measured * progress).into());
                            let overflow = if progress >= 1.0 {
                                gpui::Overflow::Visible
                            } else {
                                gpui::Overflow::Hidden
                            };
                            s.overflow.x = Some(overflow);
                            s.overflow.y = Some(overflow);
                        })
                    },
                )
                .child(
                    div()
                        .flex_none()
                        .style_with(|s| {
                            s.padding.bottom = Some(px(8.0).into());
                        })
                        .child(card),
                );

            stack = stack.child(animated);
        }

        stack
    }
}
