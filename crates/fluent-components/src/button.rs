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
//! 另有 `icon` / `iconPosition`(icon-only 时自动用 24/32/40 的固定宽)与
//! `disabledFocusable`(视觉禁用但仍可 Tab 聚焦)。
//!
//! 行为(role、禁用、Tab、Space/Enter 激活、点击回调)来自
//! [`gpui_base::Button`];这里只把上述设计规则翻译成样式。
//!
//! Fluent 的交互规则:hover/pressed 用 100ms `durationFaster` +
//! `curveEasyEase` 在 background/border 上过渡(spring 近似);**focus 不换色,
//! 而是把描边加粗到 2px**。

use fluent_base::{
    ActiveTheme, BaseButton, ColorExt, ControlSize, StyleBuilderExt, border_refinement,
    corners_refinement, easing,
};
use fluent_tokens::{Color, Curve, Duration, Radius, TextRole, Theme, mix};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use crate::icon::{Icon, IconName};
use std::cell::Cell;
use std::rc::Rc;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[cfg(test)]
pub(crate) static ANIM_LOG: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());
#[cfg(test)]
pub(crate) static HOVER_LOG: std::sync::Mutex<Vec<bool>> = std::sync::Mutex::new(Vec::new());
#[cfg(test)]
pub(crate) static DOWN_LOG: std::sync::Mutex<Vec<()>> = std::sync::Mutex::new(Vec::new());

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

/// SplitButton 中的位置(用于去掉相邻圆角/加分隔线)。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum SplitPart {
    #[default]
    None,
    Primary,
    Menu,
}

/// 图标相对文字的位置。对应 Fluent 的 `iconPosition`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum IconPosition {
    #[default]
    Before,
    After,
}

#[derive(Clone, Copy)]
struct ButtonInteraction {
    hovered: bool,
    pressed: bool,
    /// 当前插值值(0 base / 1 hover / 2 pressed)。
    value: f32,
    /// 本次过渡起点。
    from: f32,
    target: f32,
    started: crate::Instant,
}

impl Default for ButtonInteraction {
    fn default() -> Self {
        Self {
            hovered: false,
            pressed: false,
            value: 0.0,
            from: 0.0,
            target: 0.0,
            started: crate::Instant::now(),
        }
    }
}

fn interaction_target(hovered: bool, pressed: bool) -> f32 {
    if pressed {
        2.0
    } else if hovered {
        1.0
    } else {
        0.0
    }
}

/// 按 Fluent 的 100ms `curveEasyEase` 计算当前值。
fn color_transition(state: &ButtonInteraction, now: crate::Instant) -> f32 {
    let total = Duration::Faster.ms() as f32 / 1000.0;
    let elapsed = now.saturating_duration_since(state.started).as_secs_f32();
    if total <= 0.0 || elapsed >= total {
        state.target
    } else {
        state.from + (state.target - state.from) * easing(Curve::EasyEase)(elapsed / total)
    }
}

/// 在 base → hover → pressed 三段色之间插值(spring 目标是 0/1/2)。
fn lerp3(colors: (Color, Color, Color), t: f32) -> Color {
    if t <= 1.0 {
        mix(colors.0, colors.1, t.clamp(0.0, 1.0))
    } else {
        mix(colors.1, colors.2, (t - 1.0).clamp(0.0, 1.0))
    }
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
    /// 选中态 outline 会加粗到 2px。
    border_width: f32,
}

