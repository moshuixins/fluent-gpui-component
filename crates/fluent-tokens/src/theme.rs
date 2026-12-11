//! Alias 语义层与主题。
//!
//! 这一层是 Fluent 三层 token 的中间层:每个字段对应一个 Fluent alias token
//! (注释里标出原名),值由 global 层组合而成。组件只引用这里,不直接引用
//! `grey(n)` 或 `brand[n]` —— 换品牌、换明暗时组件不需要改动。
//!
//! 映射严格按照官方 `alias/lightColor.ts` 与 `alias/darkColor.ts`。

use crate::brand::{BrandRamp, BrandShade};
use crate::color::Color;
use crate::grey::grey;
use crate::palette::{CRANBERRY, GREEN, ORANGE, RED};
use crate::scales::Radius;

/// 明暗模式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
}

impl ColorScheme {
    pub const fn is_dark(self) -> bool {
        matches!(self, ColorScheme::Dark)
    }

    pub fn toggle(self) -> Self {
        match self {
            ColorScheme::Light => ColorScheme::Dark,
            ColorScheme::Dark => ColorScheme::Light,
        }
    }
}

/// 语义颜色。字段名是 Fluent 原名的 snake_case 形式。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SemanticColors {
    // ---- 前景 colorNeutralForeground* ----
    pub neutral_foreground_1: Color,
    pub neutral_foreground_2: Color,
    pub neutral_foreground_3: Color,
    pub neutral_foreground_3_hover: Color,
    pub neutral_foreground_3_pressed: Color,
    pub neutral_foreground_4: Color,
    pub neutral_foreground_disabled: Color,
    pub neutral_foreground_on_brand: Color,
    pub neutral_foreground_inverted: Color,
    /// 深浅主题都是 white:`colorNeutralForegroundStaticInverted`。
    pub neutral_foreground_static_inverted: Color,
    /// 深浅主题都是 grey14:`colorNeutralForeground1Static`。
    pub neutral_foreground_1_static: Color,
    // light 下 hover/pressed 都收深到 grey14;dark 下都提亮到白。
    pub neutral_foreground_1_hover: Color,
    pub neutral_foreground_1_pressed: Color,
    pub neutral_foreground_1_selected: Color,
    pub neutral_foreground_2_hover: Color,
    pub neutral_foreground_2_pressed: Color,
    pub neutral_foreground_2_selected: Color,
    pub neutral_foreground_2_brand_selected: Color,
    pub neutral_foreground_2_brand_hover: Color,
    pub neutral_foreground_2_brand_pressed: Color,
    pub neutral_foreground_2_link: Color,
    pub neutral_foreground_2_link_hover: Color,
    pub neutral_foreground_2_link_pressed: Color,
    pub neutral_foreground_inverted_link: Color,
    pub neutral_foreground_inverted_link_hover: Color,
    pub neutral_foreground_inverted_link_pressed: Color,

    // ---- 背景 colorNeutralBackground* ----
    pub neutral_background_1: Color,
    /// 对应 `colorNeutralBackground1Hover`。
    pub neutral_background_1_hover: Color,
    /// 对应 `colorNeutralBackground1Pressed`。
    pub neutral_background_1_pressed: Color,
    pub neutral_background_1_selected: Color,
    pub neutral_background_2: Color,
    pub neutral_background_3: Color,
    pub neutral_background_3_hover: Color,
    pub neutral_background_3_pressed: Color,
    pub neutral_background_4: Color,
    pub neutral_background_5: Color,
    pub neutral_background_6: Color,
    pub neutral_background_disabled: Color,
    pub neutral_background_inverted: Color,
    /// 深浅主题都是 grey20(`colorNeutralBackgroundStatic`),用于 inverted 浮层。
    pub neutral_background_static: Color,
    pub neutral_card_background: Color,
    pub background_overlay: Color,

    // ---- 骨架屏 colorNeutralStencil* ----
    pub neutral_stencil_1: Color,
    pub neutral_stencil_2: Color,
    pub neutral_stencil_1_alpha: Color,

    // ---- 描边 colorNeutralStroke* / colorStrokeFocus* ----
    pub neutral_stroke_1: Color,
    /// 对应 `colorNeutralStroke1Hover`。
    pub neutral_stroke_1_hover: Color,
    /// 对应 `colorNeutralStroke1Pressed`。
    pub neutral_stroke_1_pressed: Color,
    pub neutral_stroke_1_selected: Color,
    pub neutral_stroke_2: Color,
    pub neutral_stroke_3: Color,
    pub neutral_stroke_4: Color,
    pub neutral_stroke_accessible: Color,
    pub neutral_stroke_accessible_hover: Color,
    pub neutral_stroke_accessible_pressed: Color,
    pub neutral_stroke_disabled: Color,
    pub stroke_focus_1: Color,
    pub stroke_focus_2: Color,

    // ---- 品牌 colorBrand* ----
    pub brand_foreground_1: Color,
    pub brand_foreground_2: Color,
    pub brand_foreground_link: Color,
    pub brand_foreground_link_hover: Color,
    pub brand_foreground_link_pressed: Color,
    pub brand_foreground_inverted: Color,
    pub brand_foreground_inverted_hover: Color,
    pub brand_foreground_inverted_pressed: Color,
    pub brand_background: Color,
    pub brand_background_hover: Color,
    pub brand_background_pressed: Color,
    pub brand_background_selected: Color,
    pub brand_background_2: Color,
    pub brand_background_2_hover: Color,
    pub brand_background_2_pressed: Color,
    pub brand_stroke_1: Color,
    pub brand_stroke_2: Color,

    // ---- 选中态填充 colorCompoundBrand*
    // Checkbox / Switch / Radio 的选中态用的是 compound 系列,不是 colorBrandBackground:
    // 在 dark 下 compound 比 brandBackground 更亮(100/110/90 vs 70/80/40)。
    pub compound_brand_background: Color,
    pub compound_brand_background_hover: Color,
    pub compound_brand_background_pressed: Color,
    pub compound_brand_stroke: Color,
    pub compound_brand_stroke_hover: Color,
    pub compound_brand_stroke_pressed: Color,
    pub compound_brand_foreground_1: Color,
    pub compound_brand_foreground_1_hover: Color,
    pub compound_brand_foreground_1_pressed: Color,

    // ---- 轻背景 colorSubtleBackground* ----
    pub subtle_background: Color,
    pub subtle_background_hover: Color,
    pub subtle_background_pressed: Color,
    pub subtle_background_selected: Color,

    // ---- status ----
    pub danger_foreground: Color,
    pub danger_background: Color,
    /// 危险填充按钮的 hover 色(cranberry shade10)。
    pub danger_background_hover: Color,
    /// 危险填充按钮的 pressed 色(cranberry shade20)。
    pub danger_background_pressed: Color,
    /// 危险语义的浅底(MessageBar、徽标),cranberry tint60。
    pub danger_background_subtle: Color,
    pub danger_border: Color,
    /// colorPaletteRedBorder2:light 是 red.primary,dark 被官方覆盖为 red.tint30。
    pub danger_border_2: Color,
    pub success_foreground: Color,
    pub success_background: Color,
    /// 成功语义的浅底,green tint60。
    pub success_background_subtle: Color,
    pub success_border: Color,
    pub warning_foreground: Color,
    pub warning_background: Color,
    /// 警告语义的浅底,orange tint60。
    pub warning_background_subtle: Color,
    pub warning_border: Color,

    // ---- 阴影 colorNeutralShadow* ----
    pub shadow_ambient: Color,
    pub shadow_key: Color,
}

