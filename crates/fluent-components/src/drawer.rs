//! Fluent 2 抽屉。
//!
//! 覆盖层行为(焦点陷阱、Esc、点击遮罩关闭、焦点归还)来自 gpui-base 的
//! [`BaseSheet`](fluent_base::BaseSheet);这里只做 Fluent 面板:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `open` | 受控开合;关闭时请继续渲染 Drawer(用于归还焦点) |
//! | `position` | start(默认)/ end / bottom |
//! | `size` | small(320)/ medium(592)/ large(940)/ full |
//! | `title` | 头部标题 |
//! | `separator` | 头部/主体/脚部之间 1px 分隔线 |
//! | `on_open_change` | 遮罩/Esc/关闭按钮请求关闭时回调 false |
//!
//! 面板从停靠侧滑入(400ms `durationSlower` + `curveDecelerateMid`,用 inset 动画代替 transform)。
//! 已知差异:关闭是即时的(组件在 open=false 时不再绘制面板),没有退场动画。

use fluent_base::{
    ActiveTheme, BaseSheet, ColorExt, ControlSize, StyleBuilderExt, corners_refinement,
    gap_refinement, padding_refinement,
};
use fluent_tokens::{Curve, Duration as MotionDuration, TextRole};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::button::Button;

/// 停靠方向。对应 Fluent 的 `position`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DrawerPosition {
    #[default]
    Start,
    End,
    Bottom,
}

/// 尺寸。对应 Fluent 的 `size`(small 320 / medium 592 / large 940 / full)。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DrawerSize {
    Small,
    #[default]
    Medium,
    Large,
    Full,
}

impl DrawerSize {
    fn px(self) -> Option<f32> {
        match self {
            DrawerSize::Small => Some(320.0),
            DrawerSize::Medium => Some(592.0),
            DrawerSize::Large => Some(940.0),
            DrawerSize::Full => None,
        }
    }
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

struct DrawerState {
    was_open: bool,
    previous_focus: Option<FocusHandle>,
}

/// Fluent 抽屉。
#[derive(IntoElement)]
pub struct Drawer {
    id: SharedString,
    open: bool,
    position: DrawerPosition,
    size: DrawerSize,
    title: Option<SharedString>,
    separator: bool,
    closable: bool,
    children: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    on_open_change: Option<OpenChangeHandler>,
}

impl Drawer {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: false,
            position: DrawerPosition::Start,
            size: DrawerSize::Medium,
            title: None,
            separator: true,
            closable: true,
            children: Vec::new(),
            footer: Vec::new(),
            on_open_change: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn position(mut self, position: DrawerPosition) -> Self {
        self.position = position;
        self
    }

