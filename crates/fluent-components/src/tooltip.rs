//! Fluent 2 工具提示(属性式)。
//!
//! 用法是一个扩展方法,挂在任何可交互元素上:
//!
//! ```ignore
//! Button::new("save").label("保存").tooltip_text("保存到本地")
//! ```
//!
//! ### 为什么是属性式
//!
//! gpui 的 tooltip 机制(`StatefulInteractiveElement::tooltip`)本身就是属性式的:
//! 由框架负责 hover 检测、显示延迟、鼠标跟随与销毁。它接受一个 `AnyView`,所以
//! 我们只需要提供一个 Fluent 风格的气泡视图([`FluentTooltip`])。
//!
//! ### 默认是浅色气泡
//!
//! Fluent v9 的 Tooltip 默认 `appearance="normal"`:浅色底
//! `colorNeutralBackground1` 配 `colorNeutralForeground1` 文字;深色气泡是
//! `appearance="inverted"`,用 `colorNeutralBackgroundStatic` 配
//! `ForegroundStaticInverted`。
//!
//! 与 React v9 (`useTooltipStyles`) 对齐:最大宽 240px、padding
//! `4px 11px 6px`、12/16 字号、4px 圆角、shadow8 的双层阴影。
//!
//! ### 参数对照
//!
//! | Fluent v9 | 本库 |
//! |---|---|
//! | `content` | `FluentTooltip::new(text)` 或 `.content(factory)`(任意 `AnyElement`,每次渲染重建) |
//! | `appearance` | `TooltipAppearance::Normal / Inverted` |
//! | `withArrow` | `with_arrow(bool)`,默认 false |
//! | `showDelay` | `TooltipOptions::show_delay(Duration)`,默认 250ms |
//! | `relationship` | `TooltipRelationship::Label / Description(默认) / Inaccessible` |
//! | `hideDelay` | 不支持(gpui 在指针离开时立即隐藏,等价默认 0) |
//! | `positioning` | 不支持(gpui tooltip 管线自动选择上下方) |
//! | `visible` / `defaultVisible` / `onVisibleChange` | 不支持(gpui tooltip 完全由 hover 驱动) |
//! | `mountNode` | 无 DOM portal 概念,不适用 |

use fluent_base::{ActiveTheme, ColorExt, StyleBuilderExt, corners_refinement, padding_refinement};
use fluent_tokens::{Color, Radius, TextRole};
use gpui::{
    AnyElement, AnyView, App, AppContext as _, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, PathBuilder, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, point, px,
};
use std::rc::Rc;
use std::time::Duration;

/// 外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TooltipAppearance {
    /// 浅色气泡(默认)。
    #[default]
    Normal,
    /// 深色气泡。
    Inverted,
}

/// 触发器与 tooltip 内容的无障碍关系。对应 Fluent 的 `relationship`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TooltipRelationship {
    /// tooltip 内容作为触发器的可访问名称(映射到 `aria_label`)。
    Label,
    /// tooltip 内容作为触发器的补充描述(映射到 `aria_description`,默认)。
    #[default]
    Description,
    /// 不建立无障碍关系。
    Inaccessible,
}

/// Tooltip 的展示参数。对应 Fluent v9 `Tooltip` 的 props。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TooltipOptions {
    appearance: TooltipAppearance,
    with_arrow: bool,
    show_delay: Duration,
    relationship: TooltipRelationship,
}

impl TooltipOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn appearance(mut self, appearance: TooltipAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 气泡下方的小三角。对应 Fluent 的 `withArrow`,默认 false。
    pub fn with_arrow(mut self, with_arrow: bool) -> Self {
        self.with_arrow = with_arrow;
        self
    }

    /// 显示延迟。对应 Fluent 的 `showDelay`,默认 250ms。
    pub fn show_delay(mut self, delay: Duration) -> Self {
        self.show_delay = delay;
        self
    }

    /// 与触发器的无障碍关系。对应 Fluent 的 `relationship`,默认 Description。
    pub fn relationship(mut self, relationship: TooltipRelationship) -> Self {
        self.relationship = relationship;
        self
    }
}

impl Default for TooltipOptions {
    fn default() -> Self {
        Self {
            appearance: TooltipAppearance::Normal,
            with_arrow: false,
            show_delay: Duration::from_millis(250),
            relationship: TooltipRelationship::Description,
        }
    }
}

type ContentFactory = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

