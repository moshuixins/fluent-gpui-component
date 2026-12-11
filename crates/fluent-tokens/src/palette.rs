//! Shared 色板与 status 语义色。
//!
//! Fluent 的 status 映射是固定的:
//!
//! | 语义 | shared 色 |
//! |---|---|
//! | `success` | `green` |
//! | `warning` | `orange` |
//! | `danger` | `cranberry` |
//!
//! 每个 shared 色有 12 档:`shade50`(最暗)… `primary` … `tint60`(最亮)。
//! 数值来自 Fluent 官方 `global/colors.ts`。

use crate::color::Color;

/// 一个 shared 色的 12 档。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SharedPalette {
    pub shade50: Color,
    pub shade40: Color,
    pub shade30: Color,
    pub shade20: Color,
    pub shade10: Color,
    /// 该色系的主色,对应 Fluent 的 `<color>Primary`。
    pub primary: Color,
    pub tint10: Color,
    pub tint20: Color,
    pub tint30: Color,
    pub tint40: Color,
    pub tint50: Color,
    pub tint60: Color,
}

impl SharedPalette {
    /// 最暗的可用档,用于 `*ForegroundInverted` 一类的高对比场景。
    pub const fn darkest(&self) -> Color {
        self.shade50
    }

    /// 最亮的可用档,用于 `*Background1` 一类的浅底。
    pub const fn lightest(&self) -> Color {
        self.tint60
    }
}

/// Fluent 的 `red` shared 色(`colorPaletteRedBackground3` = `red.primary`)。
///
/// 注意它与 `cranberry`(status 的 danger 映射)不是同一个色阶:
/// red.primary = `#d13438`,cranberry.primary = `#c50f1f`。ProgressBar 的
/// error 色用的是 palette red,而不是 status danger。
pub const RED: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x21, 0x08, 0x09),
    shade40: Color::rgb(0x3f, 0x10, 0x11),
    shade30: Color::rgb(0x75, 0x1d, 0x1f),
    shade20: Color::rgb(0x9f, 0x28, 0x2b),
    shade10: Color::rgb(0xbc, 0x2f, 0x32),
    primary: Color::rgb(0xd1, 0x34, 0x38),
    tint10: Color::rgb(0xd7, 0x49, 0x4c),
    tint20: Color::rgb(0xdc, 0x5e, 0x62),
    tint30: Color::rgb(0xe3, 0x7d, 0x80),
    tint40: Color::rgb(0xf1, 0xbb, 0xbc),
    tint50: Color::rgb(0xf8, 0xda, 0xdb),
    tint60: Color::rgb(0xfd, 0xf6, 0xf6),
};

/// Fluent 的 `darkOrange` shared 色(`colorPaletteDarkOrangeBackground3`)。
pub const DARK_ORANGE: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x23, 0x09, 0x00),
    shade40: Color::rgb(0x41, 0x12, 0x00),
    shade30: Color::rgb(0x7a, 0x21, 0x01),
    shade20: Color::rgb(0xa6, 0x2d, 0x01),
    shade10: Color::rgb(0xc4, 0x35, 0x01),
    primary: Color::rgb(0xda, 0x3b, 0x01),
    tint10: Color::rgb(0xde, 0x50, 0x1c),
    tint20: Color::rgb(0xe3, 0x65, 0x37),
    tint30: Color::rgb(0xe9, 0x83, 0x5e),
    tint40: Color::rgb(0xf4, 0xbf, 0xab),
    tint50: Color::rgb(0xf9, 0xdc, 0xd1),
    tint60: Color::rgb(0xfd, 0xf6, 0xf3),
};