impl SemanticColors {
    /// Light 主题的语义色(官方 `alias/lightColor.ts`)。
    pub fn light(brand: BrandRamp) -> Self {
        let b = |s: BrandShade| brand.get(s);
        Self {
            neutral_foreground_1: grey(14),
            neutral_foreground_2: grey(26),
            neutral_foreground_3: grey(38),
            neutral_foreground_3_hover: grey(26),
            neutral_foreground_3_pressed: grey(26),
            neutral_foreground_4: grey(44),
            neutral_foreground_disabled: grey(74),
            neutral_foreground_on_brand: Color::WHITE,
            neutral_foreground_inverted: Color::WHITE,
            neutral_foreground_static_inverted: Color::WHITE,
            neutral_foreground_1_static: grey(14),
            neutral_foreground_1_hover: grey(14),
            neutral_foreground_1_pressed: grey(14),
            neutral_foreground_1_selected: grey(14),
            neutral_foreground_2_hover: grey(14),
            neutral_foreground_2_pressed: grey(14),
            neutral_foreground_2_selected: grey(14),
            neutral_foreground_2_brand_selected: b(BrandShade::S80),
            neutral_foreground_2_brand_hover: b(BrandShade::S80),
            neutral_foreground_2_brand_pressed: b(BrandShade::S70),
            neutral_foreground_2_link: grey(26),
            neutral_foreground_2_link_hover: grey(14),
            neutral_foreground_2_link_pressed: grey(14),
            neutral_foreground_inverted_link: Color::WHITE,
            neutral_foreground_inverted_link_hover: Color::WHITE,
            neutral_foreground_inverted_link_pressed: Color::WHITE,

            neutral_background_1: Color::WHITE,
            neutral_background_1_hover: grey(96),
            neutral_background_1_pressed: grey(88),
            neutral_background_1_selected: grey(92),
            neutral_background_2: grey(98),
            neutral_background_3: grey(96),
            neutral_background_3_hover: grey(92),
            neutral_background_3_pressed: grey(84),
            neutral_background_4: grey(94),
            neutral_background_5: grey(92),
            neutral_background_6: grey(90),
            neutral_background_disabled: grey(94),
            neutral_background_inverted: grey(16),
            neutral_background_static: grey(20),
            neutral_card_background: grey(98),
            background_overlay: Color::BLACK.alpha(0.4),
            neutral_stencil_1: grey(90),
            neutral_stencil_2: grey(98),
            neutral_stencil_1_alpha: Color::BLACK.alpha(0.1),

            neutral_stroke_1: grey(82),
            neutral_stroke_1_hover: grey(78),
            neutral_stroke_1_pressed: grey(70),
            neutral_stroke_1_selected: grey(74),
            neutral_stroke_2: grey(88),
            neutral_stroke_3: grey(94),
            neutral_stroke_4: grey(92),
            neutral_stroke_accessible: grey(38),
            neutral_stroke_accessible_hover: grey(34),
            neutral_stroke_accessible_pressed: grey(30),
            neutral_stroke_disabled: grey(88),
            stroke_focus_1: Color::WHITE,
            stroke_focus_2: Color::BLACK,

            brand_foreground_1: b(BrandShade::S80),
            brand_foreground_2: b(BrandShade::S70),
            brand_foreground_link: b(BrandShade::S70),
            brand_foreground_link_hover: b(BrandShade::S60),
            brand_foreground_link_pressed: b(BrandShade::S40),
            brand_foreground_inverted: b(BrandShade::S100),
            brand_foreground_inverted_hover: b(BrandShade::S110),
            brand_foreground_inverted_pressed: b(BrandShade::S100),
            brand_background: b(BrandShade::S80),
            brand_background_hover: b(BrandShade::S70),
            brand_background_pressed: b(BrandShade::S40),
            brand_background_selected: b(BrandShade::S60),
            brand_background_2: b(BrandShade::S160),
            brand_background_2_hover: b(BrandShade::S150),
            brand_background_2_pressed: b(BrandShade::S130),
            brand_stroke_1: b(BrandShade::S80),
            brand_stroke_2: b(BrandShade::S140),

            compound_brand_background: b(BrandShade::S80),
            compound_brand_background_hover: b(BrandShade::S70),
            compound_brand_background_pressed: b(BrandShade::S60),
            compound_brand_stroke: b(BrandShade::S80),
            compound_brand_stroke_hover: b(BrandShade::S70),
            compound_brand_stroke_pressed: b(BrandShade::S60),
            compound_brand_foreground_1: b(BrandShade::S80),
            compound_brand_foreground_1_hover: b(BrandShade::S70),
            compound_brand_foreground_1_pressed: b(BrandShade::S60),

            subtle_background: Color::TRANSPARENT,
            subtle_background_hover: grey(96),
            subtle_background_pressed: grey(88),
            subtle_background_selected: grey(92),

            danger_foreground: CRANBERRY.shade10,
            danger_background: CRANBERRY.primary,
            danger_background_hover: CRANBERRY.shade10,
            danger_background_pressed: CRANBERRY.shade20,
            danger_background_subtle: CRANBERRY.tint60,
            danger_border: CRANBERRY.tint40,
            danger_border_2: RED.primary,
            success_foreground: GREEN.shade10,
            success_background: GREEN.primary,
            success_background_subtle: GREEN.tint60,
            success_border: GREEN.tint40,
            warning_foreground: ORANGE.shade30,
            warning_background: ORANGE.primary,
            warning_background_subtle: ORANGE.tint60,
            warning_border: ORANGE.tint40,

            shadow_ambient: Color::BLACK.alpha(0.12),
            shadow_key: Color::BLACK.alpha(0.14),
        }
    }

