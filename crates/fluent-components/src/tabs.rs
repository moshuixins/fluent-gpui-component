//! Fluent 2 选项卡。
//!
//! 键盘导航(左右/上下方向键)、单一 Tab 停靠点由 `gpui_base::Tabs` 负责;
//! 我们只决定视觉。
//!
//! 属性按 Fluent `TabList` 文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | transparent(默认)/ subtle |
//! | `size` | small / medium(默认)/ large |
//! | `vertical` | 是否纵向 |
//! | `selected` | 当前选中索引(受控) |
//! | `on_change` | 选中变化时回调新索引 |
//!
//! 与 React v9 (`useTabStyles`) 对齐的要点:
//!
//! - 内容字阶:small/medium = `body1`,large = `body2`;选中转 semibold;
//! - 未选中文字 `colorNeutralForeground2`,选中文字 `colorNeutralForeground1`
//!   (**不是**品牌色);
//! - 选中指示条 3px(small 横向 2px)`colorCompoundBrandStroke`,横向左右缩进 12px,
//!   纵向上下缩进 8px;
//! - 悬停时先浮出一条 `colorNeutralStroke1Hover` 的待选条(仅未选中);
//! - 列表本身没有 gap、也没有贯穿的底部分隔线。
//!
//! 注意:gpui 没有 `:active`,pressed 态用 hover 近似;`subtle-circular` /
//! `filled-circular` 两种胶囊外观暂未实现。

use std::rc::Rc;

use fluent_base::{
    ActiveTheme, BaseTab, BaseTabs, ColorExt, StyleBuilderExt, corners_refinement,
    padding_refinement,
};
use fluent_tokens::{Radius, TextRole};
use gpui::{
    AnyElement, App, Axis, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};

type ChangeHandler = Rc<dyn Fn(usize, &mut App) + 'static>;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TabSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl TabSize {
    /// (垂直, 水平) 内边距。
    fn padding(self, vertical: bool) -> (f32, f32) {
        match (self, vertical) {
            (TabSize::Small, false) => (6.0, 6.0),
            (TabSize::Medium, false) => (12.0, 10.0),
            (TabSize::Large, false) => (16.0, 10.0),
            (TabSize::Small, true) => (2.0, 6.0),
            (TabSize::Medium, true) => (6.0, 10.0),
            (TabSize::Large, true) => (8.0, 10.0),
        }
    }

    fn role(self, selected: bool) -> TextRole {
        match (self, selected) {
            (TabSize::Large, false) => TextRole::Body2,
            (TabSize::Large, true) => TextRole::Subtitle2,
            (_, false) => TextRole::Body1,
            (_, true) => TextRole::Body1Strong,
        }
    }
}

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TabsAppearance {
    #[default]
    Transparent,
    Subtle,
}

/// 选项卡容器。
#[derive(IntoElement)]
pub struct Tabs {
    id: SharedString,
    axis: Axis,
    size: TabSize,
    appearance: TabsAppearance,
    selected: usize,
    labels: Vec<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            axis: Axis::Horizontal,
            size: TabSize::Medium,
            appearance: TabsAppearance::Transparent,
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

    pub fn size(mut self, size: TabSize) -> Self {
        self.size = size;
        self
    }

