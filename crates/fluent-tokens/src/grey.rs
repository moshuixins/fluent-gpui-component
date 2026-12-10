//! Fluent 2 的 neutral global 色板。
//!
//! 官方色板是 **50 档** 的 `grey[2..=99]`,而不是 16 档。语义层通过
//! [`grey`] 按档位取样,例如 `colorNeutralForeground1` 对应 `grey(14)`。
//!
//! 数值来自 Fluent 官方 `@fluentui/tokens` 的 `global/colors.ts`
//! (生成自 token pipeline)。档位为 2..=98 的偶数,外加 99。

use crate::color::Color;

/// 官方 grey 色板,索引顺序即档位顺序。
const GREY_RAMP: [Color; 50] = [
    Color::rgb(0x05, 0x05, 0x05), // 2
    Color::rgb(0x0a, 0x0a, 0x0a), // 4
    Color::rgb(0x0f, 0x0f, 0x0f), // 6
    Color::rgb(0x14, 0x14, 0x14), // 8
    Color::rgb(0x1a, 0x1a, 0x1a), // 10
    Color::rgb(0x1f, 0x1f, 0x1f), // 12
    Color::rgb(0x24, 0x24, 0x24), // 14
    Color::rgb(0x29, 0x29, 0x29), // 16
    Color::rgb(0x2e, 0x2e, 0x2e), // 18
    Color::rgb(0x33, 0x33, 0x33), // 20
    Color::rgb(0x38, 0x38, 0x38), // 22
    Color::rgb(0x3d, 0x3d, 0x3d), // 24
    Color::rgb(0x42, 0x42, 0x42), // 26
    Color::rgb(0x47, 0x47, 0x47), // 28
    Color::rgb(0x4d, 0x4d, 0x4d), // 30
    Color::rgb(0x52, 0x52, 0x52), // 32
    Color::rgb(0x57, 0x57, 0x57), // 34
    Color::rgb(0x5c, 0x5c, 0x5c), // 36
    Color::rgb(0x61, 0x61, 0x61), // 38
    Color::rgb(0x66, 0x66, 0x66), // 40
    Color::rgb(0x6b, 0x6b, 0x6b), // 42
    Color::rgb(0x70, 0x70, 0x70), // 44
    Color::rgb(0x75, 0x75, 0x75), // 46
    Color::rgb(0x7a, 0x7a, 0x7a), // 48
    Color::rgb(0x80, 0x80, 0x80), // 50
    Color::rgb(0x85, 0x85, 0x85), // 52
    Color::rgb(0x8a, 0x8a, 0x8a), // 54
    Color::rgb(0x8f, 0x8f, 0x8f), // 56
    Color::rgb(0x94, 0x94, 0x94), // 58
    Color::rgb(0x99, 0x99, 0x99), // 60
    Color::rgb(0x9e, 0x9e, 0x9e), // 62
    Color::rgb(0xa3, 0xa3, 0xa3), // 64
    Color::rgb(0xa8, 0xa8, 0xa8), // 66
    Color::rgb(0xad, 0xad, 0xad), // 68
    Color::rgb(0xb3, 0xb3, 0xb3), // 70
    Color::rgb(0xb8, 0xb8, 0xb8), // 72
    Color::rgb(0xbd, 0xbd, 0xbd), // 74
    Color::rgb(0xc2, 0xc2, 0xc2), // 76
    Color::rgb(0xc7, 0xc7, 0xc7), // 78
    Color::rgb(0xcc, 0xcc, 0xcc), // 80
    Color::rgb(0xd1, 0xd1, 0xd1), // 82
    Color::rgb(0xd6, 0xd6, 0xd6), // 84
    Color::rgb(0xdb, 0xdb, 0xdb), // 86
    Color::rgb(0xe0, 0xe0, 0xe0), // 88
    Color::rgb(0xe6, 0xe6, 0xe6), // 90
    Color::rgb(0xeb, 0xeb, 0xeb), // 92
    Color::rgb(0xf0, 0xf0, 0xf0), // 94
    Color::rgb(0xf5, 0xf5, 0xf5), // 96
    Color::rgb(0xfa, 0xfa, 0xfa), // 98
    Color::rgb(0xfc, 0xfc, 0xfc), // 99
];

/// 档位是否属于官方色板。
pub const fn is_grey_step(step: u8) -> bool {
    step == 99 || (step >= 2 && step <= 98 && step.is_multiple_of(2))
}

const fn grey_index(step: u8) -> usize {
    if step == 99 { 49 } else { (step as usize / 2) - 1 }
}

/// 按档位取 neutral 颜色。档位必须是 2、4、…、98 或 99。
///
/// ```ignore
/// grey(14) // #242424,colorNeutralForeground1
/// grey(82) // #d1d1d1,colorNeutralStroke1
/// ```
pub const fn grey(step: u8) -> Color {
    assert!(is_grey_step(step), "grey step must be 2..=98 even, or 99");
    GREY_RAMP[grey_index(step)]
}

/// Fluent 的 alpha 令牌档位(`5`…`90`)转成 0..=1 的不透明度。
pub const fn alpha_step(step: u8) -> f32 {
    step as f32 / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extremes_match_official() {
        assert_eq!(grey(2).to_hex(), "#050505");
        assert_eq!(grey(14).to_hex(), "#242424");
        assert_eq!(grey(98).to_hex(), "#fafafa");
        assert_eq!(grey(99).to_hex(), "#fcfcfc");
    }

    #[test]
    fn every_step_is_monotonically_lighter() {
        let mut prev = 0u32;
        for step in (2..=98).step_by(2).chain(core::iter::once(99)) {
            let c = grey(step);
            let lum = c.r as u32 + c.g as u32 + c.b as u32;
            assert!(lum > prev, "grey({step}) is not lighter than previous");
            prev = lum;
        }
    }

    #[test]
    fn all_50_steps_are_reachable() {
        let count = (2..=98).step_by(2).count() + 1;
        assert_eq!(count, 50);
        for step in 2..=98u8 {
            if step % 2 == 0 {
                assert!(is_grey_step(step));
            }
        }
    }
}
