//! 排版令牌。
//!
//! 数值来自 Fluent 官方 `global/fonts.ts` 与 `global/typographyStyles.ts`。
//! 字号档位是 `Base100`(10px)… `Hero1000`(68px);文本 preset 是组件里
//! 实际会引用的组合(字号 + 行高 + 字重)。

/// 字重。Fluent 只使用这四档。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum FontWeight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl FontWeight {
    pub const fn value(self) -> u16 {
        match self {
            FontWeight::Regular => 400,
            FontWeight::Medium => 500,
            FontWeight::Semibold => 600,
            FontWeight::Bold => 700,
        }
    }
}

/// 一组字号 + 行高。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FontSize {
    pub size: f32,
    pub line_height: f32,
}

impl FontSize {
    pub const fn new(size: f32, line_height: f32) -> Self {
        Self { size, line_height }
    }
}

pub const FONT_SIZE_BASE_100: FontSize = FontSize::new(10.0, 14.0);
pub const FONT_SIZE_BASE_200: FontSize = FontSize::new(12.0, 16.0);
pub const FONT_SIZE_BASE_300: FontSize = FontSize::new(14.0, 20.0);
pub const FONT_SIZE_BASE_400: FontSize = FontSize::new(16.0, 22.0);
pub const FONT_SIZE_BASE_500: FontSize = FontSize::new(20.0, 28.0);
pub const FONT_SIZE_BASE_600: FontSize = FontSize::new(24.0, 32.0);
pub const FONT_SIZE_HERO_700: FontSize = FontSize::new(28.0, 36.0);
pub const FONT_SIZE_HERO_800: FontSize = FontSize::new(32.0, 40.0);
pub const FONT_SIZE_HERO_900: FontSize = FontSize::new(40.0, 52.0);
pub const FONT_SIZE_HERO_1000: FontSize = FontSize::new(68.0, 92.0);

/// 完整的文本样式(字号 + 行高 + 字重)。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TextStyle {
    pub font: FontSize,
    pub weight: FontWeight,
}

impl TextStyle {
    pub const fn new(font: FontSize, weight: FontWeight) -> Self {
        Self { font, weight }
    }

    pub const fn size(&self) -> f32 {
        self.font.size
    }

    pub const fn line_height(&self) -> f32 {
        self.font.line_height
    }
}

/// Fluent 的文本 preset。组件只引用这些,不直接写字号。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum TextRole {
    Caption2,
    Caption2Strong,
    Caption1,
    Caption1Strong,
    Caption1Stronger,
    Body1,
    Body1Strong,
    Body1Stronger,
    Body2,
    Subtitle2,
    Subtitle2Stronger,
    Subtitle1,
    Title3,
    Title2,
    Title1,
    LargeTitle,
    Display,
}

impl TextRole {
    pub const ALL: [TextRole; 17] = [
        TextRole::Caption2,
        TextRole::Caption2Strong,
        TextRole::Caption1,
        TextRole::Caption1Strong,
        TextRole::Caption1Stronger,
        TextRole::Body1,
        TextRole::Body1Strong,
        TextRole::Body1Stronger,
        TextRole::Body2,
        TextRole::Subtitle2,
        TextRole::Subtitle2Stronger,
        TextRole::Subtitle1,
        TextRole::Title3,
        TextRole::Title2,
        TextRole::Title1,
        TextRole::LargeTitle,
        TextRole::Display,
    ];