    /// Dark 主题的语义色(官方 `alias/darkColor.ts`)。
    pub fn dark(brand: BrandRamp) -> Self {
        let b = |s: BrandShade| brand.get(s);
        Self {
            neutral_foreground_1: Color::WHITE,
            neutral_foreground_2: grey(84),
            neutral_foreground_3: grey(68),
            neutral_foreground_3_hover: grey(84),
            neutral_foreground_3_pressed: grey(84),
            neutral_foreground_4: grey(60),
            neutral_foreground_disabled: grey(36),
            neutral_foreground_on_brand: Color::WHITE,
            neutral_foreground_inverted: grey(14),
            neutral_foreground_static_inverted: Color::WHITE,
            neutral_foreground_1_static: grey(14),
            neutral_foreground_1_hover: Color::WHITE,
            neutral_foreground_1_pressed: Color::WHITE,
            neutral_foreground_1_selected: Color::WHITE,
            neutral_foreground_2_hover: Color::WHITE,
            neutral_foreground_2_pressed: Color::WHITE,
            neutral_foreground_2_selected: Color::WHITE,
            neutral_foreground_2_brand_selected: b(BrandShade::S100),
            neutral_foreground_2_brand_hover: b(BrandShade::S100),
            neutral_foreground_2_brand_pressed: b(BrandShade::S90),
            neutral_foreground_2_link: grey(84),
            neutral_foreground_2_link_hover: Color::WHITE,
            neutral_foreground_2_link_pressed: Color::WHITE,
            neutral_foreground_inverted_link: Color::WHITE,
            neutral_foreground_inverted_link_hover: Color::WHITE,
            neutral_foreground_inverted_link_pressed: Color::WHITE,

            neutral_background_1: grey(16),
            neutral_background_1_hover: grey(24),
            neutral_background_1_pressed: grey(12),
            neutral_background_1_selected: grey(22),
            neutral_background_2: grey(12),
            neutral_background_3: grey(8),
            neutral_background_3_hover: grey(16),
            neutral_background_3_pressed: grey(4),
            neutral_background_4: grey(4),
            neutral_background_5: Color::BLACK,
            neutral_background_6: grey(20),
            neutral_background_disabled: grey(8),
            neutral_background_inverted: Color::WHITE,
            neutral_background_static: grey(20),
            neutral_card_background: grey(20),
            background_overlay: Color::BLACK.alpha(0.5),
            neutral_stencil_1: grey(34),
            neutral_stencil_2: grey(20),
            neutral_stencil_1_alpha: Color::WHITE.alpha(0.1),

            neutral_stroke_1: grey(40),
            neutral_stroke_1_hover: grey(46),
            neutral_stroke_1_pressed: grey(42),
            neutral_stroke_1_selected: grey(44),
            neutral_stroke_2: grey(32),
            neutral_stroke_3: grey(24),
            neutral_stroke_4: grey(24),
            neutral_stroke_accessible: grey(68),
            neutral_stroke_accessible_hover: grey(74),
            neutral_stroke_accessible_pressed: grey(70),
            neutral_stroke_disabled: grey(26),
            stroke_focus_1: Color::BLACK,
            stroke_focus_2: Color::WHITE,

            brand_foreground_1: b(BrandShade::S100),
            brand_foreground_2: b(BrandShade::S110),
            brand_foreground_link: b(BrandShade::S100),
            brand_foreground_link_hover: b(BrandShade::S110),
            brand_foreground_link_pressed: b(BrandShade::S90),
            brand_foreground_inverted: b(BrandShade::S80),
            brand_foreground_inverted_hover: b(BrandShade::S70),
            brand_foreground_inverted_pressed: b(BrandShade::S60),
            brand_background: b(BrandShade::S70),
            brand_background_hover: b(BrandShade::S80),
            brand_background_pressed: b(BrandShade::S40),
            brand_background_selected: b(BrandShade::S60),
            brand_background_2: b(BrandShade::S20),
            brand_background_2_hover: b(BrandShade::S40),
            brand_background_2_pressed: b(BrandShade::S10),
            brand_stroke_1: b(BrandShade::S100),
            brand_stroke_2: b(BrandShade::S50),

            compound_brand_background: b(BrandShade::S100),
            compound_brand_background_hover: b(BrandShade::S110),
            compound_brand_background_pressed: b(BrandShade::S90),
            compound_brand_stroke: b(BrandShade::S100),
            compound_brand_stroke_hover: b(BrandShade::S110),
            compound_brand_stroke_pressed: b(BrandShade::S90),
            compound_brand_foreground_1: b(BrandShade::S100),
            compound_brand_foreground_1_hover: b(BrandShade::S110),
            compound_brand_foreground_1_pressed: b(BrandShade::S90),

            subtle_background: Color::TRANSPARENT,
            subtle_background_hover: grey(22),
            subtle_background_pressed: grey(18),
            subtle_background_selected: grey(20),

            // shared 色不随明暗翻转:Fluent 的 palette token 在 dark 下仍用
            // tint60 背景 + shade10 前景,保证 badge/message 的可读对比。
            danger_foreground: CRANBERRY.shade10,
            danger_background: CRANBERRY.primary,
            danger_background_hover: CRANBERRY.shade10,
            danger_background_pressed: CRANBERRY.shade20,
            danger_background_subtle: CRANBERRY.tint60,
            danger_border: CRANBERRY.tint40,
            danger_border_2: RED.tint30,
            success_foreground: GREEN.shade10,
            success_background: GREEN.primary,
            success_background_subtle: GREEN.tint60,
            success_border: GREEN.tint40,
            warning_foreground: ORANGE.shade30,
            warning_background: ORANGE.primary,
            warning_background_subtle: ORANGE.tint60,
            warning_border: ORANGE.tint40,

            shadow_ambient: Color::BLACK.alpha(0.24),
            shadow_key: Color::BLACK.alpha(0.28),
        }
    }
}

