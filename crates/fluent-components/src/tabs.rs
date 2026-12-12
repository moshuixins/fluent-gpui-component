//! Fluent 2 选项卡。
//!
//! 键盘导航(左右/上下方向键)、单一 Tab 停靠点由 `gpui_base::Tabs` 负责;
//! 我们只决定视觉。
//!
//! 属性按 Fluent `TabList` 文档:
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `appearance` | transparent(默认)/ subtle / subtle-circular / filled-circular |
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

use std::cell::RefCell;
use std::rc::Rc;

use fluent_base::{
    ActiveTheme, BaseTab, BaseTabs, ColorExt, StyleBuilderExt, border_refinement,
    corners_refinement, gap_refinement, padding_refinement, spring_with_damping,
};
use fluent_tokens::{Color, Duration, Radius, TextRole};
use gpui::{
    AnimationExt as _, AnyElement, App, Axis, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, StatefulInteractiveElement,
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
    /// 胶囊形,浅底;选中项为品牌浅底 + 品牌描边。
    SubtleCircular,
    /// 胶囊形,中性底;选中项为品牌实心。
    FilledCircular,
}

impl TabsAppearance {
    pub const fn is_circular(self) -> bool {
        matches!(
            self,
            TabsAppearance::SubtleCircular | TabsAppearance::FilledCircular
        )
    }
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let vertical = self.axis == Axis::Vertical;
        let size = self.size;
        let subtle = self.appearance == TabsAppearance::Subtle;
        let circular = self.appearance.is_circular();
        let selected = self.selected;
        let on_change = self.on_change;
        let id = self.id.clone();
        let radius = theme.radius(Radius::Medium);
        let subtle_hover = theme.colors.subtle_background_hover.hsla();
        let tab_count = self.labels.len();

        // 每个 tab 相对整条 strip 的 (x, y, width, height)。由
        // `on_children_prepainted` 测量后写入;首帧为空,下一帧再画指示条。
        let metrics = window.use_keyed_state(
            gpui::ElementId::Name(format!("{}-metrics", id).into()),
            cx,
            |_, _| Rc::new(RefCell::new(Vec::<(f32, f32, f32, f32)>::new())),
        );
        let geometry = metrics.read(cx).borrow().get(selected).copied();
        let metrics_for_measure = metrics.clone();

        let inset = indicator_inset(size, vertical);
        let thickness = indicator_thickness(size, vertical);
        let brand = theme.colors.compound_brand_stroke.hsla();
        let pending_hover = theme.colors.neutral_stroke_1_hover.hsla();

        let tabs: Vec<AnyElement> = self
            .labels
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let is_selected = index == selected;
                let handler = on_change.clone();
                let element_id = gpui::ElementId::Name(format!("{}-{}", id, index).into());
                let group: SharedString = format!("{}-tab-group-{}", id, index).into();
                let (mut pv, ph) = size.padding(vertical);
                if circular {
                    // 胶囊外观的 paddingBlock 是 size 档位再减 1px 边框。
                    pv = match size {
                        TabSize::Small => 1.0,
                        TabSize::Medium => 5.0,
                        TabSize::Large => 7.0,
                    };
                }
                let metrics = size.role(is_selected).style();
                let family = theme.font_family;
                let tab_radius = if circular {
                    theme.radius(Radius::Circular)
                } else {
                    radius
                };

                // 非胶囊外观:透明底 + 底部指示条;胶囊外观:自身就是带底色的
                // 药丸,选中态不再画下划线。
                let (tab_bg, tab_fg, tab_border) = if circular {
                    match self.appearance {
                        TabsAppearance::SubtleCircular if is_selected => (
                            theme.colors.brand_background_2,
                            theme.colors.brand_foreground_2,
                            theme.colors.compound_brand_stroke,
                        ),
                        TabsAppearance::SubtleCircular => (
                            theme.colors.subtle_background,
                            theme.colors.neutral_foreground_2,
                            Color::TRANSPARENT,
                        ),
                        TabsAppearance::FilledCircular if is_selected => (
                            theme.colors.brand_background,
                            theme.colors.neutral_foreground_on_brand,
                            Color::TRANSPARENT,
                        ),
                        _ => (
                            theme.colors.neutral_background_3,
                            theme.colors.neutral_foreground_2,
                            Color::TRANSPARENT,
                        ),
                    }
                } else {
                    (
                        Color::TRANSPARENT,
                        if is_selected {
                            theme.colors.neutral_foreground_1
                        } else {
                            theme.colors.neutral_foreground_2
                        },
                        Color::TRANSPARENT,
                    )
                };