    pub fn appearance(mut self, appearance: TabsAppearance) -> Self {
        self.appearance = appearance;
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

/// 指示条在标签内的缩进。
fn indicator_inset(size: TabSize, vertical: bool) -> f32 {
    match (size, vertical) {
        (TabSize::Small, false) => 6.0,
        (TabSize::Small, true) => 4.0,
        (TabSize::Medium, false) => 12.0,
        (TabSize::Medium, true) => 8.0,
        (TabSize::Large, false) => 12.0,
        (TabSize::Large, true) => 10.0,
    }
}

fn indicator_thickness(size: TabSize, vertical: bool) -> f32 {
    match (size, vertical) {
        // small 的横向指示条是 2px,其余都是 3px。
        (TabSize::Small, false) => 2.0,
        _ => 3.0,
    }
}

impl RenderOnce for Tabs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let vertical = self.axis == Axis::Vertical;
        let size = self.size;
        let subtle = self.appearance == TabsAppearance::Subtle;
        let selected = self.selected;
        let on_change = self.on_change;
        let id = self.id.clone();
        let radius = theme.radius(Radius::Medium);
        let subtle_hover = theme.colors.subtle_background_hover.hsla();

        let tabs: Vec<AnyElement> = self
            .labels
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let is_selected = index == selected;
                let handler = on_change.clone();
                let element_id = gpui::ElementId::Name(format!("{}-{}", id, index).into());
                let group: SharedString = format!("{}-tab-group-{}", id, index).into();
                let (pv, ph) = size.padding(vertical);
                let metrics = size.role(is_selected).style();
                let text_color = if is_selected {
                    theme.colors.neutral_foreground_1
                } else {
                    theme.colors.neutral_foreground_2
                };
                let hover_color = if is_selected {
                    theme.colors.neutral_foreground_1_hover
                } else {
                    theme.colors.neutral_foreground_2_hover
                };
                let family = theme.font_family;

                // 指示条:选中是品牌色,未选中是一条悬停才显形的待选条。
                let (indicator_base, indicator_hover) = if is_selected {
                    (
                        theme.colors.compound_brand_stroke.hsla(),
                        theme.colors.compound_brand_stroke_hover.hsla(),
                    )
                } else {
                    (
                        gpui::transparent_black(),
                        theme.colors.neutral_stroke_1_hover.hsla(),
                    )
                };
                let inset = indicator_inset(size, vertical);
                let thickness = indicator_thickness(size, vertical);
                let indicator = div()
                    .absolute()
                    .group_hover(group.clone(), move |mut s| {
                        s.background = Some(indicator_hover.into());
                        s
                    })
                    .style_with(move |s| {
                        s.background = Some(indicator_base.into());
                        s.corner_radii = corners_refinement(thickness / 2.0);
                        if vertical {
                            s.inset.left = Some(px(0.0).into());
                            s.inset.top = Some(px(inset).into());
                            s.inset.bottom = Some(px(inset).into());
                            s.size.width = Some(px(thickness).into());
                        } else {
                            s.inset.bottom = Some(px(0.0).into());
                            s.inset.left = Some(px(inset).into());
                            s.inset.right = Some(px(inset).into());
                            s.size.height = Some(px(thickness).into());
                        }
                    });

                let label_el = div()
                    .font_family(family)
                    .text_size(px(metrics.size()))
                    .line_height(px(metrics.line_height()))
                    .font_weight(FontWeight::from(metrics.weight.value() as f32))
                    .text_color(text_color.hsla())
                    .group_hover(group.clone(), move |mut s| {
                        s.text.color = Some(hover_color.hsla());
                        s
                    })
                    .child(label);

                BaseTab::new(element_id)
                    .selected(is_selected)
                    .set_position(index + 1, 0)
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, _, cx| handler(index, cx))
                    })
                    .group(group)
                    .when(vertical, |this| this.justify_start())
                    .style_with(move |s| {
                        s.padding = padding_refinement(pv, ph);
                        s.corner_radii = corners_refinement(radius);
                    })
                    .hover(move |mut s| {
                        if subtle {
                            s.background = Some(subtle_hover.into());
                        }
                        s
                    })
                    .child(label_el)
                    .child(indicator)
                    .into_any_element()
            })
            .collect::<Vec<AnyElement>>();

        let container = BaseTabs::new(gpui::ElementId::Name(id))
            .axis(self.axis)
            .flex()
            .when(vertical, |this| this.flex_col())
            .when(!vertical, |this| this.flex_row());

        container.children(tabs)
    }
}
