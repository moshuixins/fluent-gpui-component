//! Fluent 2 评分。
//!
//! 对应 React v9 `Rating` / `RatingDisplay`:星形由 canvas 绘制(空心为
//! EvenOdd 外/内轮廓);`Rating` 支持 `step(0.5)` 半星,点击按指针在星内的
//! 横向位置取值,`RatingDisplay` 按 value 小数比例裁剪填充。
//!
//! | 属性 | 取值 |
//! |---|---|
//! | `value` / `defaultValue` | 0..max,受控 / 非受控 |
//! | `max` | 星数,默认 5 |
//! | `size` | small(16)/ medium(20)/ large(28) |
//! | `color` | marigold(默认)/ neutral / brand |
//! | `disabled` | 禁用 |
//! | `readOnly` | 只读(Rating 仍可聚焦,但不改变值) |
//!
//! 悬停预览到指针所在星,点击设置值;整个控件是一个 Tab 停靠点,左右/上下
//! 方向键加减一,Home/End 到 0/max。`RatingDisplay` 是只读展示,可带评价数,
//! `compact` 时只显示一颗星 + 数值。

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, gap_refinement};
use fluent_tokens::{Color, TextRole, palette::MARIGOLD};
use gpui::{
    AnyElement, App, Bounds, ContentMask, ElementId, Hsla, InteractiveElement, IntoElement,
    ParentElement,
    PathBuilder, Pixels, Point, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled, Window, canvas, div, point, prelude::FluentBuilder as _, px, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// 尺寸。对应 Fluent 的 `size`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RatingSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl RatingSize {
    fn star(self) -> f32 {
        match self {
            RatingSize::Small => 16.0,
            RatingSize::Medium => 20.0,
            RatingSize::Large => 28.0,
        }
    }

    fn gap(self) -> f32 {
        match self {
            RatingSize::Small => 2.0,
            RatingSize::Medium => 4.0,
            RatingSize::Large => 4.0,
        }
    }

    fn text(self) -> TextRole {
        match self {
            RatingSize::Small => TextRole::Caption1,
            RatingSize::Medium => TextRole::Body1,
            RatingSize::Large => TextRole::Subtitle2,
        }
    }
}

/// 颜色。对应 Fluent 的 `color`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RatingColor {
    #[default]
    Marigold,
    Neutral,
    Brand,
}

type ChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Fluent 评分。
#[derive(IntoElement)]
pub struct Rating {
    id: SharedString,
    value: Option<f32>,
    default_value: f32,
    step: f32,
    max: usize,
    size: RatingSize,
    color: RatingColor,
    disabled: bool,
    read_only: bool,
    aria_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Rating {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: 0.0,
            step: 1.0,
            max: 5,
            size: RatingSize::Medium,
            color: RatingColor::Marigold,
            disabled: false,
            read_only: false,
            aria_label: None,
            on_change: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: f32) -> Self {
        self.default_value = value;
        self
    }