enum TooltipContent {
    Text(SharedString),
    /// 富内容工厂:每次渲染重建,可捕获 Entity 等可克隆状态。
    Custom(ContentFactory),
}

/// Fluent 工具提示气泡。由 gpui 的 tooltip 管线显示,不需要手动挂载。
pub struct FluentTooltip {
    content: TooltipContent,
    appearance: TooltipAppearance,
    with_arrow: bool,
}

impl FluentTooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            content: TooltipContent::Text(text.into()),
            appearance: TooltipAppearance::Normal,
            with_arrow: false,
        }
    }

    /// 富内容槽(对应 Fluent 的 `content: ReactNode`)。工厂在每次渲染时调用,
    /// 因此可以捕获 `Entity`、`Rc<RefCell<_>>` 等并返回任意元素。
    pub fn content(
        mut self,
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = TooltipContent::Custom(Rc::new(content));
        self
    }

    pub fn appearance(mut self, appearance: TooltipAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 气泡下方的小三角。对应 Fluent 的 `withArrow`。
    pub fn with_arrow(mut self, with_arrow: bool) -> Self {
        self.with_arrow = with_arrow;
        self
    }
}

fn arrow_path(bounds: gpui::Bounds<Pixels>) -> Option<gpui::Path> {
    let mut builder = PathBuilder::fill();
    builder.move_to(bounds.origin);
    builder.line_to(point(
        bounds.origin.x + bounds.size.width,
        bounds.origin.y,
    ));
    builder.line_to(point(
        bounds.origin.x + bounds.size.width / 2.0,
        bounds.origin.y + bounds.size.height,
    ));
    builder.close();
    builder.build().ok()
}

impl Render for FluentTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let radius = theme.radius(Radius::Medium);
        let role = TextRole::Caption1.style();
        let (bg, fg) = match self.appearance {
            TooltipAppearance::Normal => (
                theme.colors.neutral_background_1,
                theme.colors.neutral_foreground_1,
            ),
            TooltipAppearance::Inverted => (
                theme.colors.neutral_background_static,
                theme.colors.neutral_foreground_static_inverted,
            ),
        };
        let shadow_ambient = theme.colors.shadow_ambient;
        let shadow_key = theme.colors.shadow_key;
        let family = theme.font_family;

        // 纯文本与富内容共用同一个内容槽;富内容每次渲染重建。
        let content: AnyElement = match &self.content {
            TooltipContent::Text(text) => div()
                .debug_selector(|| "tooltip-text-content".into())
                .child(text.clone())
                .into_any_element(),
            TooltipContent::Custom(factory) => factory(window, cx),
        };

        let surface = div()
            .id(ElementId::Name("fluent-tooltip-surface".into()))
            .role(Role::Tooltip)
            .debug_selector(|| "tooltip-surface".into())
            .style_with(move |s| {
                s.background = Some(bg.hsla().into());
                s.corner_radii = corners_refinement(radius);
                // Fluent:padding: 4px 11px 6px 11px。
                s.padding = padding_refinement(0.0, 11.0);
                s.padding.top = Some(px(4.0).into());
                s.padding.bottom = Some(px(6.0).into());
                s.max_size.width = Some(px(240.0).into());
                // Fluent 的 1px colorTransparentStroke 描边(高对比主题下可见)。
                s.border_widths = fluent_base::border_refinement(1.0);
                s.border_color = Some(Color::TRANSPARENT.hsla());
                // shadow8:0 0 2 ambient + 0 4 8 key。
                s.box_shadow = Some(vec![
                    gpui::BoxShadow {
                        color: shadow_key.hsla(),
                        offset: point(px(0.0), px(4.0)),
                        blur_radius: px(8.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                    gpui::BoxShadow {
                        color: shadow_ambient.hsla(),
                        offset: point(px(0.0), px(0.0)),
                        blur_radius: px(2.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                ]);
            })
            .child(
                div()
                    .font_family(family)
                    .text_size(px(role.size()))
                    .line_height(px(role.line_height()))
                    .text_color(fg.hsla())
                    .child(content),
            );
        if !self.with_arrow {
            return surface.into_any_element();
        }
        let arrow_color = bg.hsla();
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(surface)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if let Some(path) = arrow_path(bounds) {
                            window.paint_path(path, arrow_color);
                        }
                    },
                )
                .style_with(|s| {
                    s.size.width = Some(px(9.0).into());
                    s.size.height = Some(px(6.0).into());
                    s.margin.top = Some(px(-1.0).into());
                }),
            )
            .into_any_element()
    }
}

