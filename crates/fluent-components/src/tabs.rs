//! Fluent 2 选项卡。
//!
//! 键盘导航(左右/上下方向键)、单一 Tab 停靠点由 `gpui_base::Tabs` 负责;
//! 我们只决定视觉:
//!
//! - 标签高 44px,水平内边距 12px;
//! - 选中态:文字转品牌色,底部 2px 品牌色指示条;
//! - 未选中:中性文字,悬停浮出浅底;
//! - 容器底部一条 1px 分隔线,指示条压在它上面。
//!
//! 属性按 Fluent 文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `orientation` | horizontal(默认)/ vertical |
//! | `selected` | 当前选中索引(受控) |
//! | `on_change` | 选中变化时回调新索引 |

use std::rc::Rc;

use fluent_base::{
    ActiveTheme, BaseTab, BaseTabs, ColorExt, StyleBuilderExt, gap_refinement,
};
use fluent_tokens::{TextRole, Theme};
use gpui::{
    AnyElement, App, Axis, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};

type ChangeHandler = Rc<dyn Fn(usize, &mut App) + 'static>;

/// 选项卡容器。
#[derive(IntoElement)]
pub struct Tabs {
    id: SharedString,
    axis: Axis,
    selected: usize,
    labels: Vec<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Horizontal,
            selected: 0,
            labels: Vec::new(),
            on_change: None,
        }
    }

    /// 垂直排布。对应 Fluent 的 `vertical`。
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// 当前选中索引(受控)。
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(usize, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// 追加一个标签页。
    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.labels.push(label.into());
        self
    }
}

fn label_style(selected: bool, vertical: bool, theme: &Theme) -> gpui::Div {
    let metrics = TextRole::Body1Strong.style();
    let color = if selected {
        theme.colors.brand_foreground_1
    } else {
        theme.colors.neutral_foreground_2
    };
    div()
        .font_family(theme.font_family)
        .text_size(px(metrics.size()))
        .line_height(px(metrics.line_height()))
        .font_weight(FontWeight::from(metrics.weight.value() as f32))
        .text_color(color.hsla())
        .when(vertical, |this| this.flex().flex_row().items_center())
}

impl RenderOnce for Tabs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let vertical = self.axis == Axis::Vertical;
        let selected = self.selected;
        let on_change = self.on_change;
        let id = self.id.clone();
        let hover = theme.colors.subtle_background_hover.hsla();
        let brand = theme.colors.brand_background.hsla();
        let separator = theme.colors.neutral_stroke_2.hsla();

        let tabs: Vec<AnyElement> = self
            .labels
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let is_selected = index == selected;
                let handler = on_change.clone();
                let element_id =
                    gpui::ElementId::Name(format!("{}-{}", id, index).into());

                BaseTab::new(element_id)
                    .selected(is_selected)
                    .set_position(index + 1, 0)
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, _, cx| handler(index, cx))
                    })
                    .style_with(move |s| {
                        s.padding = if vertical {
                            fluent_base::padding_refinement(10.0, 16.0)
                        } else {
                            fluent_base::padding_refinement(12.0, 12.0)
                        };
                        if !vertical {
                            s.size.height = Some(px(44.0).into());
                        }
                    })
                    .hover(move |mut s| {
                        s.background = Some(hover.into());
                        s
                    })
                    .child(
                        div()
                            .flex()
                            .when(vertical, |this| this.flex_row().items_center())
                            .when(!vertical, |this| this.flex_col().items_center())
                            .child(label_style(is_selected, vertical, &theme).child(label))
                            .when(is_selected, |this| {
                                // 指示条:水平在底部,垂直在左侧。
                                this.child(div().style_with(move |s| {
                                    s.background = Some(brand.into());
                                    if vertical {
                                        s.size.width = Some(px(3.0).into());
                                        s.size.height = Some(px(20.0).into());
                                    } else {
                                        s.size.height = Some(px(2.0).into());
                                        s.size.width = Some(gpui::relative(1.0).into());
                                    }
                                }))
                            }),
                    )
                    .into_any_element()
            })
            .collect::<Vec<AnyElement>>();

        let container = BaseTabs::new(gpui::ElementId::Name(id))
            .axis(self.axis)
            .flex()
            .when(vertical, |this| this.flex_col())
            .when(!vertical, |this| this.flex_row())
            .style_with(move |s| {
                s.gap = gap_refinement(4.0, 4.0);
                if !vertical {
                    s.border_widths = fluent_base::border_refinement(0.0);
                    s.border_color = Some(separator);
                }
            });

        container.children(tabs)
    }
}
