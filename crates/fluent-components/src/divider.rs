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
//!
//! 取色与 React v9 (`useDividerStyles`) 对齐:
//! 线色 default→`colorNeutralStroke2`、subtle→`colorNeutralStroke3`、
//! strong→`colorNeutralStroke1`、brand→`colorBrandStroke1`;内容文字色用对应的
//! 前景色,内容两侧留 12px(`contentSpacing`),inset 也是 12px。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::{Color, TextRole, Theme};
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

/// 带内容时的对齐方式。对应 Fluent 的 `alignContent`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DividerAlignContent {
    /// 内容靠近起点:起点侧只留 8px 短线。
    Start,
    /// 两侧平分(默认)。
    #[default]
    Center,
    /// 内容靠近终点:终点侧只留 8px 短线。
    End,
}

/// Fluent 分隔线。
#[derive(IntoElement)]
pub struct Divider {
    appearance: DividerAppearance,
    orientation: Orientation,
    align_content: DividerAlignContent,
    inset: bool,
    content: Option<AnyElement>,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            appearance: DividerAppearance::Default,
            orientation: Orientation::Horizontal,
            align_content: DividerAlignContent::Center,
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

    /// 内容对齐。Fluent 的 `alignContent`,仅在有内容时生效。
    pub fn align_content(mut self, align: DividerAlignContent) -> Self {
        self.align_content = align;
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
        let color = divider_color(self.appearance, &theme);
        // Fluent 把对应的前景色放在根节点上,内容文字继承它。
        let content_color = match self.appearance {
            DividerAppearance::Default => theme.colors.neutral_foreground_2,
            DividerAppearance::Strong => theme.colors.neutral_foreground_1,
            DividerAppearance::Brand => theme.colors.brand_foreground_1,
            DividerAppearance::Subtle => theme.colors.neutral_foreground_3,
        };
        let horizontal = self.orientation == Orientation::Horizontal;
        let metrics = TextRole::Caption1.style();

        // Fluent 的 ::before / ::after 是两段可伸缩的线。
        // 对应 start/end 对齐时被限制到 8px 的那一段。
        let segment = move |grow: bool, max: Option<f32>| {
            div().style_with(move |s| {
                s.background = Some(color.hsla().into());
                if horizontal {
                    s.size.height = Some(px(1.0).into());
                    if grow {
                        s.flex_grow = Some(1.0);
                    } else {
                        s.size.width = Some(relative(1.0).into());
                    }
                    if let Some(max) = max {
                        s.max_size.width = Some(px(max).into());
                    }
                } else {
                    s.size.width = Some(px(1.0).into());
                    if grow {
                        s.flex_grow = Some(1.0);
                    } else {
                        s.size.height = Some(px(20.0).into());
                    }
                    if let Some(max) = max {
                        s.max_size.height = Some(px(max).into());
                    }
                }
            })
        };

        match self.content {
            // 带内容:两侧各一段可伸缩的线,内容两侧间距 12px。
            Some(content) => {
                let mut container = div().flex().items_center().style_with(|s| {
                    s.gap = if horizontal {
                        gap_refinement(12.0, 0.0)
                    } else {
                        gap_refinement(0.0, 12.0)
                    };
                });
                container = if horizontal {
                    container.flex_row()
                } else {
                    // Fluent:纵向且带子节点时 minHeight 84px。
                    container.flex_col().min_h(px(84.0))
                };
                let (before_max, after_max) = match self.align_content {
                    DividerAlignContent::Start => (Some(8.0), None),
                    DividerAlignContent::Center => (None, None),
                    DividerAlignContent::End => (None, Some(8.0)),
                };
                container
                    .text_color(content_color.hsla())
                    .font_family(theme.font_family)
                    .text_size(px(metrics.size()))
                    .line_height(px(metrics.line_height()))
                    .child(segment(true, before_max))
                    .child(content)
                    .child(segment(true, after_max))
                    .into_any_element()
            }
            None => {
                let mut el = if horizontal {
                    div().flex().flex_row()
                } else {
                    div().flex().flex_col()
                };
                if self.inset {
                    // Fluent 的 inset:横向留左右 12px,纵向留上下 12px。
                    el = el.style_with(move |s| {
                        let inset = px(12.0).into();
                        if horizontal {
                            s.margin.left = Some(inset);
                            s.margin.right = Some(inset);
                        } else {
                            s.margin.top = Some(inset);
                            s.margin.bottom = Some(inset);
                        }
                    });
                }
                el.child(segment(false, None)).into_any_element()
            }
        }
    }
}

/// 内置几种常用分隔线的颜色别名,便于调用方不依赖具体 token 名。
pub fn divider_color(appearance: DividerAppearance, theme: &Theme) -> Color {
    match appearance {
        DividerAppearance::Default => theme.colors.neutral_stroke_2,
        DividerAppearance::Strong => theme.colors.neutral_stroke_1,
        DividerAppearance::Brand => theme.colors.brand_stroke_1,
        DividerAppearance::Subtle => theme.colors.neutral_stroke_3,
    }
}