/// 把 tooltip 挂到元素上的扩展方法。
///
/// 覆盖了 `StatefulInteractiveElement` 的所有实现者 —— 我们的按钮、复选框、
/// 输入框底层都是它。
pub trait TooltipExt: gpui::StatefulInteractiveElement + Sized {
    /// 鼠标悬停时显示 Fluent 工具提示(浅色,默认外观)。
    ///
    /// 默认显示延迟 250ms,与 Fluent 的 `showDelay` 一致。
    fn tooltip_text(self, text: impl Into<SharedString>) -> Self {
        self.tooltip_with_options(text, TooltipOptions::default())
    }

    /// 浅色气泡 + 下方箭头(`withArrow`)。
    fn tooltip_with_arrow(self, text: impl Into<SharedString>) -> Self {
        self.tooltip_with_options(text, TooltipOptions::default().with_arrow(true))
    }

    /// 深色气泡 + 下方箭头。
    fn tooltip_inverted_with_arrow(self, text: impl Into<SharedString>) -> Self {
        self.tooltip_with_options(
            text,
            TooltipOptions::default()
                .appearance(TooltipAppearance::Inverted)
                .with_arrow(true),
        )
    }

    /// 鼠标悬停时显示深色 Fluent 工具提示(`appearance="inverted"`)。
    fn tooltip_inverted(self, text: impl Into<SharedString>) -> Self {
        self.tooltip_with_options(
            text,
            TooltipOptions::default().appearance(TooltipAppearance::Inverted),
        )
    }

    /// 纯文本 + 完整 Fluent 参数:appearance、withArrow、showDelay、relationship。
    fn tooltip_with_options(
        self,
        text: impl Into<SharedString>,
        options: TooltipOptions,
    ) -> Self {
        let text: SharedString = text.into();
        let accessible = text.clone();
        let element = self
            .tooltip(move |_, cx| {
                let tooltip = FluentTooltip::new(text.clone())
                    .appearance(options.appearance)
                    .with_arrow(options.with_arrow);
                AnyView::from(cx.new(|_| tooltip))
            })
            .tooltip_show_delay(options.show_delay);
        match options.relationship {
            TooltipRelationship::Label => element.aria_label(accessible),
            TooltipRelationship::Description => element.aria_description(accessible),
            TooltipRelationship::Inaccessible => element,
        }
    }

    /// 富内容 tooltip(对应 Fluent 的 `content: ReactNode`)。
    ///
    /// 工厂在每次显示/重绘时调用,可捕获 `Entity`、`Rc<RefCell<_>>` 等状态
    /// 并返回任意 `AnyElement`。默认浅色、无箭头、250ms。
    fn tooltip_rich(
        self,
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.tooltip_rich_with_options(content, TooltipOptions::default())
    }

    /// 富内容 + 完整 Fluent 参数。
    ///
    /// `relationship` 只对纯文本 tooltip 生效:gpui 无法从任意元素推导可访问
    /// 描述文本,富内容请自行在触发器上设置 `aria_label` / `aria_description`。
    fn tooltip_rich_with_options(
        self,
        content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
        options: TooltipOptions,
    ) -> Self {
        let content = Rc::new(content);
        self.tooltip(move |_, cx| {
            let content = content.clone();
            let tooltip = FluentTooltip::new("")
                .content(move |window, cx| content.as_ref()(window, cx))
                .appearance(options.appearance)
                .with_arrow(options.with_arrow);
            AnyView::from(cx.new(|_| tooltip))
        })
        .tooltip_show_delay(options.show_delay)
    }
}

impl<T: gpui::StatefulInteractiveElement> TooltipExt for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_default_to_fluent_values() {
        let options = TooltipOptions::default();
        assert_eq!(options.appearance, TooltipAppearance::Normal);
        assert!(!options.with_arrow);
        assert_eq!(options.show_delay, Duration::from_millis(250));
        assert_eq!(options.relationship, TooltipRelationship::Description);
    }

    #[test]
    fn options_builders_override_defaults() {
        let options = TooltipOptions::new()
            .appearance(TooltipAppearance::Inverted)
            .with_arrow(true)
            .show_delay(Duration::from_millis(50))
            .relationship(TooltipRelationship::Label);
        assert_eq!(options.appearance, TooltipAppearance::Inverted);
        assert!(options.with_arrow);
        assert_eq!(options.show_delay, Duration::from_millis(50));
        assert_eq!(options.relationship, TooltipRelationship::Label);
    }
}
