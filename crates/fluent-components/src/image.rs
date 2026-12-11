//! Fluent 2 图片。
//!
//! 对应 `Image`:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `fit` | default(默认)/ center / contain / cover / none |
//! | `shape` | square(默认)/ rounded / circular |
//! | `bordered` | 1px `colorNeutralStroke1` 描边 |
//! | `shadow` | shadow4 |
//! | `block` | 宽度撑满容器 |
//!
//! gpui 的 `img` 只负责解码与绘制,圆角/描边/阴影由外层容器处理
//! (`overflow: hidden` 保证圆角裁剪)。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, border_refinement, corners_refinement};
use fluent_tokens::Radius;
use gpui::{
    App, ImageSource, IntoElement, ObjectFit, ParentElement, RenderOnce, Styled, StyledImage as _,
    Window, div, img, px,
};

/// 裁剪方式。对应 Fluent 的 `fit`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ImageFit {
    #[default]
    Default,
    Center,
    Contain,
    Cover,
    None,
}

/// 形状。对应 Fluent 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ImageShape {
    #[default]
    Square,
    Rounded,
    Circular,
}

/// Fluent 图片。
#[derive(IntoElement)]
pub struct Image {
    source: ImageSource,
    width: Option<f32>,
    height: Option<f32>,
    fit: ImageFit,
    shape: ImageShape,
    bordered: bool,
    shadow: bool,
    block: bool,
}

impl Image {
    pub fn new(source: impl Into<ImageSource>) -> Self {
        Self {
            source: source.into(),
            width: None,
            height: None,
            fit: ImageFit::Default,
            shape: ImageShape::Square,
            bordered: false,
            shadow: false,
            block: false,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn shape(mut self, shape: ImageShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }

    /// 宽度撑满容器。
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }
}

impl RenderOnce for Image {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = match self.shape {
            ImageShape::Square => theme.radius(Radius::None),
            ImageShape::Rounded => theme.radius(Radius::Medium),
            ImageShape::Circular => theme.radius(Radius::Circular),
        };
        let object_fit = match self.fit {
            ImageFit::Default => ObjectFit::Fill,
            ImageFit::Center | ImageFit::None => ObjectFit::None,
            ImageFit::Contain => ObjectFit::Contain,
            ImageFit::Cover => ObjectFit::Cover,
        };
        let fill = self.fit != ImageFit::Default && self.width.is_none() && self.height.is_none();
        let width = self.width;
        let height = self.height;
        let block = self.block;
        let bordered = self.bordered;
        let shadow = self.shadow;
        let border_color = theme.colors.neutral_stroke_1;
        let shadow_ambient = theme.colors.shadow_ambient;
        let shadow_key = theme.colors.shadow_key;
        let source = self.source;

        let mut container = div()
            .relative()
            .style_with(move |s| {
                s.corner_radii = corners_refinement(radius);
                s.overflow.x = Some(gpui::Overflow::Hidden);
                s.overflow.y = Some(gpui::Overflow::Hidden);
                if let Some(w) = width {
                    s.size.width = Some(px(w).into());
                } else if block || fill {
                    s.size.width = Some(gpui::relative(1.0).into());
                }
                if let Some(h) = height {
                    s.size.height = Some(px(h).into());
                } else if fill {
                    s.size.height = Some(gpui::relative(1.0).into());
                }
                if bordered {
                    s.border_widths = border_refinement(1.0);
                    s.border_color = Some(border_color.hsla());
                }
                if shadow {
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: shadow_key.hsla(),
                        offset: gpui::point(px(0.0), px(2.0)),
                        blur_radius: px(4.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }, gpui::BoxShadow {
                        color: shadow_ambient.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(2.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }]);
                }
            });

        let mut image = img(source).object_fit(object_fit);
        if width.is_some() || height.is_some() || block || fill {
            image = image.size_full();
        }
        container = container.child(image);
        container
    }
}
