//! Fluent 2 分隔线。
//!
//! 对应 Fluent 的 `Divider`。属性按官方文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `orientation` | horizontal(默认)/ vertical |
//! | `appearance` | default(默认)/ strong / brand / subtle |
//! | `inset` | 是否在两端内缩 |
//! | `content` | 中间嵌入的内容(如文字),线会被打断成两段 |

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::Color;
use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, relative,
};

/// 强调程度。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DividerAppearance {
    #[default]
    Default,
    Strong,
    Brand,
    Subtle,
}

/// 方向。对应 Fluent 的 `orientation`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Fluent 分隔线。
#[derive(IntoElement)]
pub struct Divider {
    appearance: DividerAppearance,
    orientation: Orientation,
    inset: bool,
    content: Option<AnyElement>,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            appearance: DividerAppearance::Default,
            orientation: Orientation::Horizontal,
            inset: false,
            content: None,
        }
    }

    pub fn appearance(mut self, appearance: DividerAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.orientation = Orientation::Vertical;
        self
    }

    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        self
    }

    /// 两端内缩。Fluent 的 `inset`。
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    /// 中间嵌入内容(文字、按钮等),线会被打断成两段。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let color = match self.appearance {
            DividerAppearance::Default => theme.colors.neutral_stroke_2,
            DividerAppearance::Strong => theme.colors.neutral_stroke_1,
            DividerAppearance::Brand => theme.colors.brand_stroke_1,
            DividerAppearance::Subtle => theme.colors.neutral_stroke_3,
        };
        let horizontal = self.orientation == Orientation::Horizontal;

        // 一段线:横向时为 1px 高,纵向时为 1px 宽。
        let segment = move |grow: bool| {
            div().style_with(move |s| {
                s.background = Some(color.hsla().into());
                if horizontal {
                    s.size.height = Some(px(1.0).into());
                    if grow {
                        s.flex_grow = Some(1.0);
                    } else {
                        s.size.width = Some(relative(1.0).into());
                    }
                } else {
                    s.size.width = Some(px(1.0).into());
                    s.size.height = Some(px(20.0).into());
                }
            })
        };

        match self.content {
            // 带内容:两侧各一段可伸缩的线。
            Some(content) => div()
                .flex()
                .flex_row()
                .items_center()
                .style_with(|s| s.gap = gap_refinement(8.0, 0.0))
                .child(segment(true))
                .child(content)
                .child(segment(true))
                .into_any_element(),
            None => {
                let mut el = div().flex();
                if horizontal {
                    el = el.flex_col();
                }
                if self.inset {
                    // Fluent 的 inset 是两端各留 12px。
                    el = el.style_with(|s| {
                        let inset = px(12.0).into();
                        s.margin.left = Some(inset);
                        s.margin.right = Some(inset);
                    });
                }
                el.child(segment(false)).into_any_element()
            }
        }
    }
}

/// 内置几种常用分隔线的颜色别名,便于调用方不依赖具体 token 名。
pub fn divider_color(appearance: DividerAppearance, theme: &fluent_tokens::Theme) -> Color {
    match appearance {
        DividerAppearance::Default => theme.colors.neutral_stroke_2,
        DividerAppearance::Strong => theme.colors.neutral_stroke_1,
        DividerAppearance::Brand => theme.colors.brand_stroke_1,
        DividerAppearance::Subtle => theme.colors.neutral_stroke_3,
    }
}
