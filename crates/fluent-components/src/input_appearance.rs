//! 输入类控件共享的 `appearance`。
//!
//! Fluent 的 Input / Textarea / SpinButton 共用同一套外观语义:
//!
//! - `outline`(默认):浅底 + 四边 1px 描边,底边用更深的 accessible 色;
//! - `underline`:透明底、无圆角、只有底边;
//! - `filled-darker`:`NeutralBackground3` 底、描边透明;
//! - `filled-lighter`:`NeutralBackground1` 底、描边透明。
//!
//! 聚焦时所有外观都是底边 2px `CompoundBrandStroke`;invalid 未聚焦时描边
//! (underline 外观是底边)转 `colorPaletteRedBorder2`;禁用时底透明、描边转灰。

use fluent_tokens::{Color, Radius, Theme};

/// 输入框外观。对应 Fluent 的 `appearance`。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum InputAppearance {
    #[default]
    Outline,
    Underline,
    FilledDarker,
    FilledLighter,
}

impl InputAppearance {
    pub const fn is_filled(self) -> bool {
        matches!(
            self,
            InputAppearance::FilledDarker | InputAppearance::FilledLighter
        )
    }
}

/// 计算好的外框参数。
pub(crate) struct InputFrame {
    pub bg: Color,
    pub border: Color,
    pub border_width: f32,
    pub radius: f32,
    /// 未聚焦时的 1px 底边(underline/outline 外观);`filled-*` 为 None。
    /// 聚焦后的 2px 品牌强调条是独立动画层,不在这里。
    pub base_underline: Option<(Color, f32)>,
}

pub(crate) fn frame(
    theme: &Theme,
    appearance: InputAppearance,
    disabled: bool,
    invalid: bool,
    focused: bool,
) -> InputFrame {
    let c = &theme.colors;
    let radius = if appearance == InputAppearance::Underline {
        0.0
    } else {
        theme.radius(Radius::Medium)
    };

    if disabled {
        return InputFrame {
            // Fluent 的禁用输入框底色是透明的。
            bg: Color::TRANSPARENT,
            border: c.neutral_stroke_disabled,
            // underline 外观只画底边;其余外观四边 1px。
            border_width: if appearance == InputAppearance::Underline {
                0.0
            } else {
                1.0
            },
            radius,
            // filled-* 禁用时没有底边线条。
            base_underline: if appearance.is_filled() {
                None
            } else {
                Some((c.neutral_stroke_disabled, 1.0))
            },
        };
    }

    let (bg, base_border, border_width) = match appearance {
        InputAppearance::Outline => (c.neutral_background_1, c.neutral_stroke_1, 1.0),
        InputAppearance::Underline => (Color::TRANSPARENT, Color::TRANSPARENT, 0.0),
        InputAppearance::FilledDarker => (c.neutral_background_3, Color::TRANSPARENT, 1.0),
        InputAppearance::FilledLighter => (c.neutral_background_1, Color::TRANSPARENT, 1.0),
    };

    // invalid 且未聚焦:四边(underline 是底边)转红。
    let border = if invalid && !focused {
        c.danger_border_2
    } else {
        base_border
    };

    // 静态底边:filled-* 没有;outline/underline 未聚焦时 1px accessible,
    // invalid 时转红。聚焦的 2px 品牌条由组件用 spring 叠在上面。
    let base_underline = if appearance.is_filled() {
        None
    } else if invalid {
        Some((c.danger_border_2, 1.0))
    } else {
        Some((c.neutral_stroke_accessible, 1.0))
    };

    InputFrame {
        bg,
        border,
        border_width,
        radius,
        base_underline,
    }
}

/// outline 外观 hover 时的四边描边色。
pub(crate) fn hover_border(
    theme: &Theme,
    appearance: InputAppearance,
    disabled: bool,
    invalid: bool,
    focused: bool,
) -> Option<Color> {
    if disabled || invalid || focused || appearance != InputAppearance::Outline {
        return None;
    }
    Some(theme.colors.neutral_stroke_1_hover)
}

/// outline / underline 外观 hover 时的底边色。
pub(crate) fn hover_underline(
    theme: &Theme,
    appearance: InputAppearance,
    disabled: bool,
    invalid: bool,
    focused: bool,
) -> Option<Color> {
    if disabled || invalid || focused || appearance.is_filled() {
        return None;
    }
    Some(theme.colors.neutral_stroke_accessible_hover)
}
