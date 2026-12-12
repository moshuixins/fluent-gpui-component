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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Theme {
    pub scheme: ColorScheme,
    /// `Some` 表示 Windows forced-colors 等价的高对比主题。
    pub high_contrast: Option<HighContrast>,
    pub brand: BrandRamp,
    pub colors: SemanticColors,
    /// 正文字体族。Windows 11 推荐 `Segoe UI Variable Text`。
    #[cfg_attr(feature = "serde", serde(with = "static_str_serde"))]
    pub font_family: &'static str,
    /// 等宽字体族。
    #[cfg_attr(feature = "serde", serde(with = "static_str_serde"))]
    pub mono_family: &'static str,
    /// 数字/表格字体族（对应 Fluent `fontFamilyNumeric`）。
    #[cfg_attr(feature = "serde", serde(with = "static_str_serde"))]
    pub numeric_family: &'static str,
    /// 圆角缩放系数。设为 `0.0` 时整个界面变为方角。
    pub radius_scale: f32,
    /// 控件基准高度(Medium)。
    pub control_height: f32,
}

/// 高对比变体。对应 Windows forced-colors 的黑/白系统主题。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HighContrast {
    Black,
    White,
}

impl Theme {
    pub fn high_contrast(variant: HighContrast) -> Self {
        let scheme = match variant {
            HighContrast::Black => ColorScheme::Dark,
            HighContrast::White => ColorScheme::Light,
        };
        let mut theme = Self::with_brand(scheme, BrandRamp::WEB);
        theme.colors = SemanticColors::high_contrast(variant);
        theme.high_contrast = Some(variant);
        theme
    }

    pub fn is_high_contrast(&self) -> bool {
        self.high_contrast.is_some()
    }

    pub fn light() -> Self {
        Self::with_brand(ColorScheme::Light, BrandRamp::WEB)
    }

    pub fn dark() -> Self {
        Self::with_brand(ColorScheme::Dark, BrandRamp::WEB)
    }