    /// 取值精度:0.5(半星)或 1(整星,默认),对应 Fluent 的 `step`。
    pub fn step(mut self, step: f32) -> Self {
        self.step = if step <= 0.5 { 0.5 } else { 1.0 };
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    pub fn size(mut self, size: RatingSize) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: RatingColor) -> Self {
        self.color = color;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn star_color(theme: &fluent_tokens::Theme, color: RatingColor) -> Color {
    match color {
        RatingColor::Marigold => MARIGOLD.primary,
        RatingColor::Neutral => theme.colors.neutral_foreground_2,
        RatingColor::Brand => theme.colors.brand_foreground_link,
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let c = &theme.colors;
        let step = self.step;
        let default_value = snap(self.default_value, step, self.max);
        let current = window
            .use_keyed_state(
                ElementId::Name(format!("{}-rating-value", self.id).into()),
                cx,
                move |_, _| Rc::new(Cell::new(default_value)),
            )
            .read(cx)
            .clone();
        let hovered = window
            .use_keyed_state(
                ElementId::Name(format!("{}-rating-hover", self.id).into()),
                cx,
                |_, _| Rc::new(Cell::new(None::<f32>)),
            )
            .read(cx)
            .clone();
        let content_rect = window
            .use_keyed_state(
                ElementId::Name(format!("{}-rating-content-rect", self.id).into()),
                cx,
                |_, _| Rc::new(Cell::new((0.0f32, 0.0f32))),
            )
            .read(cx)
            .clone();
        let focus = window
            .use_keyed_state(
                ElementId::Name(format!("{}-rating-focus", self.id).into()),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone()
            .tab_stop(!self.disabled);

        let value = snap(
            self.value.unwrap_or_else(|| current.get()),
            step,
            self.max,
        );
        let preview = hovered.get().map(|hover| snap(hover, step, self.max));
        let filled = preview.unwrap_or(value);
        let star = self.size.star();
        let gap = self.size.gap();
        let active_color = star_color(&theme, self.color);
        let empty_color = c.neutral_foreground_4;
        let disabled_color = c.neutral_foreground_disabled;
        let color = if self.disabled {
            disabled_color
        } else {
            active_color
        };
        let focus_color = c.stroke_focus_2;
        let role = self.size.text().style();
        let family = theme.font_family;
        let max = self.max;
        let read_only = self.read_only;
        let disabled = self.disabled;
        let id = self.id.clone();

        let change: ChangeHandler = Rc::new({
            let current = current.clone();
            let on_change = self.on_change.clone();
            move |value, window, cx| {
                if read_only || disabled {
                    return;
                }
                current.set(value);
                if let Some(handler) = on_change.as_ref() {
                    handler(value, window, cx);
                }
                window.refresh();
            }
        });

        let content_rect_for_measure = content_rect.clone();
        let mut root = div()
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(bounds) = bounds.first() {
                    content_rect_for_measure.set((
                        bounds.origin.x.as_f32(),
                        bounds.size.width.as_f32(),
                    ));
                }
            })
            .id(ElementId::Name(format!("{id}-rating").into()))
            .debug_selector(|| "rating".into())
            .role(Role::Slider)
            .aria_label(self.aria_label.clone().unwrap_or_else(|| "Rating".into()))
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(max as f64)
            .aria_numeric_value_step(step as f64)
            .when(!disabled, |this| {
                this.track_focus(&focus)
                    .on_mouse_down(gpui::MouseButton::Left, {
                        let focus = focus.clone();
                        move |_, window, cx| focus.focus(window, cx)
                    })
                    .focus_visible(move |mut s| {
                        s.box_shadow = Some(vec![gpui::BoxShadow {
                            color: focus_color.hsla(),
                            offset: gpui::point(px(0.0), px(0.0)),
                            blur_radius: px(0.0),
                            spread_radius: px(2.0),
                            inset: false,
                        }]);
                        s
                    })
                    .on_key_down({
                        let change = change.clone();
                        move |event, window, cx| {
                            let key = event.keystroke.key.as_str();
                            let next = match key {
                                "left" | "down" => {
                                    Some(snap(value - step, step, max))
                                }
                                "right" | "up" => {
                                    Some(snap(value + step, step, max))
                                }
                                "home" => Some(0.0),
                                "end" => Some(max as f32),
                                _ => None,
                            };
                            if let Some(next) = next
                                && next != value
                            {
                                change(next, window, cx);
                                window.prevent_default();
                            }
                        }
                    })
            })
            .when(!disabled && !read_only, |this| {
                let hovered_for_move = hovered.clone();
                let rect_for_move = content_rect.clone();
                let hovered_for_leave = hovered.clone();
                let rect_for_click = content_rect.clone();
                let change_for_click = change.clone();
                this.cursor_pointer()
                    .on_mouse_move(move |event, window, _cx| {
                        let next = rating_value_at(
                            event.position.x.as_f32(),
                            rect_for_move.get().0,
                            star,
                            gap,
                            max,
                            step,
                        );
                        if hovered_for_move.get() != Some(next) {
                            hovered_for_move.set(Some(next));
                            window.refresh();
                        }
                    })
                    .on_hover(move |is_hovered, window, _cx| {
                        if !is_hovered && hovered_for_leave.get().is_some() {
                            hovered_for_leave.set(None);
                            window.refresh();
                        }
                    })
                    .on_click(move |event, window, cx| {
                        let next = rating_value_at(
                            event.position().x.as_f32(),
                            rect_for_click.get().0,
                            star,
                            gap,
                            max,
                            step,
                        );
                        change_for_click(next, window, cx);
                    })
            })
            .style_with(move |s| {
                s.padding = fluent_base::padding_refinement(2.0, 2.0);
                s.corner_radii = fluent_base::corners_refinement(4.0);
            })
            .font_family(family)
            .text_size(px(role.size()))
            .line_height(px(role.line_height()));

        let mut content = div().flex().items_center().style_with(move |s| {
            s.gap = gap_refinement(gap, 0.0);
        });
        for index in 0..max {
            let fraction = (filled - index as f32).clamp(0.0, 1.0);
            let star_index = index;
            content = content.child(
                div()
                    .debug_selector(move || format!("rating-star-{star_index}"))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(star_canvas(
                        "rating-interactive",
                        index,
                        star,
                        fraction,
                        color.hsla(),
                        empty_color.hsla(),
                    )),
            );
        }
        root = root.child(content);

        root
    }
}

/// 只读评分展示。
#[derive(IntoElement)]
pub struct RatingDisplay {
    id: SharedString,
    value: f32,
    max: usize,
    count: Option<usize>,
    compact: bool,
    size: RatingSize,
    color: RatingColor,
}

impl RatingDisplay {
    pub fn new(id: impl Into<SharedString>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            max: 5,
            count: None,
            compact: false,
            size: RatingSize::Medium,
            color: RatingColor::Marigold,
        }
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    /// 评价数量,例如 `(1,234)`。
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// 只显示一颗星 + 数值。
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn size(mut self, size: RatingSize) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: RatingColor) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for RatingDisplay {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let star = self.size.star();
        let gap = self.size.gap();
        let active = star_color(&theme, self.color);
        let empty = theme.colors.neutral_foreground_4;
        let muted = theme.colors.neutral_foreground_3;
        let role = self.size.text().style();
        let family = theme.font_family;
        let count_text = self.count.map(format_count);

        let mut root = div()
            .id(ElementId::Name(format!("{}-rating-display", self.id).into()))
            .debug_selector(|| "rating-display".into())
            .role(Role::Label)
            .flex()
            .items_center()
            .style_with(move |s| s.gap = gap_refinement(gap, 0.0))
            .font_family(family)
            .text_size(px(role.size()))
            .line_height(px(role.line_height()));

        let stars = if self.compact { 1 } else { self.max };
        for index in 0..stars {
            // Fluent RatingDisplay 按每颗星的填充比例渲染;小数部分由 canvas
            // 裁剪左侧填充区域,而不是取整成整星。
            let fraction = if self.compact {
                1.0
            } else {
                (self.value - index as f32).clamp(0.0, 1.0)
            };
            root = root.child(star_canvas(
                "rating-display",
                index,
                star,
                fraction,
                active.hsla(),
                empty.hsla(),
            ));
        }

        if self.compact {
            root = root.child(
                div()
                    .text_color(active.hsla())
                    .font_weight(gpui::FontWeight::from(600.0))
                    .child(format!("{:.1}", self.value)),
            );
        }
        if let Some(count_text) = count_text {
            root = root.child(
                div()
                    .text_size(px(role.size() * 0.9))
                    .text_color(muted.hsla())
                    .child(count_text),
            );
        }

        root
    }
}

