//! Fluent 2 轮播。
//!
//! 对应 React v9 `Carousel` 的核心行为:
//!
//! | 属性 | 说明 |
//! |---|---|
//! | `cards` / `card` | 幻灯片内容 [`CarouselCard`] |
//! | `active_index` / `default_active_index` | 受控 / 非受控当前页 |
//! | `on_active_index_change` | 页切换回调 |
//! | `appearance` | flat(默认)/ elevated(圆角 + shadow16 + 外留白) |
//! | `group_size` | 每页卡片数;`auto` 按 auto-size 卡片的自然宽度计算可见数量 |
//! | `align` | start / center(默认)/ end;作用于最后一页不满的情况 |
//! | `circular` | 首尾循环 |
//! | `draggable` | 鼠标拖拽翻页(超过 15% 页宽提交) |
//! | `motion` | slide(默认,弹簧滑入)/ fade(300ms 交叉淡入) |
//! | `whitespace` | 保留 Fluent 的 `whitespace` 形状位 |
//! | `nav_layout` | inline / inline-wide / overlay / overlay-wide / overlay-expanded |
//! | `autoplay_button` / `autoplay_interval` | 用户可开启的自动播放(默认 4s) |
//!
//! 结构上是一个裁切的 viewport:内层水平条按 `group_size` 分页,用负
//! `margin-left` 百分比平移(等价于 transform);`with_spring` 让翻页保留
//! 速度、可中途改目标,拖拽时目标跟着鼠标走。
//!
//! 键盘与 a11y:
//! - 根 `role=region` + `aria-label`;
//! - 页码是 `tablist`,每个点 `role=tab` + `aria-selected`;左右键在点之间
//!   移动焦点,Home/End 到首尾,Enter/Space 跳页;
//! - 卡片 `role=tabpanel` + `aria-label`(默认 "N of M");
//! - 上一页/下一页/自动播放是 `role=button` + 明确标签;自动播放按钮带
//!   `aria-toggled`。
//!
//! 已知差异:gpui 没有 `inert`,不可见页里的可聚焦内容仍会进入 Tab 顺序;
//! 也没有 aria-live,`announcement` 未提供。`auto` 分组按整宽卡片处理。

use fluent_base::{
    A11yDisabledExt as _, ActiveTheme, ColorExt, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement, spring_with_damping,
};
use fluent_tokens::{Color, Duration as MotionDuration, Radius, SemanticColors};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, AppContext as _, Context, Div, ElementId,
    Entity, EventEmitter, FocusHandle,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    SpringAnimation, StatefulInteractiveElement as _, Styled, Subscription, Task, Toggled, Window,
    div, prelude::FluentBuilder as _, px, relative,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use crate::icon::{Icon, IconName};


type ActiveIndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type AutoplayHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type NavSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

struct ArrowSpec {
    label: SharedString,
    icon: IconName,
    debug: &'static str,
}

/// 容器外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CarouselAppearance {
    #[default]
    Flat,
    /// 卡片圆角 XLarge + shadow16,轮播四周留出 16px。
    Elevated,
}

/// 每页卡片数。对应 Fluent 的 `groupSize`(数字或 `'auto'`)。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CarouselGroupSize {
    /// 按 `auto_size` 卡片的自然宽度与 viewport 宽度计算每页数量;
    /// 没有 auto-size 卡片(卡片平分 viewport)时为 1。
    #[default]
    Auto,
    Fixed(usize),
}

impl From<usize> for CarouselGroupSize {
    fn from(value: usize) -> Self {
        Self::Fixed(value)
    }
}

/// 当前页在不满一页时的对齐方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CarouselAlign {
    Start,
    #[default]
    Center,
    End,
}

/// 翻页动效。对应 Fluent 的 `motion`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CarouselMotion {
    #[default]
    Slide,
    Fade,
}

/// 导航控件布局。对应 `CarouselNavContainer` 的 `layout`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CarouselNavLayout {
    /// 控件在 viewport 下方居中。
    #[default]
    Inline,
    /// 控件在 viewport 下方,上一页/下一页贴到两侧。
    InlineWide,
    /// 控件叠在 viewport 底部居中。
    Overlay,
    /// 叠在底部,上一页/下一页贴到两侧。
    OverlayWide,
    /// 叠在底部,上一页/下一页在左右垂直居中。
    OverlayExpanded,
}

/// 页码指示点外观。对应 `CarouselNav` 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CarouselNavAppearance {
    #[default]
    Neutral,
    Brand,
}

/// 一张幻灯片。
pub struct CarouselCard {
    children: Vec<AnyElement>,
    auto_size: bool,
    aria_label: Option<SharedString>,
}

