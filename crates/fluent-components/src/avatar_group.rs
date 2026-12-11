//! Fluent 2 头像组。
//!
//! 对应 React v9 `AvatarGroup`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `layout` | stack(默认,负间距叠放)/ spread(平铺) |
//! | `size` | 组的头像尺寸(Avatar 由调用方创建,请与之保持一致) |
//! | `max` | 最多显示几个,其余用 `+N` 溢出头像表示 |
//! | `on_overflow_click` | 点击/键盘激活溢出头像(通常打开名单 Popover) |
//! | `overflow` | 自定义溢出元素 |
//!
//! 每个头像外圈有 2px `NeutralBackground1` 分隔环;叠放间距为头像尺寸的
//! 30%。`Pie` 布局在 React 里是扇形裁剪,gpui 没有裁剪路径,这里提供
//! `Pie` 枚举但按 stack 近似渲染(已知差异)。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement};
use fluent_tokens::Radius;
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::avatar::AvatarSize;

type OverflowHandler = std::rc::Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// 排列方式。对应 Fluent 的 `layout`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AvatarGroupLayout {
    #[default]
    Stack,
    Spread,
    /// React 的扇形布局;gpui 无法裁剪,按 stack 近似。
    Pie,
}

/// Fluent 头像组。
#[derive(IntoElement)]
pub struct AvatarGroup {
    id: SharedString,
    layout: AvatarGroupLayout,
    size: AvatarSize,
    avatars: Vec<AnyElement>,
    overflow: Option<AnyElement>,
    max: Option<usize>,
    aria_label: Option<SharedString>,
    on_overflow_click: Option<OverflowHandler>,
}

impl AvatarGroup {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            layout: AvatarGroupLayout::Stack,
            size: AvatarSize::Size32,
            avatars: Vec::new(),
            overflow: None,
            max: None,
            aria_label: None,
            on_overflow_click: None,
        }
    }

    pub fn layout(mut self, layout: AvatarGroupLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatars.push(avatar.into_any_element());
        self
    }

    /// 最展示多少个,其余折叠为 `+N`。
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// 自定义溢出内容(替代默认 `+N` 圆形头像)。
    pub fn overflow(mut self, overflow: impl IntoElement) -> Self {
        self.overflow = Some(overflow.into_any_element());
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 溢出头像被点击/键盘激活时回调隐藏人数。
    pub fn on_overflow_click(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_overflow_click = Some(std::rc::Rc::new(handler));
        self
    }
}

impl ParentElement for AvatarGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.avatars.extend(elements);
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let size = self.size.px();
        let overlap = size * 0.3;
        let ring = c.neutral_background_1;
        let overflow_bg = c.neutral_background_3;
        let overflow_fg = c.neutral_foreground_2;
        let hover_bg = c.neutral_background_3_hover;
        let focus_color = c.stroke_focus_2;
        let family = theme.font_family;
        let radius = theme.radius(Radius::Circular);
        let total = self.avatars.len();
        let visible_count = self.max.unwrap_or(total).min(total);
        let hidden = total - visible_count;
        let layout = self.layout;
        let spread = layout == AvatarGroupLayout::Spread;

        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-avatar-group-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(self.on_overflow_click.is_some() && hidden > 0);

        let mut root = div()
            .id(ElementId::Name(format!("{}-avatar-group", self.id).into()))
            .debug_selector(|| "avatar-group".into())
            .role(Role::Group)
            .when_some(self.aria_label.clone(), |this, label| this.aria_label(label))
            .flex()
            .items_center()
            .style_with(move |s| {
                if spread {
                    s.gap = gap_refinement(4.0, 0.0);
                }
            });

        let mut overflow = self.overflow;
        let mut on_overflow_click = self.on_overflow_click;

        for (index, avatar) in self.avatars.into_iter().take(visible_count).enumerate() {
            let item = div()
                .flex_none()
                .relative()
                .style_with(move |s| {
                    s.size.width = Some(px(size).into());
                    s.size.height = Some(px(size).into());
                    s.corner_radii = corners_refinement(radius);
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: ring.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(2.0),
                        inset: false,
                    }]);
                    if !spread && index > 0 {
                        s.margin.left = Some(px(-overlap).into());
                    }
                })
                .child(avatar);
            root = root.child(item);
        }

        if hidden > 0 {
            let overflow_element = overflow.take().unwrap_or_else(|| {
                let badge = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(move |s| {
                        s.size.width = Some(px(size).into());
                        s.size.height = Some(px(size).into());
                        s.corner_radii = corners_refinement(radius);
                        s.background = Some(overflow_bg.hsla().into());
                        s.text.color = Some(overflow_fg.hsla());
                        s.box_shadow = Some(vec![gpui::BoxShadow {
                            color: ring.hsla(),
                            offset: gpui::point(px(0.0), px(0.0)),
                            blur_radius: px(0.0),
                            spread_radius: px(2.0),
                            inset: false,
                        }]);
                    })
                    .font_family(family)
                    .text_size(px((size * 0.38).max(10.0)))
                    .line_height(px(size))
                    .child(format!("+{hidden}"));
                if let Some(handler) = on_overflow_click.take() {
                    let focus_for_press = focus.clone();
                    let badge = badge
                        .id(ElementId::Name(format!("{}-avatar-group-overflow", self.id).into()))
                        .debug_selector(|| "avatar-group-overflow".into())
                        .role(Role::Button)
                        .aria_label(format!("Show {hidden} more"))
                        .track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |mut s| {
                            s.background = Some(hover_bg.hsla().into());
                            s
                        })
                        .focus_visible(move |mut s| {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(3.0),
                                inset: false,
                            }]);
                            s
                        })
                        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            focus_for_press.focus(window, cx);
                        })
                        .on_click(move |_, window, cx| handler(hidden, window, cx));
                    badge.into_any_element()
                } else {
                    badge.into_any_element()
                }
            });
            root = root.child(
                div()
                    .flex_none()
                    .relative()
                    .style_with(move |s| {
                        s.margin.left = Some(if spread { px(0.0) } else { px(-overlap) }.into());
                    })
                    .child(overflow_element),
            );
        }

        root
    }
}
