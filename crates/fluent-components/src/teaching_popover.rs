//! Fluent 2 教学气泡。
//!
//! 对应 React v9 `TeachingPopover` 的分步引导形态:
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `target` | 锚点元素(必填,通常是一个帮助按钮) |
//! | `steps` | 多步内容 [`TeachingStep`];也支持单步 `title` / `body` |
//! | `open` / `default_open` | 受控 / 非受控开合 |
//! | `step` / `default_step` | 当前步骤 |
//! | `on_open_change` / `on_step_change` / `on_finish` / `on_dont_show` | 回调 |
//! | `appearance` | neutral(默认)/ brand |
//! | `dont_show` | 显示"不再显示"按钮 |
//!
//! 面板复用本库的 `Popover`(定位、外部点击、Esc);内部是 Fluent 教学卡:
//! 标题 + 关闭、正文、底部 "Don't show again"、步骤 "1 of 3" 与
//! Back/Next(末步 Finish)按钮。brand 外观使用品牌底 + onBrand 文字。
//! 首次打开与每次步骤切换时,正文以 200ms `durationNormal` +
//! `curveDecelerateMid` 淡入;generation 每次步骤变化递增,因此回退到
//! 之前访问过的步骤也会重新播放动画。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement, padding_refinement};
use fluent_tokens::{Curve, Duration as MotionDuration, Radius, TextRole};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::button::Button;
use crate::popover::Popover;
use crate::icon::{Icon, IconName};

/// 外观。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TeachingPopoverAppearance {
    #[default]
    Neutral,
    Brand,
}

/// 一步教学内容。
pub struct TeachingStep {
    title: SharedString,
    body: AnyElement,
}

impl TeachingStep {
    pub fn new(title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        Self {
            title: title.into(),
            body: body.into_any_element(),
        }
    }
}

type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type StepHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

struct TeachingState {
    open: bool,
    step: usize,
    hidden: bool,
    /// 已渲染的步骤,用于检测步骤切换并重启淡入动画。
    rendered_step: usize,
    step_generation: u64,
}

/// Fluent 教学气泡。
#[derive(IntoElement)]
pub struct TeachingPopover {
    id: SharedString,
    target: Option<AnyElement>,
    steps: Vec<TeachingStep>,
    title: Option<SharedString>,
    body: Option<AnyElement>,
    open: Option<bool>,
    default_open: bool,
    step: Option<usize>,
    default_step: usize,
    appearance: TeachingPopoverAppearance,
    dont_show: bool,
    on_open_change: Option<OpenHandler>,
    on_step_change: Option<StepHandler>,
    on_finish: Option<ActionHandler>,
    on_dont_show: Option<ActionHandler>,
}