                let (hover_bg, hover_border, pressed_bg, pressed_border) = if !circular {
                    (tab_bg, tab_border, tab_bg, tab_border)
                } else {
                    match self.appearance {
                        TabsAppearance::SubtleCircular if is_selected => (
                            theme.colors.brand_background_2_hover,
                            theme.colors.compound_brand_stroke_hover,
                            theme.colors.brand_background_2_pressed,
                            theme.colors.compound_brand_stroke_pressed,
                        ),
                        TabsAppearance::SubtleCircular => (
                            theme.colors.subtle_background_hover,
                            theme.colors.neutral_stroke_1_hover,
                            theme.colors.subtle_background_pressed,
                            theme.colors.neutral_stroke_1_pressed,
                        ),
                        TabsAppearance::FilledCircular if is_selected => (
                            theme.colors.brand_background_hover,
                            Color::TRANSPARENT,
                            theme.colors.brand_background_pressed,
                            Color::TRANSPARENT,
                        ),
                        _ => (
                            theme.colors.neutral_background_3_hover,
                            Color::TRANSPARENT,
                            theme.colors.neutral_background_3_pressed,
                            Color::TRANSPARENT,
                        ),
                    }
                };

                let hover_color = if circular {
                    tab_fg
                } else if is_selected {
                    theme.colors.neutral_foreground_1_hover
                } else {
                    theme.colors.neutral_foreground_2_hover
                };

                // 非胶囊外观:悬停时浮出的待选灰条;选中态的品牌指示条由
                // strip 层统一绘制(这样才能在 tab 之间滑动)。
                let indicator = if circular {
                    None
                } else {
                    Some(
                        div()
                            .absolute()
                            .group_hover(group.clone(), move |mut s| {
                                s.background = Some(pending_hover.into());
                                s
                            })
                            .style_with(move |s| {
                                s.background = Some(gpui::transparent_black().into());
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
                            }),
                    )
                };

                let tab_label = label.clone();
                let label_el = div()
                    .font_family(family)
                    .text_size(px(metrics.size()))
                    .line_height(px(metrics.line_height()))
                    .font_weight(FontWeight::from(metrics.weight.value() as f32))
                    .text_color(tab_fg.hsla())
                    .group_hover(group.clone(), move |mut s| {
                        s.text.color = Some(hover_color.hsla());
                        s
                    })
                    .child(label);

                let mut tab = BaseTab::new(element_id)
                    .accessibility_label(tab_label)
                    .selected(is_selected)
                    .set_position(index + 1, 0)
                    .when_some(handler, |this, handler| {
                        this.on_click(move |_, _, cx| handler(index, cx))
                    })
                    .group(group)
                    .when(vertical, |this| this.justify_start())
                    .style_with(move |s| {
                        s.padding = padding_refinement(pv, ph);
                        s.corner_radii = corners_refinement(tab_radius);
                        s.background = Some(tab_bg.hsla().into());
                        if circular {
                            s.border_widths = border_refinement(1.0);
                            s.border_color = Some(tab_border.hsla());
                        }
                    })
                    .hover(move |mut s| {
                        if circular {
                            s.background = Some(hover_bg.hsla().into());
                            s.border_color = Some(hover_border.hsla());
                        } else if subtle {
                            s.background = Some(subtle_hover.into());
                        }
                        s
                    });

                if circular {
                    tab = tab.active(move |mut s| {
                        s.background = Some(pressed_bg.hsla().into());
                        s.border_color = Some(pressed_border.hsla());
                        s
                    });
                }