/// 完整主题:明暗模式 + 品牌 + 语义色 + 排版与形状参数。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub scheme: ColorScheme,
    pub brand: BrandRamp,
    pub colors: SemanticColors,
    /// 正文字体族。Windows 11 推荐 `Segoe UI Variable Text`。
    pub font_family: &'static str,
    /// 等宽字体族。
    pub mono_family: &'static str,
    /// 圆角缩放系数。设为 `0.0` 时整个界面变为方角。
    pub radius_scale: f32,
    /// 控件基准高度(Medium)。
    pub control_height: f32,
}

impl Theme {
    pub fn light() -> Self {
        Self::with_brand(ColorScheme::Light, BrandRamp::WEB)
    }

    pub fn dark() -> Self {
        Self::with_brand(ColorScheme::Dark, BrandRamp::WEB)
    }

    pub fn with_brand(scheme: ColorScheme, brand: BrandRamp) -> Self {
        Self {
            scheme,
            brand,
            colors: Self::colors_for(scheme, brand),
            font_family: crate::typography::family::BASE,
            mono_family: crate::typography::family::MONOSPACE,
            radius_scale: 1.0,
            control_height: 32.0,
        }
    }

    fn colors_for(scheme: ColorScheme, brand: BrandRamp) -> SemanticColors {
        match scheme {
            ColorScheme::Light => SemanticColors::light(brand),
            ColorScheme::Dark => SemanticColors::dark(brand),
        }
    }

