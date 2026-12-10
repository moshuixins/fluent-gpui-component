//! Fluent 浮层(Popover / Flyout)。
//!
//! 定位、锚点、外部点击关闭、Esc 关闭全部由 `gpui-base` 的 [`gpui_base::Popover`]
//! 负责 —— 它是自包含的(用 keyed state 管开关,内置定位器),不需要额外宿主。
//!
//! 我们只决定面板长什么样:Fluent 的浮层是 `colorNeutralBackground1` 底、
//! 8px 圆角、1px 描边、双层阴影(shadow16)。

use fluent_base::{
    ActiveTheme, BasePopover, ColorExt, StyleBuilderExt, border_refinement,
    corners_refinement, padding_refinement,
};
use fluent_tokens::{Radius, Theme};
use gpui::{
    AnyElement, App, BoxShadow, ElementId, IntoElement, ParentElement, RenderOnce, Window, div,
    point, px,
};

type TriggerBuilder = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;
type ContentBuilder = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// 浮层面板的最小宽度,避免内容过窄时文字折行。
const MIN_WIDTH: f32 = 160.0;

fn panel_style(theme: &Theme) -> impl FnOnce(&mut gpui::StyleRefinement) + 'static {
    let theme = *theme;
    move |s: &mut gpui::StyleRefinement| {
        s.background = Some(theme.colors.neutral_background_1.hsla().into());
        s.corner_radii = corners_refinement(theme.radius(Radius::XLarge));
        s.border_widths = border_refinement(1.0);
        s.border_color = Some(theme.colors.neutral_stroke_2.hsla());
        s.padding = padding_refinement(6.0, 6.0);
        s.min_size.width = Some(px(MIN_WIDTH).into());
        // Fluent 的 shadow16:key 定义边缘,ambient 表达距离。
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
                blur_radius: px(8.0),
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
    open: Option<bool>,
    default_open: bool,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: Box::new(|_, _, _| div().into_any_element()),
            content: Box::new(|_, _| div().into_any_element()),
            offset: 4.0,
            open: None,
            default_open: false,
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

        let mut popover = BasePopover::new(self.id)
            .trigger_with(self.trigger)
            .offset(px(self.offset))
            .default_open(self.default_open)
            .content(move |_state, window, cx| {
                // 面板主题在闭包里取:这里的 cx 是 PopoverState 的上下文。
                let theme = *cx.theme();
                div()
                    .style_with(panel_style(&theme))
                    .child(content(window, cx))
                    .into_any_element()
            });

        if let Some(open) = self.open {
            popover = popover.open(open);
        }
        popover
    }
}