fn resolve(
    appearance: Appearance,
    color: ButtonColor,
    theme: &Theme,
    checked: bool,
    accessible: bool,
) -> ButtonColors {
    let c = &theme.colors;
    let none = Color::TRANSPARENT;

    // 选中态(ToggleButton):official checked styles 与 color 轴无关,
    // isAccessible 则统一用品牌填充。
    if checked {
        if accessible {
            return ButtonColors {
                bg: c.brand_background,
                fg: c.neutral_foreground_on_brand,
                hover_fg: c.neutral_foreground_on_brand,
                border: none,
                hover_bg: c.brand_background_hover,
                hover_border: none,
                pressed_bg: c.brand_background_pressed,
                pressed_border: none,
                border_width: 1.0,
            };
        }
        return match appearance {
            Appearance::Secondary => ButtonColors {
                bg: c.neutral_background_1_selected,
                fg: c.neutral_foreground_1_selected,
                hover_fg: c.neutral_foreground_1_hover,
                border: c.neutral_stroke_1,
                hover_bg: c.neutral_background_1_hover,
                hover_border: c.neutral_stroke_1_hover,
                pressed_bg: c.neutral_background_1_pressed,
                pressed_border: c.neutral_stroke_1_pressed,
                border_width: 1.0,
            },
            Appearance::Outline => ButtonColors {
                bg: none,
                fg: c.neutral_foreground_1,
                hover_fg: c.neutral_foreground_1,
                border: c.neutral_stroke_1,
                hover_bg: none,
                hover_border: c.neutral_stroke_1_hover,
                pressed_bg: none,
                pressed_border: c.neutral_stroke_1_pressed,
                border_width: 2.0,
            },
            Appearance::Primary => ButtonColors {
                bg: c.brand_background_selected,
                fg: c.neutral_foreground_on_brand,
                hover_fg: c.neutral_foreground_on_brand,
                border: none,
                hover_bg: c.brand_background_hover,
                hover_border: none,
                pressed_bg: c.brand_background_pressed,
                pressed_border: none,
                border_width: 1.0,
            },
            Appearance::Subtle => ButtonColors {
                bg: c.subtle_background_selected,
                fg: c.neutral_foreground_2_selected,
                hover_fg: c.neutral_foreground_2_hover,
                border: none,
                hover_bg: c.subtle_background_hover,
                hover_border: none,
                pressed_bg: c.subtle_background_pressed,
                pressed_border: none,
                border_width: 1.0,
            },
            Appearance::Transparent => ButtonColors {
                bg: none,
                fg: c.neutral_foreground_2_brand_selected,
                hover_fg: c.neutral_foreground_2_brand_hover,
                border: none,
                hover_bg: none,
                hover_border: none,
                pressed_bg: none,
                pressed_border: none,
                border_width: 1.0,
            },
        };
    }

    // 色相决定"强调色"及其状态。
    let (accent, accent_hover, accent_pressed, accent_fg, accent_soft) = match color {
        // 中性实心按钮(primary + neutral):用反色底 + 反色文字,
        // hover/pressed 走 foreground2/1,保证 light/dark 都可读。
        ButtonColor::Neutral => (
            c.neutral_background_inverted,
            c.neutral_foreground_2,
            c.neutral_foreground_1,
            c.neutral_foreground_inverted,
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
            border_width: 1.0,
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
            border_width: 1.0,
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
            border_width: 1.0,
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
            border_width: 1.0,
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
            border_width: 1.0,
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
    disabled_focusable: bool,
    icon: Option<AnyElement>,
    icon_position: IconPosition,
    tooltip: Option<SharedString>,
    aria_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    /// ToggleButton 的选中态(复用 Button 的绘制逻辑)。
    checked: bool,
    /// ToggleButton 的 `isAccessible`。
    accessible_checked: bool,
    /// CompoundButton 的第二行文字。
    secondary_content: Option<SharedString>,
    /// MenuButton 的后置下拉箭头。
    menu_icon: bool,
    split: SplitPart,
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
            disabled_focusable: false,
            icon: None,
            icon_position: IconPosition::Before,
            tooltip: None,
            aria_label: None,
            on_click: None,
            checked: false,
            accessible_checked: false,
            secondary_content: None,
            menu_icon: false,
            split: SplitPart::None,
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

    /// `disabledFocusable`:视觉上是禁用态,但仍可 Tab 聚焦(不响应点击)。
    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.disabled_focusable = disabled_focusable;
        self
    }

    /// 图标。只有图标、没有文字时,按钮自动变成 icon-only 尺寸。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 无障碍名称;纯图标按钮应显式提供。对应 `aria-label`。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 图标在文字前(默认)还是后。
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let radius = match self.shape {
            ButtonShape::Rounded => theme.radius(Radius::Medium),
            ButtonShape::Circular => theme.radius(Radius::Circular),
            ButtonShape::Square => theme.radius(Radius::None),
        };
        let compound = self.secondary_content.is_some();
        let split = self.split;
        let split_menu = split == SplitPart::Menu;
        let role = if compound && size != ControlSize::Large {
            TextRole::Body1Strong.style()
        } else {
            size.text_role().style()
        };
        let inactive = self.disabled || self.disabled_focusable;
        let base_disabled = inactive && !self.disabled_focusable;

        let interaction = window.use_keyed_state(
            ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "interaction".into()),
            cx,
            |_, _| Rc::new(Cell::new(ButtonInteraction::default())),
        );
        let state = interaction.read(cx).get();
        let now = cx.background_executor().now();
        let target = if inactive {
            0.0
        } else {
            interaction_target(state.hovered, state.pressed)
        };
        let value = if inactive {
            0.0
        } else {
            color_transition(&state, now)
        };
        if !inactive && (value - target).abs() > 0.0005 {
            window.request_animation_frame();
        }
        #[cfg(test)]
        ANIM_LOG.lock().unwrap().push(value);

        let colors = if inactive {
            ButtonColors {
                bg: theme.colors.neutral_background_disabled,
                fg: theme.colors.neutral_foreground_disabled,
                hover_fg: theme.colors.neutral_foreground_disabled,
                border: Color::TRANSPARENT,
                hover_bg: theme.colors.neutral_background_disabled,
                hover_border: Color::TRANSPARENT,
                pressed_bg: theme.colors.neutral_background_disabled,
                pressed_border: Color::TRANSPARENT,
                border_width: 1.0,
            }
        } else {
            resolve(
                self.appearance,
                self.color,
                &theme,
                self.checked,
                self.accessible_checked,
            )
        };

        let focus_color = theme.colors.stroke_focus_2;
        let family = theme.font_family;
        let text_size = px(role.size());
        let line_height = px(role.line_height());
        // Fluent 的 small 按钮字重是 Regular,medium/large 才是 Semibold;
        // CompoundButton 的 small 仍用 semibold(字号由 compound 规则覆盖)。
        let weight = if !compound && size == ControlSize::Small {
            FontWeight::from(400.0)
        } else {
            FontWeight::from(role.weight.value() as f32)
        };
        let has_label = !self.label.is_empty();
        let icon_only = split_menu || (self.icon.is_some() && !has_label);
        // 图标:普通 20/20/24,compound 40;与文字间距 4/6/6,compound 12。
        let icon_size = if compound {
            40.0
        } else if size == ControlSize::Large {
            24.0
        } else {
            20.0
        };
        let icon_gap = if compound {
            12.0
        } else if size == ControlSize::Small {
            4.0
        } else {
            6.0
        };
        // minWidth:带文字 64/96;icon-only 24/32/40;split 的菜单段也按 24/32/40。
        let (min_width, max_width) = if split_menu || icon_only {
            match size {
                ControlSize::Small => (24.0, Some(24.0)),
                ControlSize::Medium => (32.0, Some(32.0)),
                ControlSize::Large => (40.0, Some(40.0)),
            }
        } else {
            let w = if size == ControlSize::Small { 64.0 } else { 96.0 };
            (w, None)
        };
        // (top, right, bottom, left)
        let padding_edges = if split_menu {
            (0.0, 0.0, 0.0, 0.0)
        } else if compound {
            match size {
                ControlSize::Small => (8.0, 8.0, 10.0, 8.0),
                ControlSize::Medium => (14.0, 12.0, 16.0, 12.0),
                ControlSize::Large => (18.0, 16.0, 20.0, 16.0),
            }
        } else if icon_only {
            let p = match size {
                ControlSize::Small => 1.0,
                ControlSize::Medium => 5.0,
                ControlSize::Large => 7.0,
            };
            (0.0, p, 0.0, p)
        } else {
            let p = size.padding_horizontal();
            (0.0, p, 0.0, p)
        };
        let label = self.label.clone();
        let icon_position = self.icon_position;
        let (before_icon, after_icon) = match (self.icon, icon_position) {
            (Some(icon), IconPosition::Before) => (Some(icon), None),
            (Some(icon), IconPosition::After) => (None, Some(icon)),
            (None, _) => (None, None),
        };
        let fg = colors.fg;
        let hover_fg = colors.hover_fg;
        let bg_states = (colors.bg, colors.hover_bg, colors.pressed_bg);
        let border_states = (colors.border, colors.hover_border, colors.pressed_border);
        let fg_states = (fg, hover_fg, hover_fg);
        let c = &theme.colors;
        let sec_states = if inactive {
            (
                c.neutral_foreground_disabled,
                c.neutral_foreground_disabled,
                c.neutral_foreground_disabled,
            )
        } else if self.accessible_checked || self.appearance == Appearance::Primary {
            (
                c.neutral_foreground_on_brand,
                c.neutral_foreground_on_brand,
                c.neutral_foreground_on_brand,
            )
        } else if self.appearance == Appearance::Transparent {
            (
                c.neutral_foreground_2,
                c.neutral_foreground_2_brand_hover,
                c.neutral_foreground_2_brand_pressed,
            )
        } else {
            (
                c.neutral_foreground_2,
                c.neutral_foreground_2_hover,
                c.neutral_foreground_2_pressed,
            )
        };
        let secondary = self.secondary_content.clone();
        let menu_icon = self.menu_icon;

        let button_id = self.id.clone();
        let tooltip = self.tooltip.clone();
        // Fluent derives the accessible name from visible label content.
        // gpui-base needs it explicitly; aria_label still wins for icon-only
        // buttons and overrides.
        let a11y_label = self.aria_label.clone().or_else(|| {
            (!self.label.is_empty()).then(|| self.label.clone())
        });
        let mut button = BaseButton::new(button_id.clone())
            .when_some(a11y_label, |this, label| this.accessibility_label(label))
            // disabledFocusable:交给 gpui-base 时不算 disabled,这样仍可 Tab 聚焦;
            // 点击/hover/active 都不挂,视觉用禁用色。
            .disabled(base_disabled)
            .when_some((!inactive).then_some(self.on_click).flatten(), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .when(!inactive, |this| {
                let hover_state = interaction.clone();
                let down_state = interaction.clone();
                let up_state = interaction.clone();
                let out_state = interaction;
                this.on_hover(move |hovered, window, cx| {
                    #[cfg(test)]
                    HOVER_LOG.lock().unwrap().push(*hovered);
                    let now = cx.background_executor().now();
                    let mut changed = false;
                    hover_state.update(cx, |cell, _| {
                        let mut s = cell.get();
                        if s.hovered != *hovered {
                            let current = color_transition(&s, now);
                            s.from = current;
                            s.value = current;
                            s.hovered = *hovered;
                            s.target = interaction_target(s.hovered, s.pressed);
                            s.started = now;
                            cell.set(s);
                            changed = true;
                        }
                    });
                    if changed {
                        window.refresh();
                    }
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    #[cfg(test)]
                    DOWN_LOG.lock().unwrap().push(());
                    let now = cx.background_executor().now();
                    let mut changed = false;
                    down_state.update(cx, |cell, _| {
                        let mut s = cell.get();
                        if !s.pressed {
                            let current = color_transition(&s, now);
                            s.from = current;
                            s.value = current;
                            s.pressed = true;
                            s.target = interaction_target(s.hovered, s.pressed);
                            s.started = now;
                            cell.set(s);
                            changed = true;
                        }
                    });
                    if changed {
                        window.refresh();
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    let now = cx.background_executor().now();
                    let mut changed = false;
                    up_state.update(cx, |cell, _| {
                        let mut s = cell.get();
                        if s.pressed {
                            let current = color_transition(&s, now);
                            s.from = current;
                            s.value = current;
                            s.pressed = false;
                            s.target = interaction_target(s.hovered, s.pressed);
                            s.started = now;
                            cell.set(s);
                            changed = true;
                        }
                    });
                    if changed {
                        window.refresh();
                    }
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    let now = cx.background_executor().now();
                    let mut changed = false;
                    out_state.update(cx, |cell, _| {
                        let mut s = cell.get();
                        if s.pressed {
                            let current = color_transition(&s, now);
                            s.from = current;
                            s.value = current;
                            s.pressed = false;
                            s.target = interaction_target(s.hovered, s.pressed);
                            s.started = now;
                            cell.set(s);
                            changed = true;
                        }
                    });
                    if changed {
                        window.refresh();
                    }
                })
            })
            .when(!base_disabled, |this| {
                // Fluent 的焦点指示不是把边框加粗,而是:
                // 1px 边框转为 colorStrokeFocus2,再叠 1px 的 inset 阴影。
                this.focus_visible(move |mut s| {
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
            button = crate::tooltip::TooltipExt::tooltip_text(button, text);
        }

        // 每一帧按当前过渡进度计算三段色插值。
        let background = lerp3(bg_states, value);
        let border_color = lerp3(border_states, value);
        let text_color = lerp3(fg_states, value);

        {
            let s = button.style();
            s.background = Some(background.hsla().into());
            s.border_widths = border_refinement(colors.border_width);
            // SplitButton 的菜单段去掉左边框,分隔线由下面单独绘制。
            if split_menu {
                s.border_widths.left = Some(px(0.0).into());
            }
            s.border_color = Some(border_color.hsla());
            s.corner_radii = corners_refinement(radius);
            // SplitButton:主按钮去右圆角,菜单段去左圆角。
            match split {
                SplitPart::Primary => {
                    s.corner_radii.top_right = Some(px(0.0).into());
                    s.corner_radii.bottom_right = Some(px(0.0).into());
                }
                SplitPart::Menu => {
                    s.corner_radii.top_left = Some(px(0.0).into());
                    s.corner_radii.bottom_left = Some(px(0.0).into());
                }
                SplitPart::None => {}
            }
            let (pt, pr, pb, pl) = padding_edges;
            s.padding.top = Some(px(pt).into());
            s.padding.right = Some(px(pr).into());
            s.padding.bottom = Some(px(pb).into());
            s.padding.left = Some(px(pl).into());
            if !compound {
                s.size.height = Some(px(size.height()).into());
            }
            s.min_size.width = Some(px(min_width).into());
            if let Some(max) = max_width {
                s.max_size.width = Some(px(max).into());
            }
            // isAccessible + primary 的选中态有一圈 1px 反色内描边。
            if self.checked && self.accessible_checked && self.appearance == Appearance::Primary {
                s.box_shadow = Some(vec![gpui::BoxShadow {
                    color: theme.colors.neutral_foreground_on_brand.hsla(),
                    offset: gpui::point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(1.0),
                    inset: true,
                }]);
            }
        }

        if split_menu {
            let divider = if self.appearance == Appearance::Primary {
                theme.colors.neutral_foreground_on_brand
            } else if matches!(self.appearance, Appearance::Secondary | Appearance::Outline) {
                theme.colors.neutral_stroke_1
            } else {
                Color::TRANSPARENT
            };
            button = button.child(div().absolute().style_with(move |s| {
                s.inset.left = Some(px(0.0).into());
                s.inset.top = Some(px(0.0).into());
                s.inset.bottom = Some(px(0.0).into());
                s.size.width = Some(px(1.0).into());
                s.background = Some(divider.hsla().into());
            }));
        }

        // 文字色与背景同步插值,避免背景在渐变而文字瞬间跳色。
        let mut content = div()
            .flex()
            .flex_row()
            .items_center()
            .style_with(move |s| s.text.color = Some(text_color.hsla()));
        if let Some(icon) = before_icon {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .line_height(gpui::relative(1.0))
                    .style_with(move |s| {
                        s.size.width = Some(px(icon_size).into());
                        s.size.height = Some(px(icon_size).into());
                        if has_label {
                            s.margin.right = Some(px(icon_gap).into());
                        }
                    })
                    .child(icon),
            );
        }
        if has_label {
            let label_el = div()
                .font_family(family)
                .text_size(text_size)
                .line_height(line_height)
                .font_weight(weight)
                .child(label);
            if let Some(secondary) = secondary {
                // CompoundButton:主文字 + 第二行说明,整体左对齐。
                let sec_size = if size == ControlSize::Large { 14.0 } else { 12.0 };
                let sec_color = lerp3(sec_states, value);
                content = content.child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(label_el)
                        .child(
                            div()
                                .font_family(family)
                                .text_size(px(sec_size))
                                .line_height(px(sec_size))
                                .font_weight(FontWeight::from(400.0))
                                .text_color(sec_color.hsla())
                                .child(secondary),
                        ),
                );
            } else {
                content = content.child(label_el);
            }
        }
        if menu_icon {
            let chev = if size == ControlSize::Large { 16.0 } else { 12.0 };
            let margin_left = if has_label { 4.0 } else { 0.0 };
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .line_height(gpui::relative(1.0))
                    .text_size(px(chev))
                    .style_with(move |s| {
                        s.size.width = Some(px(chev).into());
                        s.size.height = Some(px(chev).into());
                        s.margin.left = Some(px(margin_left).into());
                    })
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(chev)
                            .color(text_color),
                    ),
            );
        }
        if let Some(icon) = after_icon {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .line_height(gpui::relative(1.0))
                    .style_with(move |s| {
                        s.size.width = Some(px(icon_size).into());
                        s.size.height = Some(px(icon_size).into());
                        if has_label {
                            s.margin.left = Some(px(icon_gap).into());
                        }
                    })
                    .child(icon),
            );
        }
        button.child(content)
    }
}


