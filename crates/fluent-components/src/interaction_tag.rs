//! Fluent 2 交互标签与标签组。
//!
//! 对应 React v9 `InteractionTag` / `TagGroup`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | filled(默认)/ outline / brand |
//! | `size` | extra-small(20)/ small(24)/ medium(32) |
//! | `shape` | rounded(默认)/ circular |
//! | `selected` | 选中态改用 selected 底色 |
//! | `dismissible` | 右侧独立关闭段,回调 `onDismiss` |
//! | `on_click` | 主区域点击/键盘激活 |
//! | `icon` / `secondary_text` | 主区域内容 |
//!
//! 主区域与关闭段各有自己的焦点与 hover/pressed 底色;关闭段用 1px 分隔线
//! 与主区域隔开。`TagGroup` 是 `role=list` 的换行容器,gap 8。

use fluent_base::{
    ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement, gap_refinement,
    padding_refinement,
};
use fluent_tokens::{Color, Radius, TextRole};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;
use crate::icon::{Icon, IconName};

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum InteractionTagAppearance {
    #[default]
    Filled,
    Outline,
    Brand,
}

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum InteractionTagSize {
    ExtraSmall,
    Small,
    #[default]
    Medium,
}

impl InteractionTagSize {
    fn height(self) -> f32 {
        match self {
            InteractionTagSize::ExtraSmall => 20.0,
            InteractionTagSize::Small => 24.0,
            InteractionTagSize::Medium => 32.0,
        }
    }

    fn padding_h(self) -> f32 {
        match self {
            InteractionTagSize::ExtraSmall => 6.0,
            InteractionTagSize::Small => 8.0,
            InteractionTagSize::Medium => 12.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            InteractionTagSize::ExtraSmall | InteractionTagSize::Small => TextRole::Caption1,
            InteractionTagSize::Medium => TextRole::Body1,
        }
    }

