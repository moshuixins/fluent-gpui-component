//! Fluent 2 按钮。
//!
//! 公开 API 严格按 Fluent UI 2 的 `Button` 属性设计,三个正交轴:
//!
//! | 属性 | 取值 | 作用 |
//! |---|---|---|
//! | `appearance` | `secondary`(默认)/ `primary` / `outline` / `subtle` / `transparent` | 填充方式 |
//! | `color` | `neutral`(默认)/ `brand` / `danger` | 色相 |
//! | `shape` | `rounded`(默认)/ `circular` / `square` | 圆角形状 |
//!
//! 行为(role、禁用、Tab、Space/Enter 激活、点击回调)来自
//! [`gpui_base::Button`];这里只把上述设计规则翻译成样式。
//!
//! Fluent 的交互规则:light 下 hover 变暗、pressed 更暗;**focus 不换色,
//! 而是把描边加粗到 2px**。

use fluent_base::{
    ActiveTheme, BaseButton, ColorExt, ControlSize, border_refinement, corners_refinement,
    padding_refinement,
};
use fluent_tokens::{Color, Radius, Theme};
use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// 填充方式。对应 Fluent 2 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Appearance {
    /// 默认:浅底 + 描边。
    #[default]
    Secondary,
    /// 实心填充。
    Primary,
    /// 透明底 + 描边。
    Outline,
    /// 无描边,悬停浮出浅底。
    Subtle,
    /// 完全透明,无悬停反馈。
    Transparent,
}

/// 色相。对应 Fluent 2 的 `color`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ButtonColor {
    #[default]
    Neutral,
    Brand,
    Danger,
}

/// 形状。对应 Fluent 2 的 `shape`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ButtonShape {
    #[default]
    Rounded,
    Circular,
    Square,
}

/// 各交互态的配色。
struct ButtonColors {
    bg: Color,
    fg: Color,
    /// hover / pressed 时的文字色(Fluent 的 subtle 与 transparent 会变)。
    hover_fg: Color,
    border: Color,
    hover_bg: Color,
    hover_border: Color,
    pressed_bg: Color,
    pressed_border: Color,
}

fn resolve(appearance: Appearance, color: ButtonColor, theme: &Theme) -> ButtonColors {
    let c = &theme.colors;
    let none = Color::TRANSPARENT;

    // 色相决定"强调色"及其状态。
    let (accent, accent_hover, accent_pressed, accent_fg, accent_soft) = match color {
        ButtonColor::Neutral => (
            c.neutral_foreground_2,
            c.neutral_foreground_1,
            c.neutral_foreground_1,
            c.neutral_foreground_1,
            c.subtle_background_hover,
        ),
        ButtonColor::Brand => (
            c.brand_background,
            c.brand_background_hover,
            c.brand_background_pressed,
            c.neutral_foreground_on_brand,
            c.brand_background_2,
        ),
        ButtonColor::Danger => (
            c.danger_background,
            c.danger_background_hover,
            c.danger_background_pressed,
            c.neutral_foreground_on_brand,
            c.danger_background_subtle,
        ),
    };

    // 描边与文字用的色相(区别于实心填充用的 accent)。
    let (hue_stroke, hue_text) = match color {
        ButtonColor::Neutral => (c.neutral_stroke_1, c.neutral_foreground_1),
        ButtonColor::Brand => (c.brand_stroke_1, c.brand_foreground_1),
        ButtonColor::Danger => (c.danger_foreground, c.danger_foreground),
    };

    match appearance {
        Appearance::Secondary => ButtonColors {
            bg: c.neutral_background_1,
            fg: hue_text,
            hover_fg: hue_text,
            border: hue_stroke,
            hover_bg: c.neutral_background_1_hover,
            hover_border: match color {
                ButtonColor::Neutral => c.neutral_stroke_1_hover,
                ButtonColor::Brand => c.brand_stroke_2,
                ButtonColor::Danger => c.danger_background_hover,
            },
            pressed_bg: c.neutral_background_1_pressed,
            pressed_border: match color {
                ButtonColor::Neutral => c.neutral_stroke_1_pressed,
                ButtonColor::Brand => c.brand_stroke_1,
                ButtonColor::Danger => c.danger_foreground,
            },
        },
        Appearance::Primary => ButtonColors {
            bg: accent,
            fg: accent_fg,
            hover_fg: accent_fg,
            border: none,
            hover_bg: accent_hover,
            hover_border: none,
            pressed_bg: accent_pressed,
            pressed_border: none,
        },
        // Fluent 的 outline 只是"透明背景的 secondary":描边与文字仍用中性色,
        // hover / pressed 背景保持透明。它并不使用品牌色。
        Appearance::Outline => ButtonColors {
            bg: none,
            fg: c.neutral_foreground_1,
            hover_fg: c.neutral_foreground_1,
            border: c.neutral_stroke_1,
            hover_bg: none,
            hover_border: c.neutral_stroke_1_hover,
            pressed_bg: none,
            pressed_border: c.neutral_stroke_1_pressed,
        },
        // subtle:文字用 foreground2,hover 时加深到 foreground1。
        Appearance::Subtle => ButtonColors {
            bg: none,
            fg: c.neutral_foreground_2,
            hover_fg: c.neutral_foreground_1,
            border: none,
            hover_bg: accent_soft,
            hover_border: none,
            pressed_bg: match color {
                ButtonColor::Neutral => c.subtle_background_pressed,
                _ => accent_soft,
            },
            pressed_border: none,
        },
        // transparent:hover 时文字转品牌色(Fluent 的 Foreground2BrandHover)。
        Appearance::Transparent => ButtonColors {
            bg: none,
            fg: c.neutral_foreground_2,
            hover_fg: c.brand_foreground_1,
            border: none,
            hover_bg: none,
            hover_border: none,
            pressed_bg: none,
            pressed_border: none,
        },
    }
}