/// Fluent 的 `marigold` shared 色(PresenceBadge away)。
pub const MARIGOLD: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x25, 0x1a, 0x00),
    shade40: Color::rgb(0x46, 0x31, 0x00),
    shade30: Color::rgb(0x83, 0x5b, 0x00),
    shade20: Color::rgb(0xb2, 0x7c, 0x00),
    shade10: Color::rgb(0xd3, 0x93, 0x00),
    primary: Color::rgb(0xea, 0xa3, 0x00),
    tint10: Color::rgb(0xed, 0xad, 0x1c),
    tint20: Color::rgb(0xef, 0xb8, 0x39),
    tint30: Color::rgb(0xf2, 0xc6, 0x61),
    tint40: Color::rgb(0xf9, 0xe2, 0xae),
    tint50: Color::rgb(0xfc, 0xef, 0xd3),
    tint60: Color::rgb(0xfe, 0xfb, 0xf4),
};

/// Fluent 的 `lightGreen` shared 色(PresenceBadge available)。
pub const LIGHT_GREEN: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x03, 0x1a, 0x02),
    shade40: Color::rgb(0x06, 0x30, 0x04),
    shade30: Color::rgb(0x0b, 0x5a, 0x08),
    shade20: Color::rgb(0x0e, 0x7a, 0x0b),
    shade10: Color::rgb(0x11, 0x91, 0x0d),
    primary: Color::rgb(0x13, 0xa1, 0x0e),
    tint10: Color::rgb(0x27, 0xac, 0x22),
    tint20: Color::rgb(0x3d, 0xb8, 0x38),
    tint30: Color::rgb(0x5e, 0xc7, 0x5a),
    tint40: Color::rgb(0xa7, 0xe3, 0xa5),
    tint50: Color::rgb(0xce, 0xf0, 0xcd),
    tint60: Color::rgb(0xf2, 0xfb, 0xf2),
};

/// Fluent 的 `berry` shared 色(PresenceBadge out-of-office)。
pub const BERRY: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x1f, 0x09, 0x1d),
    shade40: Color::rgb(0x3a, 0x11, 0x36),
    shade30: Color::rgb(0x6d, 0x20, 0x64),
    shade20: Color::rgb(0x93, 0x2b, 0x88),
    shade10: Color::rgb(0xaf, 0x33, 0xa1),
    primary: Color::rgb(0xc2, 0x39, 0xb3),
    tint10: Color::rgb(0xc9, 0x4c, 0xbc),
    tint20: Color::rgb(0xd1, 0x61, 0xc4),
    tint30: Color::rgb(0xda, 0x7e, 0xd0),
    tint40: Color::rgb(0xed, 0xbb, 0xe7),
    tint50: Color::rgb(0xf5, 0xda, 0xf2),
    tint60: Color::rgb(0xfd, 0xf5, 0xfc),
};

/// Fluent 的 `yellow` shared 色(`colorPaletteYellowBackground3` 等)。
///
/// yellow 是唯一需要 `Foreground1 = shade30` 特殊映射的色系。
pub const YELLOW: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x28, 0x24, 0x00),
    shade40: Color::rgb(0x4c, 0x44, 0x00),
    shade30: Color::rgb(0x81, 0x74, 0x00),
    shade20: Color::rgb(0xc0, 0xad, 0x00),
    shade10: Color::rgb(0xe4, 0xcc, 0x00),
    primary: Color::rgb(0xfd, 0xe3, 0x00),
    tint10: Color::rgb(0xfd, 0xe6, 0x1e),
    tint20: Color::rgb(0xfd, 0xea, 0x3d),
    tint30: Color::rgb(0xfe, 0xee, 0x66),
    tint40: Color::rgb(0xfe, 0xf7, 0xb2),
    tint50: Color::rgb(0xff, 0xfa, 0xd6),
    tint60: Color::rgb(0xff, 0xfe, 0xf5),
};