    fn icon(self) -> f32 {
        match self {
            InteractionTagSize::ExtraSmall | InteractionTagSize::Small => 12.0,
            InteractionTagSize::Medium => 16.0,
        }
    }
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum InteractionTagShape {
    #[default]
    Rounded,
    Circular,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Fluent 交互标签。
#[derive(IntoElement)]
pub struct InteractionTag {
    id: SharedString,
    primary_text: SharedString,
    secondary_text: Option<SharedString>,
    appearance: InteractionTagAppearance,
    size: InteractionTagSize,
    shape: InteractionTagShape,
    icon: Option<AnyElement>,
    selected: bool,
    dismissible: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_dismiss: Option<DismissHandler>,
}

impl InteractionTag {
    pub fn new(id: impl Into<SharedString>, primary_text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            primary_text: primary_text.into(),
            secondary_text: None,
            appearance: InteractionTagAppearance::Filled,
            size: InteractionTagSize::Medium,
            shape: InteractionTagShape::Rounded,
            icon: None,
            selected: false,
            dismissible: false,
            disabled: false,
            on_click: None,
            on_dismiss: None,
        }
    }

    pub fn appearance(mut self, appearance: InteractionTagAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: InteractionTagSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: InteractionTagShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn secondary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_text = Some(text.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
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

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for InteractionTag {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let radius = match self.shape {
            InteractionTagShape::Rounded => theme.radius(Radius::Medium),
            InteractionTagShape::Circular => theme.radius(Radius::Circular),
        };
        let text = self.size.text().style();
        let height = self.size.height();
        let padding = self.size.padding_h();
        let icon_size = self.size.icon();

        let (bg, fg, border) = if self.disabled {
            (
                Color::TRANSPARENT,
                c.neutral_foreground_disabled,
                c.neutral_stroke_disabled,
            )
        } else if self.selected {
            match self.appearance {
                InteractionTagAppearance::Brand => (
                    c.brand_background_selected,
                    c.neutral_foreground_on_brand,
                    c.brand_background_selected,
                ),
                _ => (
                    c.neutral_background_1_selected,
                    c.neutral_foreground_1,
                    c.neutral_stroke_1,
                ),
            }
        } else {
            match self.appearance {
                InteractionTagAppearance::Filled => (
                    c.neutral_background_3,
                    c.neutral_foreground_2,
                    Color::TRANSPARENT,
                ),
                InteractionTagAppearance::Outline => (
                    Color::TRANSPARENT,
                    c.neutral_foreground_2,
                    c.neutral_stroke_1,
                ),
                InteractionTagAppearance::Brand => (
                    c.brand_background,
                    c.neutral_foreground_on_brand,
                    Color::TRANSPARENT,
                ),
            }
        };
        let hover_bg = if self.appearance == InteractionTagAppearance::Brand {
            c.brand_background_hover
        } else {
            c.neutral_background_3_hover
        };
        let pressed_bg = if self.appearance == InteractionTagAppearance::Brand {
            c.brand_background_pressed
        } else {
            c.neutral_background_3_pressed
        };
        let secondary_color = if self.appearance == InteractionTagAppearance::Brand
            && !self.selected
        {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_foreground_3
        };
        let divider = if self.disabled {
            c.neutral_stroke_disabled
        } else if self.appearance == InteractionTagAppearance::Brand {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_stroke_2
        };
        let focus_color = c.stroke_focus_2;
        let disabled = self.disabled;
        let selected = self.selected;
        let brand = self.appearance == InteractionTagAppearance::Brand;

        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-interaction-tag-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!disabled);
        let dismiss_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-interaction-tag-dismiss-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!disabled && self.dismissible);

        let mut root = div()
            .id(ElementId::Name(format!("{}-interaction-tag", self.id).into()))
            .debug_selector(|| "interaction-tag".into())
            .role(Role::Group)
            .flex()
            .items_center()
            .style_with(move |s| {
                s.size.height = Some(px(height).into());
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.border_widths = border_refinement(1.0);
                s.border_color = Some(border.hsla());
                s.text.color = Some(fg.hsla());
                s.gap = gap_refinement(4.0, 0.0);
            })
            .font_family(theme.font_family)
            .text_size(px(text.size()))
            .line_height(px(text.line_height()));

        let primary = {
            let focus_for_press = focus.clone();
            let on_click = self.on_click.clone();
            let mut primary = div()
                .id(ElementId::Name(
                    format!("{}-interaction-tag-primary", self.id).into(),
                ))
                .role(Role::Button)
                .aria_label(self.primary_text.clone())
                .flex()
                .items_center()
                .style_with(move |s| {
                    s.size.height = Some(px(height).into());
                    s.padding = padding_refinement(0.0, padding);
                    s.gap = gap_refinement(4.0, 0.0);
                    if self.dismissible {
                        s.corner_radii = corners_refinement(radius);
                    }
                })
                .when(!disabled, |this| {
                    this.track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |mut s| {
                            if !selected {
                                s.background = Some(hover_bg.hsla().into());
                            }
                            s
                        })
                        .active(move |mut s| {
                            s.background = Some(pressed_bg.hsla().into());
                            s
                        })
                        .focus_visible(move |mut s| {
                            s.box_shadow = Some(vec![gpui::BoxShadow {
                                color: focus_color.hsla(),
                                offset: gpui::point(px(0.0), px(0.0)),
                                blur_radius: px(0.0),
                                spread_radius: px(1.5),
                                inset: true,
                            }]);
                            s
                        })
                        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            focus_for_press.focus(window, cx);
                        })
                        .on_click(move |event, window, cx| {
                            if let Some(handler) = on_click.as_ref() {
                                handler(event, window, cx);
                            }
                        })
                });
            if let Some(icon) = self.icon {
                primary = primary.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .line_height(gpui::relative(1.0))
                        .text_size(px(icon_size))
                        .child(icon),
                );
            }
            primary = primary.child(div().truncate().child(self.primary_text.clone()));
            if let Some(secondary) = self.secondary_text {
                primary = primary.child(
                    div()
                        .truncate()
                        .text_color(secondary_color.hsla())
                        .child(secondary),
                );
            }
            primary
        };
        root = root.child(primary);

        if self.dismissible {
            let on_dismiss = self.on_dismiss;
            let focus_for_press = dismiss_focus.clone();
            let dismiss_hover = if brand {
                c.brand_background_pressed
            } else {
                c.neutral_background_3_pressed
            };
            root = root.child(
                div()
                    .id(ElementId::Name(
                        format!("{}-interaction-tag-dismiss", self.id).into(),
                    ))
                    .debug_selector(|| "interaction-tag-dismiss".into())
                    .role(Role::Button)
                    .aria_label("Dismiss")
                    .flex()
                    .items_center()
                    .justify_center()
                    .style_with(move |s| {
                        s.size.width = Some(px(height).into());
                        s.size.height = Some(px(height).into());
                        s.border_widths.left = Some(px(1.0).into());
                        s.border_color = Some(divider.hsla());
                        s.corner_radii = corners_refinement(radius);
                    })
                    .when(!disabled, |this| {
                        this.track_focus(&dismiss_focus)
                            .cursor_pointer()
                            .hover(move |mut s| {
                                s.background = Some(dismiss_hover.hsla().into());
                                s
                            })
                            .focus_visible(move |mut s| {
                                s.box_shadow = Some(vec![gpui::BoxShadow {
                                    color: focus_color.hsla(),
                                    offset: gpui::point(px(0.0), px(0.0)),
                                    blur_radius: px(0.0),
                                    spread_radius: px(1.5),
                                    inset: true,
                                }]);
                                s
                            })
                            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                                focus_for_press.focus(window, cx);
                            })
                            .on_click(move |_, window, cx| {
                                if let Some(handler) = on_dismiss.as_ref() {
                                    handler(window, cx);
                                }
                            })
                    })
                    .text_size(px(icon_size))
                    .line_height(gpui::relative(1.0))
                    .child(
                        Icon::new(IconName::Dismiss)
                            .size(icon_size)
                            .color(fg),
                    ),
            );
        }

        root
    }
}

/// 标签组:`role=list`、自动换行、gap 8。
#[derive(IntoElement)]
pub struct TagGroup {
    id: SharedString,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl TagGroup {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl ParentElement for TagGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TagGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(ElementId::Name(format!("{}-tag-group", self.id).into()))
            .role(Role::List)
            .when_some(self.aria_label, |this, label| this.aria_label(label))
            .flex()
            .flex_wrap()
            .style_with(|s| s.gap = gap_refinement(8.0, 0.0))
            .children(self.children)
    }
}