    pub fn with_brand(scheme: ColorScheme, brand: BrandRamp) -> Self {
        Self {
            scheme,
            high_contrast: None,
            brand,
            colors: Self::colors_for(scheme, brand),
            font_family: crate::typography::family::BASE,
            mono_family: crate::typography::family::MONOSPACE,
            numeric_family: crate::typography::family::NUMERIC,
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

    /// 换品牌并重建语义色。高对比主题下品牌不参与配色，保留系统色。
    pub fn set_brand(&mut self, brand: BrandRamp) {
        self.brand = brand;
        self.colors = match self.high_contrast {
            Some(variant) => SemanticColors::high_contrast(variant),
            None => Self::colors_for(self.scheme, brand),
        };
    }

    /// 切换明暗并重建语义色。显式切明暗会退出高对比主题。
    pub fn set_scheme(&mut self, scheme: ColorScheme) {
        self.scheme = scheme;
        self.high_contrast = None;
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


impl Theme {
    /// 指定品牌创建浅色主题（对应 Fluent `createLightTheme`）。
    pub fn create_light_theme(brand: BrandRamp) -> Self {
        Self::with_brand(ColorScheme::Light, brand)
    }

    /// 指定品牌创建深色主题（对应 Fluent `createDarkTheme`）。
    pub fn create_dark_theme(brand: BrandRamp) -> Self {
        Self::with_brand(ColorScheme::Dark, brand)
    }

    /// Fluent Web 品牌浅色主题。
    pub fn web_light_theme() -> Self {
        Self::create_light_theme(BrandRamp::WEB)
    }

    /// Fluent Web 品牌深色主题。
    pub fn web_dark_theme() -> Self {
        Self::create_dark_theme(BrandRamp::WEB)
    }

    /// Fluent Teams 品牌浅色主题。
    pub fn teams_light_theme() -> Self {
        Self::create_light_theme(BrandRamp::TEAMS)
    }

    /// Fluent Teams 品牌深色主题。
    pub fn teams_dark_theme() -> Self {
        Self::create_dark_theme(BrandRamp::TEAMS)
    }

    /// 就地修改主题，便于链式定制。
    pub fn customize(mut self, update: impl FnOnce(&mut Self)) -> Self {
        update(&mut self);
        self
    }

    /// 覆盖字体族。
    pub fn with_font_family(mut self, family: &'static str) -> Self {
        self.font_family = family;
        self
    }

    /// 覆盖等宽字体族。
    pub fn with_mono_family(mut self, family: &'static str) -> Self {
        self.mono_family = family;
        self
    }

    /// 覆盖数字字体族。
    pub fn with_numeric_family(mut self, family: &'static str) -> Self {
        self.numeric_family = family;
        self
    }

    /// 覆盖圆角缩放。
    pub fn with_radius_scale(mut self, scale: f32) -> Self {
        self.radius_scale = scale;
        self
    }

    /// 覆盖控件基准高度。
    pub fn with_control_height(mut self, height: f32) -> Self {
        self.control_height = height;
        self
    }

    /// 应用一组部分覆盖（ThemeProvider `theme` 的等价物）。
    pub fn apply_overrides(&mut self, overrides: &ThemeOverrides) {
        if let Some(scheme) = overrides.scheme {
            self.set_scheme(scheme);
        }
        if let Some(brand) = overrides.brand {
            self.set_brand(brand);
        }
        overrides.colors.apply_to(&mut self.colors);
        if let Some(family) = overrides.font_family {
            self.font_family = family;
        }
        if let Some(family) = overrides.mono_family {
            self.mono_family = family;
        }
        if let Some(family) = overrides.numeric_family {
            self.numeric_family = family;
        }
        if let Some(scale) = overrides.radius_scale {
            self.radius_scale = scale;
        }
        if let Some(height) = overrides.control_height {
            self.control_height = height;
        }
    }

    /// 返回应用部分覆盖后的主题。
    pub fn with_overrides(mut self, overrides: &ThemeOverrides) -> Self {
        self.apply_overrides(overrides);
        self
    }
}

/// 部分主题覆盖。只改提供的 token，其余沿用基础主题。
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ThemeOverrides {
    pub scheme: Option<ColorScheme>,
    pub brand: Option<BrandRamp>,
    pub colors: ColorOverrides,
    #[cfg_attr(feature = "serde", serde(default, with = "static_str_serde_option"))]
    pub font_family: Option<&'static str>,
    #[cfg_attr(feature = "serde", serde(default, with = "static_str_serde_option"))]
    pub mono_family: Option<&'static str>,
    #[cfg_attr(feature = "serde", serde(default, with = "static_str_serde_option"))]
    pub numeric_family: Option<&'static str>,
    pub radius_scale: Option<f32>,
    pub control_height: Option<f32>,
}

macro_rules! color_overrides {
    ($($field:ident),* $(,)?) => {
        /// 语义色部分覆盖；未设置的字段保持基础主题的值。
        #[derive(Clone, Copy, Default, Debug, PartialEq)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub struct ColorOverrides {
            $(pub $field: Option<Color>,)*
        }

        impl ColorOverrides {
            pub fn is_empty(&self) -> bool {
                true $(&& self.$field.is_none())*
            }

            pub fn apply_to(&self, colors: &mut SemanticColors) {
                $(if let Some(color) = self.$field { colors.$field = color; })*
            }
        }
    };
}

color_overrides! {
    neutral_foreground_1, neutral_foreground_2, neutral_foreground_3, neutral_foreground_3_hover, neutral_foreground_3_pressed,
    neutral_foreground_4, neutral_foreground_disabled, neutral_foreground_on_brand, neutral_foreground_inverted, neutral_foreground_static_inverted,
    neutral_foreground_1_static, neutral_foreground_1_hover, neutral_foreground_1_pressed, neutral_foreground_1_selected, neutral_foreground_2_hover,
    neutral_foreground_2_pressed, neutral_foreground_2_selected, neutral_foreground_2_brand_selected, neutral_foreground_2_brand_hover, neutral_foreground_2_brand_pressed,
    neutral_foreground_2_link, neutral_foreground_2_link_hover, neutral_foreground_2_link_pressed, neutral_foreground_inverted_link, neutral_foreground_inverted_link_hover,
    neutral_foreground_inverted_link_pressed, neutral_background_1, neutral_background_1_hover, neutral_background_1_pressed, neutral_background_1_selected,
    neutral_background_2, neutral_background_3, neutral_background_3_hover, neutral_background_3_pressed, neutral_background_4,
    neutral_background_5, neutral_background_6, neutral_background_disabled, neutral_background_inverted, neutral_background_static,
    neutral_card_background, background_overlay, neutral_stencil_1, neutral_stencil_2, neutral_stencil_1_alpha,
    neutral_stroke_1, neutral_stroke_1_hover, neutral_stroke_1_pressed, neutral_stroke_1_selected, neutral_stroke_2,
    neutral_stroke_3, neutral_stroke_4, neutral_stroke_accessible, neutral_stroke_accessible_hover, neutral_stroke_accessible_pressed,
    neutral_stroke_disabled, stroke_focus_1, stroke_focus_2, brand_foreground_1, brand_foreground_2,
    brand_foreground_link, brand_foreground_link_hover, brand_foreground_link_pressed, brand_foreground_inverted, brand_foreground_inverted_hover,
    brand_foreground_inverted_pressed, brand_background, brand_background_hover, brand_background_pressed, brand_background_selected,
    brand_background_2, brand_background_2_hover, brand_background_2_pressed, brand_stroke_1, brand_stroke_2,
    compound_brand_background, compound_brand_background_hover, compound_brand_background_pressed, compound_brand_stroke, compound_brand_stroke_hover,
    compound_brand_stroke_pressed, compound_brand_foreground_1, compound_brand_foreground_1_hover, compound_brand_foreground_1_pressed, subtle_background,
    subtle_background_hover, subtle_background_pressed, subtle_background_selected, danger_foreground, danger_background,
    danger_background_hover, danger_background_pressed, danger_background_subtle, danger_border, danger_border_2,
    success_foreground, success_background, success_background_subtle, success_border, warning_foreground,
    warning_background, warning_background_subtle, warning_border, shadow_ambient, shadow_key,
}

impl SemanticColors {
    /// 文本选区色。forced-colors 下用不透明 selected 系统色,避免半透明。
    pub fn text_selection(self, high_contrast: bool) -> Color {
        if high_contrast {
            self.neutral_background_1_selected
        } else {
            self.brand_background.alpha(0.35)
        }
    }

    /// forced-colors 等价调色板。只使用 canvas/text/accent/disabled 四类系统色,
    /// 阴影全部透明,边框与焦点环保证在纯黑/纯白背景上可见。
    pub fn high_contrast(variant: HighContrast) -> Self {
        let black = variant == HighContrast::Black;
        let canvas = if black {
            Color::BLACK
        } else {
            Color::WHITE
        };
        let text = if black {
            Color::WHITE
        } else {
            Color::BLACK
        };
        let gray = if black {
            Color::rgb(0x8a, 0x8a, 0x8a)
        } else {
            Color::rgb(0x76, 0x76, 0x76)
        };
        let on_brand = if black {
            Color::BLACK
        } else {
            Color::WHITE
        };
        let accent = if black {
            Color::rgb(0xff, 0xff, 0x00)
        } else {
            Color::rgb(0x00, 0x00, 0xff)
        };
        let hover = if black {
            Color::rgb(0x1f, 0x1f, 0x1f)
        } else {
            Color::rgb(0xe5, 0xe5, 0xe5)
        };
        let pressed = if black {
            Color::rgb(0x3a, 0x3a, 0x3a)
        } else {
            Color::rgb(0xcc, 0xcc, 0xcc)
        };
        let selected = if black {
            Color::rgb(0x33, 0x33, 0x33)
        } else {
            Color::rgb(0xcc, 0xcc, 0xcc)
        };
        let focus_inner = canvas;
        let primary = if black {
            Color::rgb(0xff, 0xff, 0x00)
        } else {
            Color::rgb(0x00, 0x00, 0xff)
        };
        let primary_hover = if black {
            Color::rgb(0xe6, 0xe6, 0x00)
        } else {
            Color::rgb(0x00, 0x00, 0xcc)
        };
        let primary_pressed = if black {
            Color::rgb(0xcc, 0xcc, 0x00)
        } else {
            Color::rgb(0x00, 0x00, 0x99)
        };
        let danger = if black {
            Color::rgb(0xff, 0x00, 0x00)
        } else {
            Color::rgb(0xc5, 0x0f, 0x1f)
        };
        let danger_fg = if black {
            Color::rgb(0xff, 0x80, 0x80)
        } else {
            Color::rgb(0xa8, 0x00, 0x00)
        };
        let success = if black {
            Color::rgb(0x00, 0xb3, 0x00)
        } else {
            Color::rgb(0x10, 0x7c, 0x10)
        };
        let success_fg = if black {
            Color::rgb(0x66, 0xff, 0x66)
        } else {
            Color::rgb(0x0b, 0x5a, 0x0b)
        };
        let warning = if black {
            Color::rgb(0xff, 0xff, 0x00)
        } else {
            Color::rgb(0x8a, 0x6d, 0x00)
        };
        let warning_fg = warning;
        let stencil = if black {
            Color::rgb(0x33, 0x33, 0x33)
        } else {
            Color::rgb(0xcc, 0xcc, 0xcc)
        };
        let overlay = canvas.alpha(0.8);

        Self {
            neutral_foreground_1: text,
            neutral_foreground_2: text,
            neutral_foreground_3: text,
            neutral_foreground_3_hover: text,
            neutral_foreground_3_pressed: text,
            neutral_foreground_4: text,
            neutral_foreground_disabled: gray,
            neutral_foreground_on_brand: on_brand,
            neutral_foreground_inverted: canvas,
            neutral_foreground_static_inverted: canvas,
            neutral_foreground_1_static: canvas,
            neutral_foreground_1_hover: text,
            neutral_foreground_1_pressed: text,
            neutral_foreground_1_selected: text,
            neutral_foreground_2_hover: text,
            neutral_foreground_2_pressed: text,
            neutral_foreground_2_selected: text,
            neutral_foreground_2_brand_selected: accent,
            neutral_foreground_2_brand_hover: accent,
            neutral_foreground_2_brand_pressed: accent,
            neutral_foreground_2_link: accent,
            neutral_foreground_2_link_hover: accent,
            neutral_foreground_2_link_pressed: accent,
            neutral_foreground_inverted_link: accent,
            neutral_foreground_inverted_link_hover: accent,
            neutral_foreground_inverted_link_pressed: accent,

            neutral_background_1: canvas,
            neutral_background_1_hover: hover,
            neutral_background_1_pressed: pressed,
            neutral_background_1_selected: selected,
            neutral_background_2: canvas,
            neutral_background_3: canvas,
            neutral_background_3_hover: hover,
            neutral_background_3_pressed: pressed,
            neutral_background_4: canvas,
            neutral_background_5: canvas,
            neutral_background_6: canvas,
            neutral_background_disabled: canvas,
            neutral_background_inverted: text,
            neutral_background_static: text,
            neutral_card_background: canvas,
            background_overlay: overlay,

            neutral_stencil_1: stencil,
            neutral_stencil_2: pressed,
            neutral_stencil_1_alpha: stencil.alpha(0.5),

            neutral_stroke_1: text,
            neutral_stroke_1_hover: accent,
            neutral_stroke_1_pressed: accent,
            neutral_stroke_1_selected: accent,
            neutral_stroke_2: text,
            neutral_stroke_3: text,
            neutral_stroke_4: text,
            neutral_stroke_accessible: text,
            neutral_stroke_accessible_hover: accent,
            neutral_stroke_accessible_pressed: accent,
            neutral_stroke_disabled: gray,
            stroke_focus_1: focus_inner,
            stroke_focus_2: accent,

            brand_foreground_1: accent,
            brand_foreground_2: accent,
            brand_foreground_link: accent,
            brand_foreground_link_hover: accent,
            brand_foreground_link_pressed: accent,
            brand_foreground_inverted: accent,
            brand_foreground_inverted_hover: accent,
            brand_foreground_inverted_pressed: accent,
            brand_background: primary,
            brand_background_hover: primary_hover,
            brand_background_pressed: primary_pressed,
            brand_background_selected: primary,
            brand_background_2: selected,
            brand_background_2_hover: hover,
            brand_background_2_pressed: pressed,
            brand_stroke_1: accent,
            brand_stroke_2: accent,

            compound_brand_background: primary,
            compound_brand_background_hover: primary_hover,
            compound_brand_background_pressed: primary_pressed,
            compound_brand_stroke: accent,
            compound_brand_stroke_hover: accent,
            compound_brand_stroke_pressed: accent,
            compound_brand_foreground_1: on_brand,
            compound_brand_foreground_1_hover: on_brand,
            compound_brand_foreground_1_pressed: on_brand,

            subtle_background: canvas,
            subtle_background_hover: hover,
            subtle_background_pressed: pressed,
            subtle_background_selected: selected,

            danger_foreground: danger_fg,
            danger_background: danger,
            danger_background_hover: danger,
            danger_background_pressed: danger,
            danger_background_subtle: canvas,
            danger_border: danger_fg,
            danger_border_2: danger_fg,
            success_foreground: success_fg,
            success_background: success,
            success_background_subtle: canvas,
            success_border: success_fg,
            warning_foreground: warning_fg,
            warning_background: warning,
            warning_background_subtle: canvas,
            warning_border: warning_fg,

            shadow_ambient: Color::TRANSPARENT,
            shadow_key: Color::TRANSPARENT,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

#[cfg(feature = "serde")]
mod static_str_serde {
    use serde::Serializer;

    pub fn serialize<S>(value: &&'static str, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(value)
    }
}

#[cfg(feature = "serde")]
mod static_str_serde_option {
    use serde::Serializer;

    pub fn serialize<S>(value: &Option<&'static str>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match value {
            Some(value) => serializer.serialize_some(value),
            None => serializer.serialize_none(),
        }
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct ThemeRepr {
    scheme: ColorScheme,
    high_contrast: Option<HighContrast>,
    brand: BrandRamp,
    colors: SemanticColors,
    font_family: String,
    mono_family: String,
    numeric_family: String,
    radius_scale: f32,
    control_height: f32,
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Theme {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let repr = ThemeRepr::deserialize(deserializer)?;
        Ok(Self {
            scheme: repr.scheme,
            high_contrast: repr.high_contrast,
            brand: repr.brand,
            colors: repr.colors,
            font_family: Box::leak(repr.font_family.into_boxed_str()),
            mono_family: Box::leak(repr.mono_family.into_boxed_str()),
            numeric_family: Box::leak(repr.numeric_family.into_boxed_str()),
            radius_scale: repr.radius_scale,
            control_height: repr.control_height,
        })
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct ThemeOverridesRepr {
    #[serde(default)]
    scheme: Option<ColorScheme>,
    #[serde(default)]
    brand: Option<BrandRamp>,
    #[serde(default)]
    colors: ColorOverrides,
    #[serde(default)]
    font_family: Option<String>,
    #[serde(default)]
    mono_family: Option<String>,
    #[serde(default)]
    numeric_family: Option<String>,
    #[serde(default)]
    radius_scale: Option<f32>,
    #[serde(default)]
    control_height: Option<f32>,
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ThemeOverrides {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let repr = ThemeOverridesRepr::deserialize(deserializer)?;
        Ok(Self {
            scheme: repr.scheme,
            brand: repr.brand,
            colors: repr.colors,
            font_family: repr
                .font_family
                .map(|value| Box::leak(value.into_boxed_str()) as &'static str),
            mono_family: repr
                .mono_family
                .map(|value| Box::leak(value.into_boxed_str()) as &'static str),
            numeric_family: repr
                .numeric_family
                .map(|value| Box::leak(value.into_boxed_str()) as &'static str),
            radius_scale: repr.radius_scale,
            control_height: repr.control_height,
        })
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

    #[cfg(feature = "serde")]
    #[test]
    fn theme_roundtrips_through_json() {
        let theme = Theme::create_dark_theme(BrandRamp::TEAMS)
            .with_radius_scale(0.0)
            .with_font_family("Test Sans")
            .with_mono_family("Test Mono")
            .with_numeric_family("Test Numeric");
        let json = serde_json::to_string(&theme).expect("serialize theme");
        assert!(json.contains('#'), "colors should use hex strings");
        let restored: Theme = serde_json::from_str(&json).expect("deserialize theme");
        assert_eq!(restored, theme);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn color_json_uses_hex_and_rejects_invalid_values() {
        assert_eq!(
            serde_json::to_string(&Color::rgb(1, 2, 3)).expect("serialize color"),
            "\"#010203\""
        );
        assert_eq!(
            serde_json::from_str::<Color>("\"#010203\"").expect("parse color"),
            Color::rgb(1, 2, 3)
        );
        assert!(serde_json::from_str::<Color>("\"not-a-color\"").is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn overrides_roundtrip_through_json() {
        let overrides = ThemeOverrides {
            colors: ColorOverrides {
                brand_background: Some(Color::rgb(0x8b, 0x2f, 0xd8)),
                ..ColorOverrides::default()
            },
            font_family: Some("Test Sans"),
            radius_scale: Some(0.5),
            ..ThemeOverrides::default()
        };
        let json = serde_json::to_string(&overrides).expect("serialize overrides");
        let restored: ThemeOverrides = serde_json::from_str(&json).expect("deserialize overrides");
        assert_eq!(restored, overrides);
    }

    #[test]
    fn partial_overrides_only_touch_selected_tokens() {
        let base = Theme::light();
        let custom = Color::from_hex("#ff00aa").expect("valid color");
        let theme = base.with_overrides(&ThemeOverrides {
            colors: ColorOverrides {
                brand_background: Some(custom),
                ..ColorOverrides::default()
            },
            font_family: Some("Test Sans"),
            numeric_family: Some("Test Numeric"),
            radius_scale: Some(0.0),
            control_height: Some(40.0),
            ..ThemeOverrides::default()
        });

        assert_eq!(theme.colors.brand_background, custom);
        assert_eq!(
            theme.colors.neutral_background_1,
            base.colors.neutral_background_1
        );
        assert_eq!(theme.font_family, "Test Sans");
        assert_eq!(theme.numeric_family, "Test Numeric");
        assert_eq!(theme.control_height, 40.0);
        assert_eq!(theme.radius(Radius::Medium), 0.0);
    }

    #[test]
    fn explicit_color_override_wins_after_brand_swap() {
        let custom = Color::from_hex("#00aa66").expect("valid color");
        let theme = Theme::light().with_overrides(&ThemeOverrides {
            brand: Some(BrandRamp::TEAMS),
            colors: ColorOverrides {
                brand_background: Some(custom),
                ..ColorOverrides::default()
            },
            ..ThemeOverrides::default()
        });
        assert_eq!(theme.brand, BrandRamp::TEAMS);
        assert_eq!(theme.colors.brand_background, custom);
    }

    #[test]
    fn named_theme_constructors_match_presets() {
        assert_eq!(Theme::web_light_theme(), Theme::light());
        assert_eq!(Theme::web_dark_theme(), Theme::dark());
        assert_eq!(
            Theme::teams_light_theme(),
            Theme::create_light_theme(BrandRamp::TEAMS)
        );
        assert_eq!(
            Theme::teams_dark_theme(),
            Theme::create_dark_theme(BrandRamp::TEAMS)
        );
        assert_eq!(Theme::light().numeric_family, "Bahnschrift");
    }

    #[test]
    fn brand_swap_preserves_high_contrast_colors() {
        let mut theme = Theme::high_contrast(HighContrast::Black);
        theme.set_brand(BrandRamp::TEAMS);
        assert!(theme.is_high_contrast());
        assert_eq!(theme.colors.neutral_background_1.to_hex(), "#000000");
        assert_eq!(theme.colors.brand_background.to_hex(), "#ffff00");
    }

    #[test]
    fn scheme_switch_exits_high_contrast() {
        let mut theme = Theme::high_contrast(HighContrast::White);
        theme.set_scheme(ColorScheme::Dark);
        assert!(!theme.is_high_contrast());
        assert!(theme.is_dark());
        assert_eq!(theme.colors.neutral_background_1.to_hex(), "#292929");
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

#[cfg(test)]
mod high_contrast_tests {
    use super::{Color, HighContrast, Theme};

    #[test]
    fn high_contrast_black_uses_system_style_palette() {
        let theme = Theme::high_contrast(HighContrast::Black);
        assert!(theme.is_high_contrast());
        assert_eq!(theme.colors.neutral_background_1.to_hex(), "#000000");
        assert_eq!(theme.colors.neutral_foreground_1.to_hex(), "#ffffff");
        assert_eq!(theme.colors.neutral_foreground_disabled.to_hex(), "#8a8a8a");
        assert_eq!(theme.colors.neutral_stroke_1.to_hex(), "#ffffff");
        assert_eq!(theme.colors.stroke_focus_2.to_hex(), "#ffff00");
        assert_eq!(theme.colors.brand_background.to_hex(), "#ffff00");
        assert_eq!(theme.colors.neutral_foreground_on_brand.to_hex(), "#000000");
        assert_eq!(theme.colors.shadow_key, Color::TRANSPARENT);
        assert_eq!(theme.colors.shadow_ambient, Color::TRANSPARENT);
        let selection = theme.colors.text_selection(true);
        assert_eq!(selection, theme.colors.neutral_background_1_selected);
        assert_eq!(selection.a, 255, "forced-colors selection is opaque");
    }

    #[test]
    fn high_contrast_white_inverts_canvas_and_keeps_shadows_off() {
        let theme = Theme::high_contrast(HighContrast::White);
        assert_eq!(theme.colors.neutral_background_1.to_hex(), "#ffffff");
        assert_eq!(theme.colors.neutral_foreground_1.to_hex(), "#000000");
        assert_eq!(theme.colors.neutral_stroke_1.to_hex(), "#000000");
        assert_eq!(theme.colors.stroke_focus_2.to_hex(), "#0000ff");
        assert_eq!(theme.colors.neutral_foreground_on_brand.to_hex(), "#ffffff");
        assert_eq!(theme.colors.shadow_key, Color::TRANSPARENT);
    }
}