    /// 换品牌并重建语义色。
    pub fn set_brand(&mut self, brand: BrandRamp) {
        self.brand = brand;
        self.colors = Self::colors_for(self.scheme, brand);
    }

    /// 切换明暗并重建语义色。
    pub fn set_scheme(&mut self, scheme: ColorScheme) {
        self.scheme = scheme;
        self.colors = Self::colors_for(scheme, self.brand);
    }

    pub fn is_dark(&self) -> bool {
        self.scheme.is_dark()
    }

    /// 按主题缩放后的圆角像素值。组件必须通过这里取圆角。
    pub fn radius(&self, radius: Radius) -> f32 {
        radius.px() * self.radius_scale
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_matches_official_aliases() {
        let t = Theme::light();
        let c = t.colors;
        assert_eq!(c.neutral_foreground_1.to_hex(), "#242424"); // grey[14]
        assert_eq!(c.neutral_foreground_2.to_hex(), "#424242"); // grey[26]
        assert_eq!(c.neutral_foreground_3.to_hex(), "#616161"); // grey[38]
        assert_eq!(c.neutral_background_1.to_hex(), "#ffffff");
        assert_eq!(c.neutral_background_2.to_hex(), "#fafafa"); // grey[98]
        assert_eq!(c.neutral_background_3.to_hex(), "#f5f5f5"); // grey[96]
        assert_eq!(c.neutral_stroke_1.to_hex(), "#d1d1d1"); // grey[82]
        assert_eq!(c.neutral_stroke_2.to_hex(), "#e0e0e0"); // grey[88]
        assert_eq!(c.brand_background.to_hex(), "#0f6cbd"); // brand[80]
        assert_eq!(c.brand_background_hover.to_hex(), "#115ea3"); // brand[70]
        assert_eq!(c.brand_foreground_1.to_hex(), "#0f6cbd");
        assert_eq!(c.brand_background_2.to_hex(), "#ebf3fc"); // brand[160]
    }

    #[test]
    fn dark_matches_official_aliases() {
        let t = Theme::dark();
        let c = t.colors;
        assert_eq!(c.neutral_foreground_1.to_hex(), "#ffffff");
        assert_eq!(c.neutral_foreground_2.to_hex(), "#d6d6d6"); // grey[84]
        assert_eq!(c.neutral_background_1.to_hex(), "#292929"); // grey[16]
        assert_eq!(c.neutral_background_2.to_hex(), "#1f1f1f"); // grey[12]
        assert_eq!(c.neutral_stroke_1.to_hex(), "#666666"); // grey[40]
        assert_eq!(c.brand_background.to_hex(), "#115ea3"); // brand[70]
        assert_eq!(c.brand_foreground_1.to_hex(), "#479ef5"); // brand[100]
    }

    #[test]
    fn brand_swap_only_touches_brand_tokens() {
        let web = Theme::light();
        let mut teams = Theme::light();
        teams.set_brand(BrandRamp::TEAMS);

        // neutral 不受品牌影响。
        assert_eq!(web.colors.neutral_background_1, teams.colors.neutral_background_1);
        assert_eq!(web.colors.neutral_stroke_1, teams.colors.neutral_stroke_1);
        // brand 变了。
        assert_ne!(web.colors.brand_background, teams.colors.brand_background);
        assert_eq!(teams.colors.brand_background.to_hex(), "#5b5fc7"); // teams[80]
    }

    #[test]
    fn radius_scale_zero_squares_everything() {
        let mut t = Theme::light();
        t.radius_scale = 0.0;
        for r in Radius::ALL {
            assert_eq!(t.radius(r), 0.0);
        }
    }

    #[test]
    fn contrast_of_body_text_is_acceptable() {
        // 正文前景与 background1 的对比度应达到 WCAG AA 的 4.5:1。
        let luminance = |c: Color| {
            let f = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        };
        let ratio = |a: Color, b: Color| {
            let (la, lb) = (luminance(a), luminance(b));
            let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
            (hi + 0.05) / (lo + 0.05)
        };

        for theme in [Theme::light(), Theme::dark()] {
            let c = theme.colors;
            assert!(
                ratio(c.neutral_foreground_1, c.neutral_background_1) >= 4.5,
                "fg1/bg1 contrast too low in {:?}",
                theme.scheme
            );
            assert!(
                ratio(c.neutral_foreground_on_brand, c.brand_background) >= 4.5,
                "on-brand text contrast too low in {:?}",
                theme.scheme
            );
        }
    }
}