// ---------------------------------------------------------------------------
// 按钮家族:wrapper 复用 Button 的绘制与交互
// ---------------------------------------------------------------------------

/// 切换按钮。`checked` 时使用 Fluent 的 selected 配色。
#[derive(IntoElement)]
pub struct ToggleButton {
    button: Button,
}

impl ToggleButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            button: Button::new(id),
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.aria_label(label);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.button = self.button.appearance(appearance);
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        self.button = self.button.color(color);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.button = self.button.shape(shape);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.button = self.button.size(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.button = self.button.disabled_focusable(disabled_focusable);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.button = self.button.icon_position(position);
        self
    }

    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip_text(tooltip);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }

    /// `checked`:选中态。
    pub fn checked(mut self, checked: bool) -> Self {
        self.button.checked = checked;
        self
    }

    /// `isAccessible`:选中态改用品牌填充,与普通按钮有足够对比度。
    pub fn is_accessible(mut self, accessible: bool) -> Self {
        self.button.accessible_checked = accessible;
        self
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.button
    }
}

/// 双行按钮:主文字 + 第二行说明。
#[derive(IntoElement)]
pub struct CompoundButton {
    button: Button,
}

impl CompoundButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            button: Button::new(id),
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.aria_label(label);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    /// `secondaryContent`:第二行说明。
    pub fn secondary_content(mut self, text: impl Into<SharedString>) -> Self {
        self.button.secondary_content = Some(text.into());
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.button = self.button.appearance(appearance);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.button = self.button.shape(shape);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.button = self.button.size(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.button = self.button.disabled_focusable(disabled_focusable);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.button = self.button.icon_position(position);
        self
    }

    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip_text(tooltip);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }
}