fn snap(value: f32, step: f32, max: usize) -> f32 {
    let step = if step <= 0.5 { 0.5 } else { 1.0 };
    ((value / step).round() * step).clamp(0.0, max as f32)
}

fn rating_value_at(
    pointer_x: f32,
    content_x: f32,
    star: f32,
    gap: f32,
    max: usize,
    step: f32,
) -> f32 {
    let stride = (star + gap).max(1.0);
    let relative = (pointer_x - content_x).max(0.0);
    let index = ((relative / stride).floor() as usize).min(max.saturating_sub(1));
    let within = (relative - index as f32 * stride).clamp(0.0, star.max(1.0));
    let fraction = if step <= 0.5 {
        if within >= star * 0.5 { 1.0 } else { 0.5 }
    } else {
        1.0
    };
    (index as f32 + fraction).min(max as f32)
}

fn add_star_points(builder: &mut PathBuilder, center: Point<Pixels>, radius: f32) {
    let inner = radius * 0.382;
    for index in 0..10 {
        let r = if index % 2 == 0 { radius } else { inner };
        let angle =
            -std::f32::consts::FRAC_PI_2 + index as f32 * std::f32::consts::PI / 5.0;
        let point = point(
            center.x + px(r * angle.cos()),
            center.y + px(r * angle.sin()),
        );
        if index == 0 {
            builder.move_to(point);
        } else {
            builder.line_to(point);
        }
    }
    builder.close();
}