                let mut tab = tab.child(label_el);
                if let Some(indicator) = indicator {
                    tab = tab.child(indicator);
                }
                tab.into_any_element()
            })
            .collect::<Vec<AnyElement>>();

        // 胶囊外观的 TabList 有 gap:small 6px,其余 8px。
        let circular_gap = if size == TabSize::Small { 6.0 } else { 8.0 };
        let mut strip = div()
            .relative()
            .flex()
            .when(circular, |this| {
                this.style_with(move |s| s.gap = gap_refinement(circular_gap, circular_gap))
            })
            .when(vertical, |this| this.flex_col())
            .when(!vertical, |this| this.flex_row())
            // 测量每个 tab 的位置;变化时 refresh 一次,下一帧指示条就有几何。
            .on_children_prepainted(move |bounds, window, cx| {
                let taken = bounds.iter().take(tab_count);
                let mut min_x = f32::INFINITY;
                let mut min_y = f32::INFINITY;
                for bounds in taken.clone() {
                    min_x = min_x.min(bounds.origin.x.as_f32());
                    min_y = min_y.min(bounds.origin.y.as_f32());
                }
                if !min_x.is_finite() {
                    return;
                }
                let next: Vec<(f32, f32, f32, f32)> = taken
                    .map(|bounds| {
                        (
                            bounds.origin.x.as_f32() - min_x,
                            bounds.origin.y.as_f32() - min_y,
                            bounds.size.width.as_f32(),
                            bounds.size.height.as_f32(),
                        )
                    })
                    .collect();
                let cell_rc = metrics_for_measure.read(cx).clone();
                let mut cell = cell_rc.borrow_mut();
                let changed = cell.len() != next.len()
                    || cell
                        .iter()
                        .zip(next.iter())
                        .any(|(a, b)| {
                            (a.0 - b.0).abs() > 0.5
                                || (a.1 - b.1).abs() > 0.5
                                || (a.2 - b.2).abs() > 0.5
                                || (a.3 - b.3).abs() > 0.5
                        });
                if changed {
                    *cell = next;
                    drop(cell);
                    window.refresh();
                }
            })
            .children(tabs);

        // 共享品牌指示条:两个 spring 分别驱动位置与长度,选中项变化时从
        // 上一个 tab 的位置滑到新位置(300ms,近似 curveDecelerateMax)。
        if !circular && let Some((x, y, w, h)) = geometry {
            let spring = || {
                gpui::SpringAnimation::new(spring_with_damping(
                    Duration::Slow,
                    0.85,
                ))
            };
            let (start, length) = if vertical {
                (y + inset, (h - inset * 2.0).max(0.0))
            } else {
                (x + inset, (w - inset * 2.0).max(0.0))
            };
            let id_x = gpui::ElementId::Name(format!("{}-indicator-pos", id).into());
            let id_len = gpui::ElementId::Name(format!("{}-indicator-len", id).into());

            // 外层 spring 只负责位置,内层只负责长度(两个 spring 不能嵌套在
            // 同一个元素上,因为 animator 收到的是 SpringAnimationElement)。
            let pos = div()
                .absolute()
                .style_with(move |s| {
                    if vertical {
                        s.inset.left = Some(px(0.0).into());
                    } else {
                        s.inset.bottom = Some(px(0.0).into());
                    }
                })
                .with_spring(id_x, spring().to(start), move |el, value| {
                    el.style_with(move |s| {
                        if vertical {
                            s.inset.top = Some(px(value).into());
                        } else {
                            s.inset.left = Some(px(value).into());
                        }
                    })
                });

            let bar = div()
                .style_with(move |s| {
                    s.background = Some(brand.into());
                    s.corner_radii = corners_refinement(thickness / 2.0);
                    if vertical {
                        s.size.width = Some(px(thickness).into());
                    } else {
                        s.size.height = Some(px(thickness).into());
                    }
                })
                .with_spring(id_len, spring().to(length), move |el, value| {
                    el.style_with(move |s| {
                        if vertical {
                            s.size.height = Some(px(value).into());
                        } else {
                            s.size.width = Some(px(value).into());
                        }
                    })
                });

            strip = strip.child(pos.child(bar));
        }

        BaseTabs::new(gpui::ElementId::Name(id))
            .axis(self.axis)
            .flex()
            .when(vertical, |this| this.flex_col())
            .when(!vertical, |this| this.flex_row())
            .child(strip)
    }
}