impl TeachingPopover {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            target: None,
            steps: Vec::new(),
            title: None,
            body: None,
            open: None,
            default_open: false,
            step: None,
            default_step: 0,
            appearance: TeachingPopoverAppearance::Neutral,
            dont_show: false,
            on_open_change: None,
            on_step_change: None,
            on_finish: None,
            on_dont_show: None,
        }
    }

    /// 锚点元素。
    pub fn target(mut self, target: impl IntoElement) -> Self {
        self.target = Some(target.into_any_element());
        self
    }

    pub fn step(mut self, step: TeachingStep) -> Self {
        self.steps.push(step);
        self
    }

    pub fn steps(mut self, steps: impl IntoIterator<Item = TeachingStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn current_step(mut self, step: usize) -> Self {
        self.step = Some(step);
        self
    }

    pub fn default_step(mut self, step: usize) -> Self {
        self.default_step = step;
        self
    }

    pub fn appearance(mut self, appearance: TeachingPopoverAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn dont_show(mut self, dont_show: bool) -> Self {
        self.dont_show = dont_show;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn on_step_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_step_change = Some(Rc::new(handler));
        self
    }

    pub fn on_finish(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_finish = Some(Rc::new(handler));
        self
    }

    pub fn on_dont_show(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dont_show = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TeachingPopover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-teaching-state", self.id).into()),
                cx,
                move |_, _| {
                    Rc::new(RefCell::new(TeachingState {
                        open: self.default_open,
                        step: self.default_step,
                        hidden: false,
                        rendered_step: self.default_step,
                        step_generation: 0,
                    }))
                },
            )
            .read(cx)
            .clone();
        let target = self.target.unwrap_or_else(|| div().into_any_element());

        let hidden = state.borrow().hidden;
        if hidden && self.open.is_none() {
            return target;
        }
        let open = self.open.unwrap_or_else(|| state.borrow().open);
        let total = self.steps.len();
        let step = self
            .step
            .unwrap_or_else(|| state.borrow().step)
            .min(total.saturating_sub(1));
        let step_generation = {
            let mut state = state.borrow_mut();
            if state.rendered_step != step {
                state.rendered_step = step;
                state.step_generation = state.step_generation.wrapping_add(1);
            }
            state.step_generation
        };

        let brand = self.appearance == TeachingPopoverAppearance::Brand;
        let panel_bg = if brand {
            c.brand_background
        } else {
            c.neutral_background_1
        };
        let fg = if brand {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_foreground_1
        };
        let muted = if brand {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_foreground_2
        };
        let family = theme.font_family;
        let title_role = TextRole::Subtitle2.style();
        let body_role = TextRole::Body1.style();
        let small_role = TextRole::Caption1.style();
        let radius = theme.radius(Radius::Medium);

        let title = self
            .title
            .clone()
            .or_else(|| self.steps.get(step).map(|step| step.title.clone()))
            .unwrap_or_else(|| SharedString::from("Get started"));
        let body: AnyElement = if let Some(body) = self.body {
            body
        } else if let Some(step) = self.steps.into_iter().nth(step) {
            step.body
        } else {
            div().into_any_element()
        };

        let close: ActionHandler = {
            let state = state.clone();
            let on_open_change = self.on_open_change.clone();
            Rc::new(move |window, cx| {
                state.borrow_mut().open = false;
                if let Some(handler) = on_open_change.as_ref() {
                    handler(false, window, cx);
                }
                window.refresh();
            })
        };
        let back: ActionHandler = {
            let state = state.clone();
            let on_step_change = self.on_step_change.clone();
            Rc::new(move |window, cx| {
                let next = step.saturating_sub(1);
                state.borrow_mut().step = next;
                if let Some(handler) = on_step_change.as_ref() {
                    handler(next, window, cx);
                }
                window.refresh();
            })
        };
        let next: ActionHandler = {
            let state = state.clone();
            let on_step_change = self.on_step_change.clone();
            let on_finish = self.on_finish.clone();
            let on_open_change = self.on_open_change.clone();
            let last = step + 1 >= total;
            let next_step = step + 1;
            Rc::new(move |window, cx| {
                if last {
                    state.borrow_mut().open = false;
                    if let Some(handler) = on_finish.as_ref() {
                        handler(window, cx);
                    }
                    if let Some(handler) = on_open_change.as_ref() {
                        handler(false, window, cx);
                    }
                } else {
                    state.borrow_mut().step = next_step;
                    if let Some(handler) = on_step_change.as_ref() {
                        handler(next_step, window, cx);
                    }
                }
                window.refresh();
            })
        };
        let dont_show: ActionHandler = {
            let state = state.clone();
            let on_dont_show = self.on_dont_show.clone();
            let on_open_change = self.on_open_change.clone();
            Rc::new(move |window, cx| {
                {
                    let mut state = state.borrow_mut();
                    state.hidden = true;
                    state.open = false;
                }
                if let Some(handler) = on_dont_show.as_ref() {
                    handler(window, cx);
                }
                if let Some(handler) = on_open_change.as_ref() {
                    handler(false, window, cx);
                }
                window.refresh();
            })
        };

        let close_for_button = close.clone();
        let next_for_button = next.clone();
        let back_for_button = back.clone();
        let dont_show_for_button = dont_show.clone();
        let brand_for_buttons = brand;

        let panel = div()
            .id(ElementId::Name(format!("{}-teaching-panel", self.id).into()))
            .debug_selector(|| "teaching-popover-panel".into())
            .role(Role::Dialog)
            .aria_label(title.clone())
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.background = Some(panel_bg.hsla().into());
                s.corner_radii = fluent_base::corners_refinement(radius);
                s.padding = padding_refinement(16.0, 16.0);
                s.gap = gap_refinement(12.0, 0.0);
                s.size.width = Some(px(320.0).into());
            })
            .font_family(family)
            .text_size(px(body_role.size()))
            .line_height(px(body_role.line_height()))
            .text_color(fg.hsla());

        let header = div()
            .flex()
            .items_center()
            .style_with(|s| s.gap = gap_refinement(8.0, 0.0))
            .child(
                div()
                    .flex_1()
                    .text_size(px(title_role.size()))
                    .line_height(px(title_role.line_height()))
                    .font_weight(gpui::FontWeight::from(
                        title_role.weight.value() as f32,
                    ))
                    .child(title),
            )
            .child({
                let close = close_for_button.clone();
                Button::new(ElementId::Name(
                    format!("{}-teaching-close", self.id).into(),
                ))
                .icon(
                    Icon::new(IconName::Dismiss)
                        .size(16.0)
                        .color(theme.colors.neutral_foreground_2),
                )
                .subtle()
                .size(fluent_base::ControlSize::Small)
                .on_click(move |_, window, cx| close(window, cx))
            });

        // 步骤切换:内容区以新 generation 重启 200ms 淡入,旧步内容直接替换。
        let body_motion = div()
            .text_size(px(body_role.size()))
            .line_height(px(body_role.line_height()))
            .text_color(muted.hsla())
            .child(body)
            .with_animation(
                ElementId::Name(
                    format!("{}-teaching-step-{step_generation}", self.id).into(),
                ),
                Animation::new(std::time::Duration::from_millis(
                    MotionDuration::Normal.ms(),
                ))
                .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                move |el, delta| {
                    let fading = delta < 1.0;
                    el.opacity(delta).debug_selector(move || {
                        if fading {
                            "teaching-step-fading".to_string()
                        } else {
                            "teaching-step-idle".to_string()
                        }
                    })
                },
            );
        let mut card = panel.child(header).child(
            div()
                .debug_selector(move || format!("teaching-step-content-{step}"))
                .child(body_motion),
        );

        let mut footer = div()
            .flex()
            .items_center()
            .style_with(|s| s.gap = gap_refinement(8.0, 0.0));
        if self.dont_show {
            footer = footer.child(
                Button::new(ElementId::Name(
                    format!("{}-teaching-dont-show", self.id).into(),
                ))
                .label("Don't show again")
                .transparent()
                .size(fluent_base::ControlSize::Small)
                .on_click(move |_, window, cx| dont_show_for_button(window, cx)),
            );
        }
        footer = footer.child(div().flex_1());
        if total > 1 {
            footer = footer.child(
                div()
                    .text_size(px(small_role.size()))
                    .line_height(px(small_role.line_height()))
                    .text_color(muted.hsla())
                    .child(format!("{} of {}", step + 1, total)),
            );
        }
        footer = footer.child(
            div()
                .debug_selector(|| "teaching-back".into())
                .child(
                    Button::new(ElementId::Name(
                        format!("{}-teaching-back", self.id).into(),
                    ))
                    .label("Back")
                    .secondary()
                    .size(fluent_base::ControlSize::Small)
                    .disabled(step == 0)
                    .on_click(move |_, window, cx| back_for_button(window, cx)),
                ),
        );
        let last = step + 1 >= total.max(1);
        let next_button = Button::new(ElementId::Name(
            format!("{}-teaching-next", self.id).into(),
        ))
        .label(if last { "Finish" } else { "Next" })
        .size(fluent_base::ControlSize::Small)
        .when(brand_for_buttons, |this| this.secondary())
        .when(!brand_for_buttons, |this| this.primary())
        .on_click(move |_, window, cx| next_for_button(window, cx));
        footer = footer.child(
            div()
                .debug_selector(|| "teaching-next".into())
                .child(next_button),
        );

        card = card.child(footer);

        let state_for_open = state.clone();
        let on_open_change = self.on_open_change.clone();
        Popover::new(self.id.clone())
            .padding(0.0)
            .open(open)
            .on_open_change(move |is_open, window, cx| {
                state_for_open.borrow_mut().open = *is_open;
                if let Some(handler) = on_open_change.as_ref() {
                    handler(*is_open, window, cx);
                }
                window.refresh();
            })
            .trigger(move |_, _, _| target)
            .content(move |_, _| card.into_any_element())
            .into_any_element()
    }
}