    pub const fn style(self) -> TextStyle {
        use FontWeight::*;
        match self {
            TextRole::Caption2 => TextStyle::new(FONT_SIZE_BASE_100, Regular),
            TextRole::Caption2Strong => TextStyle::new(FONT_SIZE_BASE_100, Semibold),
            TextRole::Caption1 => TextStyle::new(FONT_SIZE_BASE_200, Regular),
            TextRole::Caption1Strong => TextStyle::new(FONT_SIZE_BASE_200, Semibold),
            TextRole::Caption1Stronger => TextStyle::new(FONT_SIZE_BASE_200, Bold),
            TextRole::Body1 => TextStyle::new(FONT_SIZE_BASE_300, Regular),
            TextRole::Body1Strong => TextStyle::new(FONT_SIZE_BASE_300, Semibold),
            TextRole::Body1Stronger => TextStyle::new(FONT_SIZE_BASE_300, Bold),
            TextRole::Body2 => TextStyle::new(FONT_SIZE_BASE_400, Regular),
            TextRole::Subtitle2 => TextStyle::new(FONT_SIZE_BASE_400, Semibold),
            TextRole::Subtitle2Stronger => TextStyle::new(FONT_SIZE_BASE_400, Bold),
            TextRole::Subtitle1 => TextStyle::new(FONT_SIZE_BASE_500, Semibold),
            TextRole::Title3 => TextStyle::new(FONT_SIZE_BASE_600, Semibold),
            TextRole::Title2 => TextStyle::new(FONT_SIZE_HERO_700, Semibold),
            TextRole::Title1 => TextStyle::new(FONT_SIZE_HERO_800, Semibold),
            TextRole::LargeTitle => TextStyle::new(FONT_SIZE_HERO_900, Semibold),
            TextRole::Display => TextStyle::new(FONT_SIZE_HERO_1000, Semibold),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            TextRole::Caption2 => "caption2",
            TextRole::Caption2Strong => "caption2Strong",
            TextRole::Caption1 => "caption1",
            TextRole::Caption1Strong => "caption1Strong",
            TextRole::Caption1Stronger => "caption1Stronger",
            TextRole::Body1 => "body1",
            TextRole::Body1Strong => "body1Strong",
            TextRole::Body1Stronger => "body1Stronger",
            TextRole::Body2 => "body2",
            TextRole::Subtitle2 => "subtitle2",
            TextRole::Subtitle2Stronger => "subtitle2Stronger",
            TextRole::Subtitle1 => "subtitle1",
            TextRole::Title3 => "title3",
            TextRole::Title2 => "title2",
            TextRole::Title1 => "title1",
            TextRole::LargeTitle => "largeTitle",
            TextRole::Display => "display",
        }
    }
}

/// 官方字体栈。`Theme` 会把首选项交给 GPUI,由系统做 fallback。
pub mod family {
    /// 正文:`Segoe UI` 优先;Windows 11 上 `Segoe UI Variable Text` 观感更接近 Fluent 2。
    pub const BASE: &str = "Segoe UI";
    /// Windows 11 的变量字体,字重过渡更细腻。
    pub const BASE_VARIABLE: &str = "Segoe UI Variable Text";
    /// 等宽。
    pub const MONOSPACE: &str = "Consolas";
    /// 数字排版(表格、指标)。
    pub const NUMERIC: &str = "Bahnschrift";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body1_is_14_over_20_regular() {
        let s = TextRole::Body1.style();
        assert_eq!(s.size(), 14.0);
        assert_eq!(s.line_height(), 20.0);
        assert_eq!(s.weight, FontWeight::Regular);
    }

    #[test]
    fn subtitle1_is_20_over_28_semibold() {
        let s = TextRole::Subtitle1.style();
        assert_eq!(s.size(), 20.0);
        assert_eq!(s.line_height(), 28.0);
        assert_eq!(s.weight, FontWeight::Semibold);
    }

    #[test]
    fn display_is_68_over_92() {
        let s = TextRole::Display.style();
        assert_eq!(s.size(), 68.0);
        assert_eq!(s.line_height(), 92.0);
    }

    #[test]
    fn every_role_has_positive_line_height() {
        for role in TextRole::ALL {
            let s = role.style();
            assert!(s.size() > 0.0);
            assert!(s.line_height() >= s.size(), "{} line height smaller than size", role.name());
        }
    }
}