    pub fn size(mut self, size: DrawerSize) -> Self {
        self.size = size;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// 关闭请求(遮罩点击 / Esc / 关闭按钮)。调用方据此把 open 置 false。
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 脚部操作(通常是按钮)。
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer.push(footer.into_any_element());
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let state = window
            .use_keyed_state(
                ElementId::Name(format!("{}-drawer-state", self.id).into()),
                cx,
                |_, _| {
                    Rc::new(RefCell::new(DrawerState {
                        was_open: false,
                        previous_focus: None,
                    }))
                },
            )
            .read(cx)
            .clone();
        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-drawer-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        // 开合时移动/归还焦点(Sheet 的 focus trap 依赖这个句柄)。
        if self.open && !state.borrow().was_open {
            let previous = window.focused(cx);
            {
                let mut state = state.borrow_mut();
                state.was_open = true;
                state.previous_focus = previous;
            }
            focus.focus(window, cx);
        } else if !self.open && state.borrow().was_open {
            state.borrow_mut().was_open = false;
            let previous = state.borrow_mut().previous_focus.take();
            if let Some(previous) = previous {
                previous.focus(window, cx);
            }
        }

        if !self.open {
            return div().into_any_element();
        }

        let request_close: CloseHandler = {
            let on_open_change = self.on_open_change.clone();
            Rc::new(move |window, cx| {
                if let Some(handler) = on_open_change.as_ref() {
                    handler(false, window, cx);
                }
            })
        };

        let width = self.size.px();
        let position = self.position;
        let panel_bg = c.neutral_background_1;
        let border = c.neutral_stroke_2;
        let scrim = c.background_overlay;
        let shadow_ambient = c.shadow_ambient;
        let shadow_key = c.shadow_key;
        let title_role = TextRole::Subtitle2.style();
        let body_role = TextRole::Body1.style();
        let family = theme.font_family;
        let radius = theme.radius(fluent_tokens::Radius::Small);
        let separator = self.separator;
        let closable = self.closable;
        let id = self.id.clone();

        let close = {
            let request_close = request_close.clone();
            move |window: &mut Window, cx: &mut App| request_close(window, cx)
        };

        let mut panel = div()
            .id(ElementId::Name(format!("{id}-drawer-panel").into()))
            .debug_selector(|| "drawer-panel".into())
            .role(Role::Dialog)
            .when_some(self.title.clone(), |this, title| this.aria_label(title))
            .occlude()
            .absolute()
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.background = Some(panel_bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.box_shadow = Some(vec![
                    gpui::BoxShadow {
                        color: shadow_ambient.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(8.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                    gpui::BoxShadow {
                        color: shadow_key.hsla(),
                        offset: gpui::point(px(0.0), px(32.0)),
                        blur_radius: px(64.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                ]);
                match position {
                    DrawerPosition::Start => {
                        s.inset.top = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                        s.inset.left = Some(px(0.0).into());
                        if let Some(width) = width {
                            s.size.width = Some(px(width).into());
                        } else {
                            s.size.width = Some(gpui::relative(1.0).into());
                        }
                    }
                    DrawerPosition::End => {
                        s.inset.top = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                        s.inset.right = Some(px(0.0).into());
                        if let Some(width) = width {
                            s.size.width = Some(px(width).into());
                        } else {
                            s.size.width = Some(gpui::relative(1.0).into());
                        }
                    }
                    DrawerPosition::Bottom => {
                        s.inset.left = Some(px(0.0).into());
                        s.inset.right = Some(px(0.0).into());
                        s.inset.bottom = Some(px(0.0).into());
                        if let Some(height) = width {
                            s.size.height = Some(px(height).into());
                        } else {
                            s.size.height = Some(gpui::relative(1.0).into());
                        }
                    }
                }
            })
            .font_family(family)
            .text_size(px(body_role.size()))
            .line_height(px(body_role.line_height()))
            .text_color(c.neutral_foreground_1.hsla());

        // 头部
        let mut header = div()
            .flex()
            .items_center()
            .style_with(move |s| {
                s.padding = padding_refinement(16.0, 24.0);
                s.gap = gap_refinement(12.0, 0.0);
                if separator {
                    s.border_widths.bottom = Some(px(1.0).into());
                    s.border_color = Some(border.hsla());
                }
            });
        if let Some(title) = self.title.clone() {
            header = header.child(
                div()
                    .flex_1()
                    .text_size(px(title_role.size()))
                    .line_height(px(title_role.line_height()))
                    .font_weight(gpui::FontWeight::from(
                        title_role.weight.value() as f32,
                    ))
                    .child(title),
            );
        } else {
            header = header.child(div().flex_1());
        }
        if closable {
            let close = close.clone();
            header = header.child(
                Button::new(ElementId::Name(format!("{id}-drawer-close").into()))
                    .icon(div().child("✕"))
                    .subtle()
                    .size(ControlSize::Small)
                    .on_click(move |_, window, cx| close(window, cx)),
            );
        }
        panel = panel.child(header);

        // 主体
        let mut body = div()
            .id(ElementId::Name(format!("{id}-drawer-body").into()))
            .flex_1()
            .flex()
            .flex_col()
            .style_with(move |s| {
                s.padding = padding_refinement(24.0, 24.0);
                s.gap = gap_refinement(12.0, 0.0);
                s.overflow.y = Some(gpui::Overflow::Scroll);
            });
        for child in self.children {
            body = body.child(child);
        }
        panel = panel.child(body);

        // 脚部
        if !self.footer.is_empty() {
            let mut footer = div()
                .flex()
                .items_center()
                .justify_end()
                .style_with(move |s| {
                    s.padding = padding_refinement(16.0, 24.0);
                    s.gap = gap_refinement(8.0, 0.0);
                    if separator {
                        s.border_widths.top = Some(px(1.0).into());
                        s.border_color = Some(border.hsla());
                    }
                });
            for child in self.footer {
                footer = footer.child(child);
            }
            panel = panel.child(footer);
        }

        // 滑入动画:用 inset 的负偏移模拟 transform(结束帧为 0)。
        let motion_id = ElementId::Name(format!("{id}-drawer-motion").into());
        let panel = panel.with_animation(
            motion_id,
            Animation::new(std::time::Duration::from_millis(
                MotionDuration::Slower.ms(),
            ))
            .with_easing(fluent_base::easing(Curve::DecelerateMid)),
            move |el, delta| {
                let offset = 1.0 - delta;
                el.style_with(move |s| match position {
                    DrawerPosition::Start => {
                        s.inset.left = Some(px(-(width.unwrap_or(0.0)) * offset).into());
                    }
                    DrawerPosition::End => {
                        s.inset.right = Some(px(-(width.unwrap_or(0.0)) * offset).into());
                    }
                    DrawerPosition::Bottom => {
                        s.inset.bottom = Some(px(-(width.unwrap_or(0.0)) * offset).into());
                    }
                })
            },
        );

        let overlay = div().absolute().inset_0().style_with(move |s| {
            s.background = Some(scrim.hsla().into());
        });

        let sheet = BaseSheet::new(cx)
            .focus_handle(focus)
            .overlay(overlay)
            .request_close({
                let request_close = request_close.clone();
                move |window, cx| request_close(window, cx)
            })
            .surface(panel);

        sheet.into_any_element()
    }
}
