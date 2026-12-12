//! Fluent 2 标签。
//!
//! 对齐 React v9 `Tag`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | filled(默认)/ outline / brand |
//! | `size` | extra-small(20)/ small(24)/ medium(32) |
//! | `shape` | rounded(默认,4px)/ circular |
//! | `dismissible` | 末尾显示 12px 的 `✕`,回调 `on_dismiss` |
//! | `icon` | 文字前的图标 |
//! | `secondary_text` | 主文字后的弱化说明 |
//!
//! 颜色:filled 用 `NeutralBackground3`,outline 用 1px `NeutralStroke1`,
//! brand 用品牌底 + `ForegroundOnBrand`;文字统一 `Foreground2`(brand 除外)。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement};
use fluent_tokens::{Color, Radius, TextRole};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use std::rc::Rc;
use crate::icon::{Icon, IconName};

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TagAppearance {
    #[default]
    Filled,
    Outline,
    Brand,
}

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TagSize {
    ExtraSmall,
    Small,
    #[default]
    Medium,
}

impl TagSize {
    pub const fn height(self) -> f32 {
        match self {
            TagSize::ExtraSmall => 20.0,
            TagSize::Small => 24.0,
            TagSize::Medium => 32.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            TagSize::ExtraSmall | TagSize::Small => TextRole::Caption1,
            TagSize::Medium => TextRole::Body1,
        }
    }

    fn padding_h(self) -> f32 {
        match self {
            TagSize::ExtraSmall => 6.0,
            TagSize::Small => 8.0,
            TagSize::Medium => 12.0,
        }
    }

    fn icon(self) -> f32 {
        match self {
            TagSize::ExtraSmall | TagSize::Small => 12.0,
            TagSize::Medium => 16.0,
        }
    }
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TagShape {
    #[default]
    Rounded,
    Circular,
}

/// Fluent 标签。
#[derive(IntoElement)]
pub struct Tag {
    id: SharedString,
    text: SharedString,
    secondary_text: Option<SharedString>,
    appearance: TagAppearance,
    size: TagSize,
    shape: TagShape,
    icon: Option<AnyElement>,
    dismissible: bool,
    disabled: bool,
    on_dismiss: Option<DismissHandler>,
}

impl Tag {
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            secondary_text: None,
            appearance: TagAppearance::Filled,
            size: TagSize::Medium,
            shape: TagShape::Rounded,
            icon: None,
            dismissible: false,
            disabled: false,
            on_dismiss: None,
        }
    }

    pub fn appearance(mut self, appearance: TagAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: TagSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: TagShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 主文字后面的弱化说明。
    pub fn secondary_text(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_text = Some(text.into());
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

    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let radius = match self.shape {
            TagShape::Rounded => theme.radius(Radius::Medium),
            TagShape::Circular => theme.radius(Radius::Circular),
        };
        let text = self.size.text().style();
        let (bg, fg, border) = if self.disabled {
            (
                Color::TRANSPARENT,
                c.neutral_foreground_disabled,
                c.neutral_stroke_disabled,
            )
        } else {
            match self.appearance {
                TagAppearance::Filled => (
                    c.neutral_background_3,
                    c.neutral_foreground_2,
                    Color::TRANSPARENT,
                ),
                TagAppearance::Outline => (
                    Color::TRANSPARENT,
                    c.neutral_foreground_2,
                    c.neutral_stroke_1,
                ),
                TagAppearance::Brand => (
                    c.brand_background,
                    c.neutral_foreground_on_brand,
                    Color::TRANSPARENT,
                ),
            }
        };
        let secondary_color = if self.appearance == TagAppearance::Brand {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_foreground_3
        };
        let dismiss_color = if self.appearance == TagAppearance::Brand {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_foreground_3
        };
        let dismiss_hover = if self.appearance == TagAppearance::Brand {
            c.neutral_foreground_on_brand
        } else {
            c.neutral_foreground_1
        };
        let icon_size = self.size.icon();
        let padding = self.size.padding_h();
        let height = self.size.height();
        let border_width = 1.0;
        let border_color = self.appearance == TagAppearance::Outline || self.disabled;

        let mut root = div()
            .id(ElementId::Name(format!("{}-tag", self.id).into()))
            .debug_selector(|| "tag".into())
            .flex()
            .items_center()
            .style_with(move |s| {
                s.size.height = Some(px(height).into());
                s.padding = fluent_base::padding_refinement(0.0, padding);
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                s.border_widths = border_refinement(border_width);
                s.border_color = Some(if border_color {
                    border.hsla()
                } else {
                    Color::TRANSPARENT.hsla()
                });
                s.gap = fluent_base::gap_refinement(4.0, 0.0);
            })
            .font_family(theme.font_family)
            .text_size(px(text.size()))
            .line_height(px(text.line_height()))
            .text_color(fg.hsla());

        if let Some(icon) = self.icon {
            root = root.child(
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

        root = root.child(div().truncate().child(self.text));

        if let Some(secondary) = self.secondary_text {
            root = root.child(
                div()
                    .truncate()
                    .text_color(secondary_color.hsla())
                    .child(secondary),
            );
        }

        if self.dismissible && !self.disabled {
            let on_dismiss = self.on_dismiss;
            let mut dismiss = div()
                .id(ElementId::Name(format!("{}-tag-dismiss", self.id).into()))
                .role(Role::Button)
                .aria_label("Dismiss")
                .cursor_pointer()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .line_height(gpui::relative(1.0))
                .text_size(px(icon_size))
                .text_color(dismiss_color.hsla())
                .hover(move |mut s| {
                    s.text.color = Some(dismiss_hover.hsla());
                    s
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    if let Some(handler) = on_dismiss.as_ref() {
                        handler(window, cx);
                    }
                })
                .child(
                    Icon::new(IconName::Dismiss)
                        .size(icon_size)
                        .color(dismiss_color),
                );
            dismiss = dismiss.style_with(move |s| {
                s.size.width = Some(px(icon_size).into());
                s.size.height = Some(px(icon_size).into());
            });
            root = root.child(dismiss);
        }

        root
    }
}
