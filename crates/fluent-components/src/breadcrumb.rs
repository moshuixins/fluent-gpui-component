//! Fluent 2 面包屑。
//!
//! 对应 React v9 `Breadcrumb` / `BreadcrumbItem` / `BreadcrumbButton`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `size` | small(24)/ medium(32)/ large(40) |
//! | `divider` | 默认 `›`,可替换 |
//! | item | `icon`、`href`、`current`、`disabled`、`on_click` |
//!
//! 非当前项是 Tab 可达的按钮(Enter/Space 激活),hover 出下划线;
//! 当前项用 `Foreground1` 且不可点击,其余项用 `Foreground2`。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, gap_refinement};
use fluent_tokens::TextRole;
use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, UnderlineStyle, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::rc::Rc;
use std::sync::Arc;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BreadcrumbSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl BreadcrumbSize {
    fn height(self) -> f32 {
        match self {
            BreadcrumbSize::Small => 24.0,
            BreadcrumbSize::Medium => 32.0,
            BreadcrumbSize::Large => 40.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            BreadcrumbSize::Small => TextRole::Caption1,
            BreadcrumbSize::Medium => TextRole::Body1,
            BreadcrumbSize::Large => TextRole::Subtitle2,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 一个面包屑项。
pub struct BreadcrumbItem {
    id: SharedString,
    text: SharedString,
    icon: Option<gpui::AnyElement>,
    href: Option<SharedString>,
    current: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl BreadcrumbItem {
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            icon: None,
            href: None,
            current: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 点击后由系统浏览器打开。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// Fluent 面包屑。
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: SharedString,
    items: Vec<BreadcrumbItem>,
    size: BreadcrumbSize,
    divider: SharedString,
}

impl Breadcrumb {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            size: BreadcrumbSize::Medium,
            divider: SharedString::from("›"),
        }
    }

    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn size(mut self, size: BreadcrumbSize) -> Self {
        self.size = size;
        self
    }

    pub fn divider(mut self, divider: impl Into<SharedString>) -> Self {
        self.divider = divider.into();
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let role = self.size.text().style();
        let height = self.size.height();
        let family = theme.font_family;
        let divider_color = c.neutral_foreground_4;
        let link_color = c.neutral_foreground_2;
        let link_hover = c.neutral_foreground_1;
        let current_color = c.neutral_foreground_1;
        let disabled_color = c.neutral_foreground_disabled;
        let focus_color = c.stroke_focus_2;
        let count = self.items.len();

        let mut root = div()
            .id(ElementId::Name(format!("{}-breadcrumb", self.id).into()))
            .role(Role::Navigation)
            .flex()
            .items_center()
            .style_with(move |s| {
                s.size.height = Some(px(height).into());
                s.gap = gap_refinement(8.0, 0.0);
            })
            .font_family(family)
            .text_size(px(role.size()))
            .line_height(px(role.line_height()));

        for (index, item) in self.items.into_iter().enumerate() {
            let interactive = !item.current && !item.disabled;
            let color = if item.disabled {
                disabled_color
            } else if item.current {
                current_color
            } else {
                link_color
            };
            let entry_id = ElementId::NamedChild(
                Arc::new(ElementId::Name(format!("{}-breadcrumb", self.id).into())),
                item.id.clone(),
            );
            let focus_key =
                ElementId::NamedChild(Arc::new(entry_id.clone()), "focus".into());
            let focus = window
                .use_keyed_state(focus_key, cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
                .tab_stop(interactive);
            let focus_for_press = focus.clone();
            let href = item.href.clone();
            let handler = item.on_click.clone();

            let mut entry = div()
                .id(entry_id)
                .debug_selector(|| "breadcrumb-item".into())
                .role(if item.current {
                    Role::Group
                } else if href.is_some() {
                    Role::Link
                } else {
                    Role::Button
                })
                .aria_label(item.text.clone())
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.height = Some(px(height).into());
                    s.corner_radii = corners_refinement(2.0);
                    s.text.color = Some(color.hsla());
                    s.gap = gap_refinement(4.0, 0.0);
                })
                .when(interactive, |this| {
                    this.track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |mut s| {
                            s.text.color = Some(link_hover.hsla());
                            s.text.underline = Some(UnderlineStyle::default());
                            s
                        })
                        .focus_visible(move |mut s| {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(1.5),
                                inset: false,
                            }]);
                            s
                        })
                        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            focus_for_press.focus(window, cx);
                        })
                        .on_click(move |event, window, cx| {
                            if let Some(handler) = handler.as_ref() {
                                handler(event, window, cx);
                            } else if let Some(href) = href.as_ref() {
                                cx.open_url(href);
                            }
                        })
                });

            if let Some(icon) = item.icon {
                entry = entry.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(16.0))
                        .child(icon),
                );
            }
            entry = entry.child(item.text);
            root = root.child(entry);

            if index + 1 < count {
                root = root.child(
                    div()
                        .flex_none()
                        .line_height(gpui::relative(1.0))
                        .text_color(divider_color.hsla())
                        .child(self.divider.clone()),
                );
            }
        }

        root
    }
}