impl RenderOnce for CompoundButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.button
    }
}

/// 菜单按钮:文字/图标后跟一个小的下拉箭头;展开时用 selected 配色。
#[derive(IntoElement)]
pub struct MenuButton {
    button: Button,
}

impl MenuButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let mut button = Button::new(id);
        button.menu_icon = true;
        button.icon_position = IconPosition::Before;
        Self { button }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.aria_label(label);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.button = self.button.appearance(appearance);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.button = self.button.shape(shape);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.button = self.button.size(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.button = self.button.disabled_focusable(disabled_focusable);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn tooltip_text(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip_text(tooltip);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }

    /// 菜单是否展开(展开时用 selected 配色)。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.button.checked = expanded;
        self
    }
}

impl RenderOnce for MenuButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.button
    }
}

/// 主操作 + 菜单的组合按钮。
#[derive(IntoElement)]
pub struct SplitButton {
    primary: Button,
    menu: Button,
}

impl SplitButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id: ElementId = id.into();
        let menu_id = ElementId::NamedChild(
            std::sync::Arc::new(id.clone()),
            "menu".into(),
        );
        let mut primary = Button::new(id);
        primary.split = SplitPart::Primary;
        let mut menu = Button::new(menu_id);
        menu.menu_icon = true;
        menu.split = SplitPart::Menu;
        menu.icon_position = IconPosition::Before;
        Self { primary, menu }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.primary = self.primary.label(label);
        self
    }

    /// 主按钮的无障碍名称。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.primary = self.primary.aria_label(label);
        self
    }

    /// 菜单按钮的无障碍名称。
    pub fn menu_aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.menu = self.menu.aria_label(label);
        self
    }

    pub fn appearance(mut self, appearance: Appearance) -> Self {
        self.primary = self.primary.appearance(appearance);
        self.menu = self.menu.appearance(appearance);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.primary = self.primary.shape(shape);
        self.menu = self.menu.shape(shape);
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.primary = self.primary.size(size);
        self.menu = self.menu.size(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.primary = self.primary.disabled(disabled);
        self.menu = self.menu.disabled(disabled);
        self
    }

    pub fn disabled_focusable(mut self, disabled_focusable: bool) -> Self {
        self.primary = self.primary.disabled_focusable(disabled_focusable);
        self.menu = self.menu.disabled_focusable(disabled_focusable);
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.primary = self.primary.icon(icon);
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.primary = self.primary.icon_position(position);
        self
    }

    /// 主操作的点击回调。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.primary = self.primary.on_click(handler);
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        self.primary = self.primary.color(color);
        self.menu = self.menu.color(color);
        self
    }

    /// 品牌实心 SplitButton(appearance primary + color brand)。
    pub fn primary(self) -> Self {
        self.appearance(Appearance::Primary)
            .color(ButtonColor::Brand)
    }

    /// 菜单按钮的点击回调(通常用来开 Popover)。
    pub fn on_menu_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = self.menu.on_click(handler);
        self
    }
}