/// Fluent 2 按钮。
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    appearance: Appearance,
    color: ButtonColor,
    shape: ButtonShape,
    size: ControlSize,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            appearance: Appearance::Secondary,
            color: ButtonColor::Neutral,
            shape: ButtonShape::Rounded,
            size: ControlSize::Medium,
            disabled: false,
            tooltip: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// `appearance`:填充方式。
    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// `color`:色相。
    pub fn color(mut self, color: ButtonColor) -> Self {
        self.color = color;
        self
    }

    /// `shape`:圆角形状。
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }

    /// `size`:控件尺寸。
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 悬停时显示 Fluent 工具提示。
    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    // ---- 便捷构造(等价于属性组合) -------------------------------------

    /// 主按钮:`appearance=primary`、`color=brand`。
    pub fn primary(self) -> Self {
        self.appearance(Appearance::Primary)
            .color(ButtonColor::Brand)
    }

    pub fn secondary(self) -> Self {
        self.appearance(Appearance::Secondary)
    }

    /// 描边按钮:`appearance=outline`、`color=brand`。
    pub fn outline(self) -> Self {
        self.appearance(Appearance::Outline)
            .color(ButtonColor::Brand)
    }

    pub fn subtle(self) -> Self {
        self.appearance(Appearance::Subtle)
    }

    pub fn transparent(self) -> Self {
        self.appearance(Appearance::Transparent)
    }

    /// 危险按钮:保持当前 appearance,只把色相换成 danger。
    ///
    /// Fluent 里 danger 是 `color`,不是 `appearance` —— 所以
    /// `secondary().danger()` 是红描边按钮,`primary().danger()` 是红色实心。
    pub fn danger(self) -> Self {
        self.color(ButtonColor::Danger)
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let radius = match self.shape {
            ButtonShape::Rounded => theme.radius(Radius::Medium),
            ButtonShape::Circular => theme.radius(Radius::Circular),
            ButtonShape::Square => theme.radius(Radius::None),
        };
        let role = size.text_role().style();
        let disabled = self.disabled;

        let colors = if disabled {
            ButtonColors {
                bg: theme.colors.neutral_background_disabled,
                fg: theme.colors.neutral_foreground_disabled,
                hover_fg: theme.colors.neutral_foreground_disabled,
                border: Color::TRANSPARENT,
                hover_bg: theme.colors.neutral_background_disabled,
                hover_border: Color::TRANSPARENT,
                pressed_bg: theme.colors.neutral_background_disabled,
                pressed_border: Color::TRANSPARENT,
            }
        } else {
            resolve(self.appearance, self.color, &theme)
        };

        let focus_color = theme.colors.stroke_focus_2;
        let family = theme.font_family;
        let text_size = px(role.size());
        let line_height = px(role.line_height());
        // Fluent 的 small 按钮字重是 Regular,medium/large 才是 Semibold。
        let weight = if size == ControlSize::Small {
            FontWeight::from(400.0)
        } else {
            FontWeight::from(role.weight.value() as f32)
        };
        // minWidth 按尺寸:small 64px,medium/large 96px。
        let min_width = if size == ControlSize::Small { 64.0 } else { 96.0 };
        let label = self.label.clone();
        let fg = colors.fg;
        let hover_fg = colors.hover_fg;
        // 简化:hover 文字色挂在文字自身上(按钮的 hover 区域大于文字)。
        // gpui 的子元素不会继承父元素的伪状态,真正的整块 hover 变色需要
        // group hover,留待有需要时再接。
        let hover_changes_text = hover_fg != fg;

        let tooltip = self.tooltip.clone();
        let mut button = BaseButton::new(self.id)
            .disabled(disabled)
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .when(!disabled, |this| {
                this.hover(move |mut s| {
                    s.background = Some(colors.hover_bg.hsla().into());
                    s.border_color = Some(colors.hover_border.hsla());
                    s
                })
                .active(move |mut s| {
                    s.background = Some(colors.pressed_bg.hsla().into());
                    s.border_color = Some(colors.pressed_border.hsla());
                    s
                })
                // Fluent 的焦点指示不是把边框加粗,而是:
                // 1px 边框转为 colorStrokeFocus2,再叠 1px 的 inset 阴影。
                .focus_visible(move |mut s| {
                    s.border_color = Some(focus_color.hsla());
                    s.box_shadow = Some(vec![gpui::BoxShadow {
                        color: focus_color.hsla(),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(1.0),
                        inset: true,
                    }]);
                    s
                })
            });

        if let Some(text) = tooltip {
            button = crate::tooltip::TooltipExt::tooltip_text(button, text)
                // Fluent 的 tooltip 出现得快:300ms 足够区分"路过"和"停留"。
                .tooltip_show_delay(std::time::Duration::from_millis(300));
        }

        {
            let s = button.style();
            s.background = Some(colors.bg.hsla().into());
            s.border_widths = border_refinement(1.0);
            s.border_color = Some(colors.border.hsla());
            s.corner_radii = corners_refinement(radius);
            s.padding = padding_refinement(0.0, size.padding_horizontal());
            s.size.height = Some(px(size.height()).into());
            s.min_size.width = Some(px(min_width).into());
        }

        button.child(
            div()
                .font_family(family)
                .text_size(text_size)
                .line_height(line_height)
                .font_weight(weight)
                .text_color(fg.hsla())
                .when(hover_changes_text, |this| {
                    this.hover(move |mut s| {
                        s.text.color = Some(hover_fg.hsla());
                        s
                    })
                })
                .child(label),
        )
    }
}