/// `danger` ← cranberry
pub const CRANBERRY: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x20, 0x02, 0x05),
    shade40: Color::rgb(0x3b, 0x05, 0x09),
    shade30: Color::rgb(0x6e, 0x08, 0x11),
    shade20: Color::rgb(0x96, 0x0b, 0x18),
    shade10: Color::rgb(0xb1, 0x0e, 0x1c),
    primary: Color::rgb(0xc5, 0x0f, 0x1f),
    tint10: Color::rgb(0xcc, 0x26, 0x35),
    tint20: Color::rgb(0xd3, 0x3f, 0x4c),
    tint30: Color::rgb(0xdc, 0x62, 0x6d),
    tint40: Color::rgb(0xee, 0xac, 0xb2),
    tint50: Color::rgb(0xf6, 0xd1, 0xd5),
    tint60: Color::rgb(0xfd, 0xf3, 0xf4),
};

/// `success` ← green
pub const GREEN: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x03, 0x14, 0x03),
    shade40: Color::rgb(0x05, 0x25, 0x05),
    shade30: Color::rgb(0x09, 0x45, 0x09),
    shade20: Color::rgb(0x0c, 0x5e, 0x0c),
    shade10: Color::rgb(0x0e, 0x70, 0x0e),
    primary: Color::rgb(0x10, 0x7c, 0x10),
    tint10: Color::rgb(0x21, 0x8c, 0x21),
    tint20: Color::rgb(0x35, 0x9b, 0x35),
    tint30: Color::rgb(0x54, 0xb0, 0x54),
    tint40: Color::rgb(0x9f, 0xd8, 0x9f),
    tint50: Color::rgb(0xc9, 0xea, 0xc9),
    tint60: Color::rgb(0xf1, 0xfa, 0xf1),
};

/// `warning` ← orange
pub const ORANGE: SharedPalette = SharedPalette {
    shade50: Color::rgb(0x27, 0x10, 0x02),
    shade40: Color::rgb(0x4a, 0x1e, 0x04),
    shade30: Color::rgb(0x8a, 0x37, 0x07),
    shade20: Color::rgb(0xbc, 0x4b, 0x09),
    shade10: Color::rgb(0xde, 0x59, 0x0b),
    primary: Color::rgb(0xf7, 0x63, 0x0c),
    tint10: Color::rgb(0xf8, 0x75, 0x28),
    tint20: Color::rgb(0xf9, 0x88, 0x45),
    tint30: Color::rgb(0xfa, 0xa0, 0x6b),
    tint40: Color::rgb(0xfd, 0xcf, 0xb4),
    tint50: Color::rgb(0xfe, 0xe5, 0xd7),
    tint60: Color::rgb(0xff, 0xf9, 0xf5),
};

/// 三种 status 语义色的固定映射。
pub mod status {
    use super::SharedPalette;

    /// 危险 / 错误。
    pub const DANGER: SharedPalette = super::CRANBERRY;
    /// 成功 / 正常。
    pub const SUCCESS: SharedPalette = super::GREEN;
    /// 警告 / 注意。
    pub const WARNING: SharedPalette = super::ORANGE;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_mapping_matches_fluent() {
        // Fluent 的 statusColorMapping 是 success→green、warning→orange、danger→cranberry。
        assert_eq!(status::DANGER.primary.to_hex(), "#c50f1f");
        assert_eq!(status::SUCCESS.primary.to_hex(), "#107c10");
        assert_eq!(status::WARNING.primary.to_hex(), "#f7630c");
    }

    #[test]
    fn palettes_are_monotonic() {
        for p in [CRANBERRY, GREEN, ORANGE] {
            let steps = [
                p.shade50, p.shade40, p.shade30, p.shade20, p.shade10, p.primary, p.tint10,
                p.tint20, p.tint30, p.tint40, p.tint50, p.tint60,
            ];
            for w in steps.windows(2) {
                let lum = |c: &Color| c.r as u32 + c.g as u32 + c.b as u32;
                assert!(lum(&w[0]) < lum(&w[1]), "palette must lighten: {} -> {}", w[0], w[1]);
            }
        }
    }
}