fn star_fill_path(bounds: Bounds<Pixels>) -> Option<gpui::Path> {
    let center = bounds.center();
    let radius = bounds.size.width.min(bounds.size.height).as_f32() / 2.0;
    let mut builder = PathBuilder::fill();
    add_star_points(&mut builder, center, radius);
    builder.build().ok()
}

/// 空心星:外轮廓 + 内轮廓,用 EvenOdd 填充规则挖空。
fn star_outline_path(bounds: Bounds<Pixels>) -> Option<gpui::Path> {
    let center = bounds.center();
    let radius = bounds.size.width.min(bounds.size.height).as_f32() / 2.0;
    let mut builder = PathBuilder::fill();
    add_star_points(&mut builder, center, radius);
    add_star_points(&mut builder, center, (radius - 1.0).max(0.5));
    builder.build().ok()
}

fn star_canvas(
    prefix: &'static str,
    index: usize,
    star_size: f32,
    fraction: f32,
    active: Hsla,
    empty: Hsla,
) -> AnyElement {
    let fill = fraction.clamp(0.0, 1.0);
    let state = if fill >= 1.0 {
        "full"
    } else if fill <= 0.0 {
        "empty"
    } else {
        "partial"
    };
    let selector = format!("{prefix}-star-{index}-{state}");
    let canvas_element = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if fill <= 0.0 {
                if let Some(path) = star_outline_path(bounds) {
                    window.paint_path(path, empty);
                }
            } else if fill >= 1.0 {
                if let Some(path) = star_fill_path(bounds) {
                    window.paint_path(path, active);
                }
            } else {
                if let Some(path) = star_outline_path(bounds) {
                    window.paint_path(path, empty);
                }
                let mask = ContentMask {
                    bounds: Bounds::new(
                        bounds.origin,
                        size(bounds.size.width * fill, bounds.size.height),
                    ),
                };
                window.with_content_mask(Some(mask), |window| {
                    if let Some(path) = star_fill_path(bounds) {
                        window.paint_path(path, active);
                    }
                });
            }
        },
    )
    .style_with(move |s| {
        s.size.width = Some(px(star_size).into());
        s.size.height = Some(px(star_size).into());
    });
    div()
        .debug_selector(move || selector)
        .flex_none()
        .child(canvas_element)
        .into_any_element()
}

fn format_count(count: usize) -> SharedString {
    let digits = count.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 2);
    let bytes = digits.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if index > 0 && (bytes.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*byte as char);
    }
    format!("({out})").into()
}
