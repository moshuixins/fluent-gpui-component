//! Fluent 浮层(Popover / Flyout)。
//!
//! 定位、锚点、外部点击关闭、Esc 关闭全部由 `gpui-base` 的 [`gpui_base::Popover`]
//! 负责 —— 它是自包含的(用 keyed state 管开关,内置定位器),不需要额外宿主。
//!
//! 我们只决定面板长什么样。与 React v9 的 `PopoverSurface`(`usePopoverSurfaceStyles`)
//! 对齐:
//!
//! - `colorNeutralBackground1` 底、`colorNeutralForeground1` 文字、4px 圆角;
//! - 1px 透明描边(占位,不画可见边);
//! - shadow16(0 0 2 ambient + 0 8 16 key);
//! - 内边距按 `size`:small 12 / medium(默认)16 / large 20;
//! - 正文 body1(14/20)。
//!
//! 菜单的宿主面板需要 4px 内边距(Fluent 的 `MenuPopover`),用 [`Popover::padding`]
//! 覆盖。

use fluent_base::{
    ActiveTheme, BasePopover, ColorExt, StyleBuilderExt, corners_refinement, padding_refinement,
};
use fluent_tokens::{Curve, Duration as MotionDuration, Radius, TextRole, Theme};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, BoxShadow, ElementId, FocusHandle, IntoElement,
    ParentElement, RenderOnce, Styled, Window, div, point, prelude::FluentBuilder as _, px,
};

type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type OpenChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type ContentBuilder = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// 面板尺寸。对应 Fluent `PopoverSurface` 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PopoverSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl PopoverSize {
    fn padding(self) -> f32 {
        match self {
            PopoverSize::Small => 12.0,
            PopoverSize::Medium => 16.0,
            PopoverSize::Large => 20.0,
        }
    }
}

fn panel_style(theme: &Theme, padding: f32) -> impl FnOnce(&mut gpui::StyleRefinement) + 'static {
    let theme = *theme;
    let metrics = TextRole::Body1.style();
    move |s: &mut gpui::StyleRefinement| {
        s.background = Some(theme.colors.neutral_background_1.hsla().into());
        s.corner_radii = corners_refinement(theme.radius(Radius::Medium));
        // Fluent 的面板带 1px 透明描边(占位,不画可见边)。
        s.border_widths = fluent_base::border_refinement(1.0);
        s.border_color = Some(fluent_tokens::Color::TRANSPARENT.hsla());
        s.padding = padding_refinement(padding, padding);
        s.text.font_family = Some(theme.font_family.into());
        s.text.font_size = Some(px(metrics.size()).into());
        s.text.line_height = Some(px(metrics.line_height()).into());
        // shadow16:0 0 2 ambient + 0 8 16 key。
        s.box_shadow = Some(vec![
            BoxShadow {
                color: theme.colors.shadow_key.hsla(),
                offset: point(px(0.0), px(8.0)),
                blur_radius: px(16.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: theme.colors.shadow_ambient.hsla(),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ]);
    }
}

/// Fluent 弹出层。
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: TriggerBuilder,
    content: ContentBuilder,
    offset: f32,
    anchor: Option<gpui::Anchor>,
    open: Option<bool>,
    default_open: bool,
    size: PopoverSize,
    padding: Option<f32>,
    on_open_change: Option<OpenChangeHandler>,
    track_focus: Option<FocusHandle>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: Box::new(|_, _, _| div().into_any_element()),
            content: Box::new(|_, _| div().into_any_element()),
            offset: 4.0,
            anchor: None,
            open: None,
            default_open: false,
            size: PopoverSize::Medium,
            padding: None,
            on_open_change: None,
            track_focus: None,
        }
    }

    /// 触发器。`open` 是当前开合状态,可用来让按钮呈现选中态。
    pub fn trigger(
        mut self,
        build: impl FnOnce(bool, &Window, &App) -> AnyElement + 'static,
    ) -> Self {
        self.trigger = Box::new(build);
        self
    }

    pub fn content(
        mut self,
        build: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Box::new(build);
        self
    }

    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// 弹层相对触发器的锚点(子菜单用 `Anchor::RightCenter`)。
    pub fn anchor(mut self, anchor: gpui::Anchor) -> Self {
        self.anchor = Some(anchor);
        self
    }

    /// 面板内边距档位。对应 Fluent `PopoverSurface` 的 `size`。
    pub fn size(mut self, size: PopoverSize) -> Self {
        self.size = size;
        self
    }

    /// 开合状态变化回调(鼠标点击触发器、Esc、外部点击都会触发)。
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }

    /// 直接指定内边距(覆盖 `size`)。菜单面板用 4px。
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    /// 打开时把焦点移到这个句柄(通常是面板里的列表/第一个控件)。
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.track_focus = Some(handle.clone());
        self
    }

    /// 受控开合。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let content = self.content;
        let padding = self.padding.unwrap_or_else(|| self.size.padding());
        let popover_id = self.id.clone();
        let on_open_change = self.on_open_change;
        let track_focus = self.track_focus;

        let mut popover = BasePopover::new(self.id)
            .trigger_with(self.trigger)
            .offset(px(self.offset))
            .when_some(self.anchor, |this, anchor| this.anchor(anchor))
            .default_open(self.default_open)
            .when_some(track_focus, |this, handle| this.track_focus(&handle))
            .when_some(on_open_change, |this, handler| {
                this.on_open_change(move |open, window, cx| handler(open, window, cx))
            })
            .content(move |_state, window, cx| {
                // 面板主题在闭包里取:这里的 cx 是 PopoverState 的上下文。
                let theme = *cx.theme();
                // PopoverSurfaceMotion:400ms 淡入(React 还带 10px 方向滑动;
                // gpui 没有 transform,这里只做淡入)。
                div()
                    .style_with(panel_style(&theme, padding))
                    .child(content(window, cx))
                    .with_animation(
                        ElementId::NamedChild(
                            std::sync::Arc::new(popover_id.clone()),
                            "surface".into(),
                        ),
                        Animation::new(std::time::Duration::from_millis(
                            MotionDuration::Slower.ms(),
                        ))
                        .with_easing(fluent_base::easing(Curve::DecelerateMid)),
                        |el, delta| el.opacity(delta),
                    )
                    .into_any_element()
            });

        if let Some(open) = self.open {
            popover = popover.open(open);
        }
        popover
    }
}