impl RenderOnce for SplitButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().flex().flex_row().child(self.primary).child(self.menu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_base::init;
    use gpui::{
        AnyWindowHandle, AppContext as _, InputEvent as _, Modifiers, MouseButton, MouseDownEvent,
        MouseUpEvent,
        Render, TestAppContext, Window, point,
    };
    use std::time::Duration;

    struct Harness;

    impl Render for Harness {
        fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().flex().flex_col().size(px(300.0)).child(
                Button::new("b").label("B").subtle(),
            )
        }
    }

    fn pull_to_button(
        move_mouse: &impl Fn(&mut TestAppContext, gpui::Point<gpui::Pixels>),
        cx: &mut TestAppContext,
    ) {
        move_mouse(cx, point(px(20.0), px(16.0)));
    }

    #[gpui::test]
    fn hover_transition_animates_without_flicker(cx: &mut TestAppContext) {
        cx.update(init);
        let window = AnyWindowHandle::from(cx.add_window(|_, _| Harness));

        let move_mouse = |cx: &mut TestAppContext, position| {
            cx.update_window(window, |_, window, cx| {
                window.simulate_mouse_move(position, cx)
            })
            .unwrap();
        };
        let pump = |cx: &mut TestAppContext| {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update_window(window, |_, window, cx| {
                window.simulate_next_frame(cx);
            })
            .unwrap();
            cx.run_until_parked();
        };

        cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx))
            .unwrap();

        // 先确认 click 能命中按钮的 down 监听
        DOWN_LOG.lock().unwrap().clear();
        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(
                MouseDownEvent {
                    position: point(px(20.0), px(16.0)),
                    modifiers: Modifiers::default(),
                    button: MouseButton::Left,
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        assert_eq!(
            DOWN_LOG.lock().unwrap().len(),
            1,
            "click did not hit button (window/harness hit-test broken)"
        );
        // 补发抬起,否则 pressed 会一直为 true
        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(
                MouseUpEvent {
                    position: point(px(20.0), px(16.0)),
                    modifiers: Modifiers::default(),
                    button: MouseButton::Left,
                    click_count: 1,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        for _ in 0..8 {
            pump(cx);
        }

        // 先移到空白处,让按钮回到 base 态
        move_mouse(cx, point(px(250.0), px(250.0)));
        for _ in 0..8 {
            pump(cx);
        }

        ANIM_LOG.lock().unwrap().clear();
        HOVER_LOG.lock().unwrap().clear();
        pull_to_button(&move_mouse, cx);
        for _ in 0..8 {
            pump(cx);
        }

        let enter_samples: Vec<f32> = ANIM_LOG.lock().unwrap().clone();
        let hover_events: Vec<bool> = HOVER_LOG.lock().unwrap().clone();
        assert_eq!(
            hover_events,
            vec![true],
            "hover enter should fire once, got {hover_events:?}"
        );
        assert!(
            enter_samples.first().is_some_and(|t| *t < 0.15),
            "hover enter should ease in slowly (no first-frame jump), got {enter_samples:?}"
        );
        assert!(
            enter_samples.iter().any(|t| *t > 0.01 && *t < 0.99),
            "hover enter should animate through intermediate values, got {enter_samples:?}"
        );
        assert!(
            enter_samples.last().is_some_and(|t| (*t - 1.0).abs() < 0.01),
            "hover enter should settle at 1, got {enter_samples:?}"
        );

        ANIM_LOG.lock().unwrap().clear();
        HOVER_LOG.lock().unwrap().clear();
        move_mouse(cx, point(px(250.0), px(250.0)));
        for _ in 0..8 {
            pump(cx);
        }

        let leave_samples: Vec<f32> = ANIM_LOG.lock().unwrap().clone();
        let leave_events: Vec<bool> = HOVER_LOG.lock().unwrap().clone();
        assert_eq!(
            leave_events,
            vec![false],
            "hover leave should fire once, got {leave_events:?}"
        );
        assert!(
            leave_samples.iter().any(|t| *t > 0.01 && *t < 0.99),
            "hover leave should animate through intermediate values, got {leave_samples:?}"
        );
        assert!(
            leave_samples.last().is_some_and(|t| t.abs() < 0.01),
            "hover leave should settle at 0, got {leave_samples:?}"
        );

        // press: hover 1 → pressed 2 也要经过中间值
        move_mouse(cx, point(px(20.0), px(16.0)));
        for _ in 0..8 {
            pump(cx);
        }
        ANIM_LOG.lock().unwrap().clear();
        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(
                MouseDownEvent {
                    position: point(px(20.0), px(16.0)),
                    modifiers: Modifiers::default(),
                    button: MouseButton::Left,
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        for _ in 0..8 {
            pump(cx);
        }
        let press_samples: Vec<f32> = ANIM_LOG.lock().unwrap().clone();
        assert!(
            press_samples.iter().any(|t| *t > 1.01 && *t < 1.99),
            "press should animate hover→pressed, got {press_samples:?}"
        );
    }
}