impl CarouselCard {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            auto_size: false,
            aria_label: None,
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children<I, E>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: IntoElement,
    {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    /// 卡片宽度跟随内容,而不是平分一页。
    pub fn auto_size(mut self, auto_size: bool) -> Self {
        self.auto_size = auto_size;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Default for CarouselCard {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CarouselEvent {
    ActiveIndexChange(usize),
    AutoplayChange(bool),
}

/// 跨帧状态。页码切换、自动播放与拖拽都写在这里,Entity 的 notify
/// 会让外层窗口重绘。
impl EventEmitter<CarouselEvent> for CarouselState {}

struct CarouselState {
    active: usize,
    pages: usize,
    circular: bool,
    fade: bool,
    interval: Duration,
    autoplay: bool,
    autoplay_task: Option<Task<()>>,
    fade_from: Option<usize>,
    fade_generation: u64,
    drag_start_x: Option<f32>,
    drag_offset: f32,
    drag_last_x: f32,
    drag_last_at: Option<std::time::Instant>,
    drag_velocity: f32,
}

impl CarouselState {
    fn new(default_active: usize, interval: Duration) -> Self {
        Self {
            active: default_active,
            pages: 1,
            circular: false,
            fade: false,
            interval,
            autoplay: false,
            autoplay_task: None,
            fade_from: None,
            fade_generation: 0,
            drag_start_x: None,
            drag_offset: 0.0,
            drag_last_x: 0.0,
            drag_last_at: None,
            drag_velocity: 0.0,
        }
    }

    fn begin_fade_cleanup(&mut self, cx: &mut Context<Self>) {
        self.fade_generation = self.fade_generation.wrapping_add(1);
        let generation = self.fade_generation;
        let this = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(MotionDuration::Slow.ms()))
                .await;
            this.update(cx, |state, cx| {
                if state.fade_generation == generation {
                    state.fade_from = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn apply_active(&mut self, index: usize, notify: bool, cx: &mut Context<Self>) -> bool {
        let index = index.min(self.pages.saturating_sub(1));
        if index == self.active {
            self.drag_offset = 0.0;
            return false;
        }
        let previous = self.active;
        self.active = index;
        self.drag_offset = 0.0;
        if self.fade {
            self.fade_from = Some(previous);
            self.begin_fade_cleanup(cx);
        } else {
            self.fade_from = None;
        }
        cx.emit(CarouselEvent::ActiveIndexChange(index));
        if notify {
            cx.notify();
        }
        true
    }

    fn go_to(&mut self, index: usize, cx: &mut Context<Self>) {
        self.apply_active(index, true, cx);
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        if self.pages <= 1 {
            return false;
        }
        let current = self.active as isize;
        let mut target = current + delta;
        if self.circular {
            target = target.rem_euclid(self.pages as isize);
        } else if target < 0 || target >= self.pages as isize {
            return false;
        }
        self.apply_active(target as usize, true, cx)
    }

    fn set_autoplay(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.autoplay == on {
            return;
        }
        self.autoplay = on;
        cx.emit(CarouselEvent::AutoplayChange(on));
        if on {
            self.autoplay_task = None;
            self.autoplay_task = Some(cx.spawn(async move |this, cx| {
                loop {
                    let interval = this
                        .update(cx, |state, _| state.interval)
                        .unwrap_or(Duration::from_secs(4));
                    cx.background_executor().timer(interval).await;
                    let keep_going = this
                        .update(cx, |state, cx| {
                            if !state.autoplay {
                                return false;
                            }
                            if state.pages <= 1 {
                                state.autoplay = false;
                                cx.emit(CarouselEvent::AutoplayChange(false));
                                cx.notify();
                                return false;
                            }
                            let advanced = state.step(1, cx);
                            if !advanced {
                                state.autoplay = false;
                                cx.emit(CarouselEvent::AutoplayChange(false));
                                cx.notify();
                            }
                            state.autoplay
                        })
                        .unwrap_or(false);
                    if !keep_going {
                        break;
                    }
                }
            }));
        } else {
            self.autoplay_task = None;
        }
        cx.notify();
    }

    fn begin_drag(&mut self, x: f32, now: std::time::Instant) {
        self.drag_start_x = Some(x);
        self.drag_offset = 0.0;
        self.drag_last_x = x;
        self.drag_last_at = Some(now);
        self.drag_velocity = 0.0;
    }

    fn update_drag(&mut self, x: f32, width: f32, now: std::time::Instant) -> bool {
        let Some(start) = self.drag_start_x else {
            return false;
        };
        if let Some(last_at) = self.drag_last_at {
            let seconds = now.saturating_duration_since(last_at).as_secs_f32();
            if seconds > 0.001 {
                let velocity =
                    (-(x - self.drag_last_x) / width.max(1.0)) / seconds;
                // 轻微平滑,避免最后一帧抖动决定方向。
                self.drag_velocity = self.drag_velocity * 0.5 + velocity * 0.5;
            }
        }
        self.drag_last_x = x;
        self.drag_last_at = Some(now);
        let mut offset = -(x - start) / width.max(1.0);
        offset = offset.clamp(-1.0, 1.0);
        if !self.circular {
            if self.active == 0 {
                offset = offset.max(0.0);
            }
            if self.active + 1 >= self.pages {
                offset = offset.min(0.0);
            }
        }
        self.drag_offset = offset;
        true
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        if self.drag_start_x.take().is_none() {
            return;
        }
        let offset = self.drag_offset;
        let velocity = self.drag_velocity;
        self.drag_offset = 0.0;
        self.drag_last_at = None;
        self.drag_velocity = 0.0;
        // 惯性:释放时的速度向前投影 120ms,短促快滑无需拖过 15% 也能翻页。
        let projected = offset + velocity * 0.12;
        let direction = if projected >= 0.15 {
            1
        } else if projected <= -0.15 {
            -1
        } else {
            0
        };
        if direction != 0 {
            if !self.step(direction, cx) {
                cx.notify();
            }
        } else {
            cx.notify();
        }
    }
}

struct CarouselOwned {
    state: Entity<CarouselState>,
    active_change: Rc<RefCell<Option<ActiveIndexHandler>>>,
    autoplay_change: Rc<RefCell<Option<AutoplayHandler>>>,
    _observed: Subscription,
    _events: Subscription,
}

/// Fluent 轮播。
#[derive(IntoElement)]
pub struct Carousel {
    id: SharedString,
    cards: Vec<CarouselCard>,
    appearance: CarouselAppearance,
    active_index: Option<usize>,
    default_active_index: usize,
    group_size: CarouselGroupSize,
    align: CarouselAlign,
    circular: bool,
    draggable: bool,
    whitespace: bool,
    motion: CarouselMotion,
    gap: f32,
    navigation: bool,
    nav_layout: CarouselNavLayout,
    nav_appearance: CarouselNavAppearance,
    autoplay_button: bool,
    autoplay_interval: Duration,
    aria_label: Option<SharedString>,
    on_active_index_change: Option<ActiveIndexHandler>,
    on_autoplay_change: Option<AutoplayHandler>,
}

impl Carousel {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            cards: Vec::new(),
            appearance: CarouselAppearance::Flat,
            active_index: None,
            default_active_index: 0,
            group_size: CarouselGroupSize::Auto,
            align: CarouselAlign::Center,
            circular: false,
            draggable: false,
            whitespace: false,
            motion: CarouselMotion::Slide,
            gap: 0.0,
            navigation: true,
            nav_layout: CarouselNavLayout::Inline,
            nav_appearance: CarouselNavAppearance::Neutral,
            autoplay_button: false,
            autoplay_interval: Duration::from_millis(4000),
            aria_label: None,
            on_active_index_change: None,
            on_autoplay_change: None,
        }
    }

    pub fn card(mut self, card: CarouselCard) -> Self {
        self.cards.push(card);
        self
    }

    pub fn cards<I>(mut self, cards: I) -> Self
    where
        I: IntoIterator<Item = CarouselCard>,
    {
        self.cards.extend(cards);
        self
    }

    pub fn appearance(mut self, appearance: CarouselAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = Some(index);
        self
    }

    pub fn default_active_index(mut self, index: usize) -> Self {
        self.default_active_index = index;
        self
    }

    pub fn group_size(mut self, size: impl Into<CarouselGroupSize>) -> Self {
        self.group_size = size.into();
        self
    }

    pub fn align(mut self, align: CarouselAlign) -> Self {
        self.align = align;
        self
    }

    pub fn circular(mut self, circular: bool) -> Self {
        self.circular = circular;
        self
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    pub fn whitespace(mut self, whitespace: bool) -> Self {
        self.whitespace = whitespace;
        self
    }

    pub fn motion(mut self, motion: CarouselMotion) -> Self {
        self.motion = motion;
        self
    }

    /// 卡片间距;Fluent 由用户在 Slider 上写 `gap`。
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// 是否渲染上一页 / 页码 / 下一页控件。
    pub fn navigation(mut self, navigation: bool) -> Self {
        self.navigation = navigation;
        self
    }

    pub fn nav_layout(mut self, layout: CarouselNavLayout) -> Self {
        self.nav_layout = layout;
        self
    }

    pub fn nav_appearance(mut self, appearance: CarouselNavAppearance) -> Self {
        self.nav_appearance = appearance;
        self
    }

    /// 显示自动播放开关。Fluent 中该按钮由用户放到 NavContainer 里。
    pub fn autoplay_button(mut self, show: bool) -> Self {
        self.autoplay_button = show;
        self
    }

    pub fn autoplay_interval(mut self, interval: Duration) -> Self {
        self.autoplay_interval = interval;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_active_index_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_index_change = Some(Rc::new(handler));
        self
    }

    pub fn on_autoplay_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_autoplay_change = Some(Rc::new(handler));
        self
    }
}

fn carousel_shadow(theme: &fluent_tokens::Theme) -> Vec<gpui::BoxShadow> {
    vec![
        gpui::BoxShadow {
            color: theme.colors.shadow_key.hsla(),
            offset: gpui::point(px(0.0), px(8.0)),
            blur_radius: px(16.0),
            spread_radius: px(0.0),
            inset: false,
        },
        gpui::BoxShadow {
            color: theme.colors.shadow_ambient.hsla(),
            offset: gpui::point(px(0.0), px(0.0)),
            blur_radius: px(2.0),
            spread_radius: px(0.0),
            inset: false,
        },
    ]
}

fn focusable_nav(
    id: impl Into<ElementId>,
    spec: ArrowSpec,
    focus: FocusHandle,
    theme: &fluent_tokens::Theme,
    disabled: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let c = &theme.colors;
    let bg = if theme.is_high_contrast() {
        c.neutral_background_1
    } else {
        c.neutral_background_1.alpha(0.7)
    };
    let hover_bg = c.neutral_background_1;
    let pressed_bg = c.neutral_background_2;
    let fg = if disabled {
        c.neutral_foreground_disabled
    } else {
        c.neutral_foreground_2
    };
    let focus_color = c.stroke_focus_2;
    let radius = theme.radius(Radius::Medium);
    let ArrowSpec { label, icon, debug } = spec;
    let button = div()
        .id(id)
        .debug_selector(move || debug.into())
        .track_focus(&focus)
        .tab_stop(!disabled)
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            s.size.width = Some(px(32.0).into());
            s.size.height = Some(px(32.0).into());
            s.corner_radii = corners_refinement(radius);
            s.border_widths = border_refinement(2.0);
            s.background = Some(bg.hsla().into());
            s.border_color = Some(Color::TRANSPARENT.hsla());
        });
    let content = div()
        .font_family(theme.font_family)
        .text_size(px(18.0))
        .line_height(px(18.0))
        .text_color(fg.hsla())
        .child(Icon::new(icon).size(20.0).color(fg));
    if disabled {
        return button
            .child(content)
            .a11y_disabled(true)
            .into_any_element();
    }
    button
        .hover(move |mut s| {
            s.background = Some(hover_bg.hsla().into());
            s
        })
        .active(move |mut s| {
            s.background = Some(pressed_bg.hsla().into());
            s
        })
        .focus_visible(move |mut s| {
            s.border_color = Some(focus_color.hsla());
            s
        })
        .cursor_pointer()
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(content)
        .into_any_element()
}

fn nav_dot_style(
    selected: bool,
    appearance: CarouselNavAppearance,
    c: &SemanticColors,
) -> (gpui::Hsla, f32, f32) {
    let color = match appearance {
        CarouselNavAppearance::Neutral => c.neutral_foreground_1,
        CarouselNavAppearance::Brand => c.compound_brand_background,
    };
    if selected {
        (color.hsla(), 20.0, 4.0)
    } else {
        (color.hsla(), 8.0, 8.0)
    }
}

fn build_nav_dot(
    id: ElementId,
    page: usize,
    selected: bool,
    focus: FocusHandle,
    theme: &fluent_tokens::Theme,
    appearance: CarouselNavAppearance,
    on_select: NavSelectHandler,
) -> AnyElement {
    let (color, width, height) = nav_dot_style(selected, appearance, &theme.colors);
    let high_contrast = theme.is_high_contrast();
    let hover_opacity = if high_contrast { 1.0 } else { 0.75 };
    let pressed_opacity = if high_contrast {
        1.0
    } else if selected {
        0.65
    } else {
        1.0
    };
    let base_opacity = if high_contrast || selected { 1.0 } else { 0.6 };
    let focus_color = theme.colors.stroke_focus_2;
    let radius = theme.radius(if selected {
        Radius::Medium
    } else {
        Radius::Circular
    });
    let focus_for_mouse = focus.clone();
    let focus_for_click = focus.clone();
    let focus_for_key = focus.clone();
    let select_for_click = on_select.clone();
    let select_for_key = on_select;
    div()
        .id(id)
        .debug_selector(move || format!("carousel-nav-{page}"))
        .track_focus(&focus)
        .tab_stop(selected)
        .role(Role::Tab)
        .aria_label(format!("Go to page {}", page + 1))
        .aria_selected(selected)
        .flex()
        .items_center()
        .justify_center()
        .style_with(move |s| {
            s.size.width = Some(px(20.0).into());
            s.size.height = Some(px(20.0).into());
            s.border_widths = border_refinement(2.0);
            s.border_color = Some(Color::TRANSPARENT.hsla());
            s.opacity = Some(base_opacity);
        })
        .hover(move |mut s| {
            s.opacity = Some(hover_opacity);
            s
        })
        .active(move |mut s| {
            s.opacity = Some(pressed_opacity);
            s
        })
        .focus_visible(move |mut s| {
            s.border_color = Some(focus_color.hsla());
            s
        })
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            focus_for_mouse.focus(window, cx);
        })
        .on_click(move |_, window, cx| {
            focus_for_click.focus(window, cx);
            select_for_click(page, window, cx);
        })
        .on_key_down(move |event, window, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                focus_for_key.focus(window, cx);
                select_for_key(page, window, cx);
            }
        })
        .child(
            div()
                .style_with(move |s| {
                    s.size.width = Some(px(width).into());
                    s.size.height = Some(px(height).into());
                    s.corner_radii = corners_refinement(radius);
                    s.background = Some(color.into());
                })
                .when(selected, |this| {
                    this.debug_selector(|| "carousel-nav-selected".into())
                }),
        )
        .into_any_element()
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = theme.colors;
        let fading = self.motion == CarouselMotion::Fade;
        let total = self.cards.len();
        let auto_mode = self.group_size == CarouselGroupSize::Auto;
        let auto_group = window
            .use_keyed_state(
                ElementId::Name(format!("{}-carousel-auto-group", self.id).into()),
                cx,
                |_, _| Rc::new(std::cell::Cell::new(1usize)),
            )
            .read(cx)
            .clone();
        let group = match self.group_size {
            CarouselGroupSize::Auto => auto_group.get().clamp(1, total.max(1)),
            CarouselGroupSize::Fixed(0) => 1,
            CarouselGroupSize::Fixed(size) => size,
        };
        let pages = total.div_ceil(group).max(1);
        let initial_interval = self.autoplay_interval;
        let owned = window.use_keyed_state(
            ElementId::Name(format!("{}-carousel-owned", self.id).into()),
            cx,
            move |window, cx| {
                let state = cx.new(|_| {
                    CarouselState::new(
                        self.default_active_index.min(pages.saturating_sub(1)),
                        initial_interval,
                    )
                });
                let active_change: Rc<RefCell<Option<ActiveIndexHandler>>> =
                    Rc::new(RefCell::new(None));
                let autoplay_change: Rc<RefCell<Option<AutoplayHandler>>> =
                    Rc::new(RefCell::new(None));
                let handle = window.window_handle();
                let observe_handle = window.window_handle();
                let observed = cx.observe(&state, move |_, _, cx| {
                    observe_handle
                        .update(cx, |_, window, _| window.refresh())
                        .ok();
                });
                let events = {
                    let active_change = active_change.clone();
                    let autoplay_change = autoplay_change.clone();
                    cx.subscribe(&state, move |_, _, event: &CarouselEvent, cx| {
                        match event {
                            CarouselEvent::ActiveIndexChange(index) => {
                                let handler = active_change.borrow().clone();
                                if let Some(handler) = handler {
                                    let index = *index;
                                    handle
                                        .update(cx, |_, window, cx| {
                                            handler(index, window, cx)
                                        })
                                        .ok();
                                }
                            }
                            CarouselEvent::AutoplayChange(on) => {
                                let handler = autoplay_change.borrow().clone();
                                if let Some(handler) = handler {
                                    let on = *on;
                                    handle
                                        .update(cx, |_, window, cx| {
                                            handler(on, window, cx)
                                        })
                                        .ok();
                                }
                            }
                        }
                    })
                };
                CarouselOwned {
                    state,
                    active_change,
                    autoplay_change,
                    _observed: observed,
                    _events: events,
                }
            },
        );
        let (state, active_change, autoplay_change) = {
            let owned = owned.read(cx);
            (
                owned.state.clone(),
                owned.active_change.clone(),
                owned.autoplay_change.clone(),
            )
        };
        *active_change.borrow_mut() = self.on_active_index_change.clone();
        *autoplay_change.borrow_mut() = self.on_autoplay_change.clone();

        let snapshot = state.read(cx);
        let (old_active, old_pages) = (snapshot.active, snapshot.pages);
        let requested = self.active_index.unwrap_or(old_active);
        let requested = requested.min(pages.saturating_sub(1));
        state.update(cx, |state, cx| {
            state.pages = pages;
            state.circular = self.circular;
            state.fade = fading;
            state.interval = self.autoplay_interval;
            if !fading {
                state.fade_from = None;
                state.fade_generation = state.fade_generation.wrapping_add(1);
            }
            if old_pages != pages {
                state.fade_from = None;
            }
            if state.active != requested {
                if fading {
                    state.fade_from = Some(state.active);
                    state.begin_fade_cleanup(cx);
                }
                state.active = requested;
                state.drag_offset = 0.0;
            }
        });
        let snapshot = state.read(cx);
        let active = snapshot.active.min(pages.saturating_sub(1));
        let drag_offset = snapshot.drag_offset;
        let fade_from = if fading {
            snapshot
                .fade_from
                .filter(|index| *index < pages && *index != active)
        } else {
            None
        };

        let go_to = {
            let state = state.clone();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| state.go_to(index, cx));
                window.refresh();
            })
        };
        let step = {
            let state = state.clone();
            Rc::new(move |delta: isize, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.step(delta, cx);
                });
                window.refresh();
            })
        };

        // ------------------------------------------------------------------
        // viewport 里的页面
        // ------------------------------------------------------------------
        let elevated = self.appearance == CarouselAppearance::Elevated;
        let radius = theme.radius(Radius::XLarge);
        let shadow = carousel_shadow(&theme);
        let width_cell = Rc::new(std::cell::Cell::new(0.0f32));
        let auto_flags: Rc<Vec<bool>> =
            Rc::new(self.cards.iter().map(|card| card.auto_size).collect());
        let card_widths: Rc<RefCell<Vec<Option<f32>>>> =
            Rc::new(RefCell::new(vec![None; total]));
        let mut cards = self.cards.into_iter();
        let mut pages_el: Vec<Option<Div>> = Vec::with_capacity(pages);
        let mut card_index = 0usize;
        let page_width = if fading { 1.0 } else { 1.0 / pages as f32 };
        for page in 0..pages {
            let page_card_start = card_index;
            let mut page_cards: Vec<CarouselCard> = cards.by_ref().take(group).collect();
            let page_card_count = page_cards.len();
            let empty_before = if !self.whitespace && page + 1 == pages && page_cards.len() < group {
                match self.align {
                    CarouselAlign::Start => 0,
                    CarouselAlign::Center => (group - page_cards.len()) / 2,
                    CarouselAlign::End => group - page_cards.len(),
                }
            } else {
                0
            };
            let widths_for_page = card_widths.clone();
            let mut page_el = div()
                // 记录本页卡片的自然宽度,供 viewport 的 auto 分组计算。
                .on_children_prepainted(move |bounds, _, _| {
                    let mut widths = widths_for_page.borrow_mut();
                    for (offset, bounds) in bounds
                        .iter()
                        .skip(empty_before)
                        .take(page_card_count)
                        .enumerate()
                    {
                        if let Some(slot) = widths.get_mut(page_card_start + offset) {
                            *slot = Some(bounds.size.width.as_f32());
                        }
                    }
                })
                .flex()
                .style_with(move |s| {
                    s.size.width = Some(relative(page_width).into());
                    s.flex_shrink = Some(0.0);
                    s.gap = gap_refinement(0.0, 0.0);
                });
            if self.whitespace {
                page_el = match self.align {
                    CarouselAlign::Start => page_el.justify_start(),
                    CarouselAlign::Center => page_el.justify_center(),
                    CarouselAlign::End => page_el.justify_end(),
                };
            }
            if self.gap > 0.0 {
                page_el = page_el.style_with(move |s| s.gap = gap_refinement(self.gap, 0.0));
            }
            if empty_before > 0 {
                page_el = page_el.child(div().flex_1());
            }
            for card in page_cards.drain(..) {
                let index = card_index;
                let label = card.aria_label.unwrap_or_else(|| {
                    SharedString::from(format!("{} of {}", index + 1, total.max(1)))
                });
                let auto_size = card.auto_size;
                let mut card_el = div()
                    .id(ElementId::Name(
                        format!("{}-carousel-card-{index}", self.id).into(),
                    ))
                    .debug_selector(move || format!("carousel-card-{index}"))
                    .role(Role::TabPanel)
                    .aria_label(label);
                if auto_size {
                    card_el = card_el.flex_none().style_with(|s| {
                        s.min_size.width = Some(px(0.0).into());
                        s.max_size.width = Some(relative(1.0).into());
                    });
                } else {
                    card_el = card_el
                        .flex_1()
                        .style_with(|s| s.min_size.width = Some(px(0.0).into()));
                }
                if elevated {
                    let card_shadow = shadow.clone();
                    card_el = card_el
                        .overflow_hidden()
                        .style_with(move |s| {
                            s.corner_radii = corners_refinement(radius);
                            s.box_shadow = Some(card_shadow.clone());
                        });
                }
                page_el = page_el.child(card_el.children(card.children));
                card_index += 1;
            }
            let empty_after = if !self.whitespace && page + 1 == pages && !card_index.is_multiple_of(group) {
                match self.align {
                    CarouselAlign::Start => group - card_index % group,
                    CarouselAlign::Center => {
                        group - card_index % group - (group - card_index % group) / 2
                    }
                    CarouselAlign::End => 0,
                }
            } else {
                0
            };
            for _ in 0..empty_after {
                page_el = page_el.child(div().flex_1());
            }
            pages_el.push(Some(page_el));
        }
        drop(cards);

        let viewport_content: AnyElement = if fading {
            let current = pages_el
                .get_mut(active)
                .and_then(Option::take)
                .unwrap_or_else(div)
                .with_animation(
                    ElementId::Name(format!("{}-carousel-fade-{}", self.id, active).into()),
                    Animation::new(Duration::from_millis(MotionDuration::Slow.ms()))
                        .with_easing(fluent_base::easing(fluent_tokens::Curve::DecelerateMid)),
                    |el, delta| el.opacity(delta),
                )
                .into_any_element();
            let previous = fade_from
                .and_then(|index| pages_el.get_mut(index).and_then(Option::take))
                .map(|page| {
                    page.absolute()
                        .style_with(|s| {
                            s.inset.left = Some(px(0.0).into());
                            s.inset.top = Some(px(0.0).into());
                            s.inset.right = Some(px(0.0).into());
                            s.inset.bottom = Some(px(0.0).into());
                        })
                        .into_any_element()
                });
            div()
                .relative()
                .children(previous)
                .child(current)
                .into_any_element()
        } else {
            let strip = div().flex().style_with(|s| {
                s.size.width = Some(relative(pages as f32).into());
                s.flex_shrink = Some(0.0);
                s.margin.left = Some(relative(-(active as f32)).into());
            });
            let strip = strip.children(pages_el.into_iter().flatten());
            let spring = SpringAnimation::new(spring_with_damping(MotionDuration::Slow, 1.0))
                .to(active as f32 + drag_offset);
            strip
                .with_spring(
                    ElementId::Name(format!("{}-carousel-strip", self.id).into()),
                    spring,
                    move |el, value| {
                        el.style_with(move |s| {
                            s.margin.left = Some(relative(-value).into());
                        })
                    },
                )
                .into_any_element()
        };

        // ------------------------------------------------------------------
        // 导航控件
        // ------------------------------------------------------------------
        let (mut nav_container, overlay) = if !self.navigation {
            (None, false)
        } else {
            let arrow_focus = |name: &str, window: &mut Window, cx: &mut App| {
                window
                    .use_keyed_state(
                        ElementId::NamedChild(
                            Arc::new(ElementId::Name(
                                format!("{}-carousel-arrows", self.id).into(),
                            )),
                            name.into(),
                        ),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
            };
            let prev_focus = arrow_focus("prev", window, cx);
            let next_focus = arrow_focus("next", window, cx);
            let autoplay_focus = arrow_focus("autoplay", window, cx);
            let prev_disabled = !self.circular && active == 0;
            let next_disabled = !self.circular && active + 1 >= pages;
            let step_for_prev = step.clone();
            let step_for_next = step.clone();
            let prev = focusable_nav(
                ElementId::Name(format!("{}-carousel-prev", self.id).into()),
                ArrowSpec {
                    label: SharedString::from("Go to previous"),
                    icon: IconName::ChevronLeft,
                    debug: "carousel-prev",
                },
                prev_focus,
                &theme,
                prev_disabled,
                move |window, cx| step_for_prev(-1, window, cx),
            );
            let next = focusable_nav(
                ElementId::Name(format!("{}-carousel-next", self.id).into()),
                ArrowSpec {
                    label: SharedString::from("Go to next"),
                    icon: IconName::ChevronRight,
                    debug: "carousel-next",
                },
                next_focus,
                &theme,
                next_disabled,
                move |window, cx| step_for_next(1, window, cx),
            );

            let autoplay = if self.autoplay_button {
                let on = state.read(cx).autoplay;
                let state_for_toggle = state.clone();
                let label = if on {
                    "Stop autoplay"
                } else {
                    "Start autoplay"
                };
                let focus_color = c.stroke_focus_2;
                let bg = if theme.is_high_contrast() {
        c.neutral_background_1
    } else {
        c.neutral_background_1.alpha(0.7)
    };
                let hover_bg = c.neutral_background_1;
                let fg = c.neutral_foreground_2;
                let radius = theme.radius(Radius::Medium);
                let focus_for_mouse = autoplay_focus.clone();
                Some(
                    div()
                        .id(ElementId::Name(
                            format!("{}-carousel-autoplay", self.id).into(),
                        ))
                        .debug_selector(|| "carousel-autoplay".into())
                        .track_focus(&autoplay_focus)
                        .tab_stop(true)
                        .role(Role::Button)
                        .aria_label(label)
                        .aria_toggled(if on { Toggled::True } else { Toggled::False })
                        .flex()
                        .items_center()
                        .justify_center()
                        .style_with(move |s| {
                            s.size.width = Some(px(32.0).into());
                            s.size.height = Some(px(32.0).into());
                            s.corner_radii = corners_refinement(radius);
                            s.border_widths = border_refinement(2.0);
                            s.border_color = Some(Color::TRANSPARENT.hsla());
                            s.background = Some(bg.hsla().into());
                        })
                        .hover(move |mut s| {
                            s.background = Some(hover_bg.hsla().into());
                            s
                        })
                        .focus_visible(move |mut s| {
                            s.border_color = Some(focus_color.hsla());
                            s
                        })
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            focus_for_mouse.focus(window, cx);
                        })
                        .on_click(move |_, window, cx| {
                            state_for_toggle.update(cx, |state, cx| {
                                let next = !state.autoplay;
                                state.set_autoplay(next, cx);
                            });
                            window.refresh();
                        })
                        .child(
                            div()
                                .font_family(theme.font_family)
                                .text_size(px(13.0))
                                .text_color(fg.hsla())
                                .child(if on { "⏸" } else { "▶" }),
                        )
                        .into_any_element(),
                )
            } else {
                None
            };

            let mut nav_focuses = Vec::with_capacity(pages);
            let mut dots: Vec<AnyElement> = Vec::with_capacity(pages);
            for page in 0..pages {
                let focus = window
                    .use_keyed_state(
                        ElementId::NamedChild(
                            Arc::new(ElementId::Name(
                                format!("{}-carousel-nav", self.id).into(),
                            )),
                            format!("focus-{page}").into(),
                        ),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone();
                nav_focuses.push(focus.clone());
                dots.push(build_nav_dot(
                    ElementId::Name(format!("{}-carousel-nav-{page}", self.id).into()),
                    page,
                    page == active,
                    focus,
                    &theme,
                    self.nav_appearance,
                    go_to.clone(),
                ));
            }

            let nav_pill = {
                let focuses = nav_focuses.clone();
                let pages_for_keys = pages;
                div()
                    .id(ElementId::Name(format!("{}-carousel-nav-list", self.id).into()))
                    .debug_selector(|| "carousel-nav".into())
                    .role(Role::TabList)
                    .flex()
                    .items_center()
                    .style_with(move |s| {
                        s.gap = gap_refinement(2.0, 0.0);
                        s.padding = padding_refinement(2.0, 4.0);
                        s.background = Some(if theme.is_high_contrast() {
                            c.neutral_background_1
                        } else {
                            c.neutral_background_1.alpha(0.7)
                        }.hsla().into());
                        s.corner_radii = corners_refinement(theme.radius(Radius::XLarge));
                    })
                    .on_key_down(move |event, window, cx| {
                        let current = focuses.iter().position(|focus| focus.is_focused(window));
                        let Some(current) = current else {
                            return;
                        };
                        let target = match event.keystroke.key.as_str() {
                            "left" => current.checked_sub(1),
                            "right" if current + 1 < pages_for_keys => Some(current + 1),
                            "home" => Some(0),
                            "end" => Some(pages_for_keys.saturating_sub(1)),
                            _ => None,
                        };
                        if let Some(target) = target {
                            focuses[target].focus(window, cx);
                        }
                    })
                    .children(dots)
            };

            let row = |gap: f32| {
                div()
                    .flex()
                    .items_center()
                    .style_with(move |s| s.gap = gap_refinement(gap, 0.0))
            };
            let layout = self.nav_layout;
            let container: Div = match layout {
                CarouselNavLayout::Inline => row(8.0)
                    .justify_center()
                    .style_with(|s| s.margin.top = Some(px(12.0).into()))
                    .w_full()
                    .child(prev)
                    .child(nav_pill)
                    .children(autoplay)
                    .child(next),
                CarouselNavLayout::InlineWide => row(8.0)
                    .style_with(|s| s.margin.top = Some(px(12.0).into()))
                    .w_full()
                    .child(prev)
                    .child(div().flex_1())
                    .child(nav_pill)
                    .child(div().flex_1())
                    .children(autoplay)
                    .child(next),
                CarouselNavLayout::Overlay => row(8.0)
                    .absolute()
                    .justify_center()
                    .style_with(|s| {
                        s.inset.left = Some(px(0.0).into());
                        s.inset.right = Some(px(0.0).into());
                        s.inset.bottom = Some(px(12.0).into());
                    })
                    .child(prev)
                    .child(nav_pill)
                    .children(autoplay)
                    .child(next),
                CarouselNavLayout::OverlayWide => row(8.0)
                    .absolute()
                    .style_with(|s| {
                        s.inset.left = Some(px(12.0).into());
                        s.inset.right = Some(px(12.0).into());
                        s.inset.bottom = Some(px(12.0).into());
                    })
                    .child(prev)
                    .child(div().flex_1())
                    .child(nav_pill)
                    .child(div().flex_1())
                    .children(autoplay)
                    .child(next),
                CarouselNavLayout::OverlayExpanded => div()
                    .absolute()
                    .style_with(|s| {
                        s.inset.left = Some(px(0.0).into());
                        s.inset.right = Some(px(0.0).into());
                        s.inset.top = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                    })
                    .child(
                        div()
                            .absolute()
                            .style_with(move |s| {
                                s.inset.left = Some(px(12.0).into());
                                s.inset.top = Some(relative(0.5).into());
                                s.margin.top = Some(px(-16.0).into());
                            })
                            .child(prev),
                    )
                    .child(
                        div()
                            .absolute()
                            .style_with(move |s| {
                                s.inset.right = Some(px(12.0).into());
                                s.inset.top = Some(relative(0.5).into());
                                s.margin.top = Some(px(-16.0).into());
                            })
                            .child(next),
                    )
                    .child(
                        row(8.0)
                            .absolute()
                            .justify_center()
                            .style_with(|s| {
                                s.inset.left = Some(px(0.0).into());
                                s.inset.right = Some(px(0.0).into());
                                s.inset.bottom = Some(px(12.0).into());
                            })
                            .child(nav_pill)
                            .children(autoplay),
                    ),
            };
            let overlay = !matches!(layout, CarouselNavLayout::Inline | CarouselNavLayout::InlineWide);
            (Some(container), overlay)
        };

        let mut viewport = div()
            .on_children_prepainted({
                let width_cell = width_cell.clone();
                let auto_group = auto_group.clone();
                let auto_flags = auto_flags.clone();
                let card_widths = card_widths.clone();
                let gap = self.gap;
                let divisor = if fading { 1.0 } else { pages as f32 };
                move |bounds, window, _| {
                    let Some(bounds) = bounds.first() else {
                        return;
                    };
                    let width = bounds.size.width.as_f32() / divisor;
                    let width_changed = (width_cell.get() - width).abs() > 0.5;
                    width_cell.set(width);
                    if auto_mode && width > 0.0 {
                        let widths = card_widths.borrow();
                        let max_auto = widths
                            .iter()
                            .zip(auto_flags.iter())
                            .filter(|(_, auto_size)| **auto_size)
                            .filter_map(|(width, _)| *width)
                            .fold(0.0f32, f32::max);
                        drop(widths);
                        if max_auto > 0.0 {
                            let next = (((width + gap) / (max_auto + gap)).floor() as usize)
                                .clamp(1, total.max(1));
                            if auto_group.get() != next {
                                auto_group.set(next);
                                window.request_animation_frame();
                                window.refresh();
                                return;
                            }
                        }
                    }
                    if width_changed {
                        window.request_animation_frame();
                        window.refresh();
                    }
                }
            })
            .id(ElementId::Name(format!("{}-carousel-viewport", self.id).into()))
            .debug_selector(|| "carousel-viewport".into())
            .relative()
            .overflow_hidden()
            .child(viewport_content);
        if overlay && let Some(nav) = nav_container.take() {
            viewport = viewport.child(nav);
        }
        if self.draggable {
            let state_for_down = state.clone();
            let state_for_move = state.clone();
            let state_for_up = state.clone();
            let state_for_up_out = state.clone();
            let width_for_move = width_cell.clone();
            viewport = viewport
                .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    let now = cx.background_executor().now();
                    state_for_down.update(cx, |state, _| {
                        state.begin_drag(event.position.x.as_f32(), now);
                    });
                })
                .on_mouse_move(move |event, window, cx| {
                    let state = state_for_move.clone();
                    if state.read(cx).drag_start_x.is_some() {
                        let width = width_for_move.get();
                        let now = cx.background_executor().now();
                        state.update(cx, |state, _| {
                            state.update_drag(event.position.x.as_f32(), width, now);
                        });
                        window.refresh();
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    state_for_up.update(cx, |state, cx| state.end_drag(cx));
                    window.refresh();
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    state_for_up_out.update(cx, |state, cx| state.end_drag(cx));
                    window.refresh();
                });
        }

        let elevated = self.appearance == CarouselAppearance::Elevated;
        let mut root = div()
            .id(ElementId::Name(format!("{}-carousel", self.id).into()))
            .role(Role::Region)
            .aria_label(
                self.aria_label
                    .clone()
                    .unwrap_or_else(|| SharedString::from("Carousel")),
            )
            .flex()
            .flex_col()
            .child(viewport);
        if elevated {
            root = root.style_with(|s| {
                s.margin.top = Some(px(16.0).into());
                s.margin.right = Some(px(16.0).into());
                s.margin.bottom = Some(px(16.0).into());
                s.margin.left = Some(px(16.0).into());
                s.padding = padding_refinement(16.0, 16.0);
            });
        }
        if !overlay && let Some(nav) = nav_container.take() {
            root = root.child(nav);
        }
        root
    }
}
