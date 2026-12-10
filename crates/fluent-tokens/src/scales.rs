//! 非颜色尺度:间距、圆角、描边、动效、高度。
//!
//! 数值来自 Fluent 官方 `global/spacings.ts`、`borderRadius.ts`、
//! `strokeWidths.ts`、`durations.ts`、`curves.ts`,以及 Fluent 2 的
//! elevation 规范。

use crate::color::Color;

// ---------------------------------------------------------------------------
// 间距
// ---------------------------------------------------------------------------

/// 4px 基准的间距阶梯。横向与纵向共用同一组数值。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Spacing {
    None,
    XXS,
    XS,
    SNudge,
    S,
    MNudge,
    M,
    L,
    XL,
    XXL,
    XXXL,
}

impl Spacing {
    pub const ALL: [Spacing; 11] = [
        Spacing::None,
        Spacing::XXS,
        Spacing::XS,
        Spacing::SNudge,
        Spacing::S,
        Spacing::MNudge,
        Spacing::M,
        Spacing::L,
        Spacing::XL,
        Spacing::XXL,
        Spacing::XXXL,
    ];

    pub const fn px(self) -> f32 {
        match self {
            Spacing::None => 0.0,
            Spacing::XXS => 2.0,
            Spacing::XS => 4.0,
            Spacing::SNudge => 6.0,
            Spacing::S => 8.0,
            Spacing::MNudge => 10.0,
            Spacing::M => 12.0,
            Spacing::L => 16.0,
            Spacing::XL => 20.0,
            Spacing::XXL => 24.0,
            Spacing::XXXL => 32.0,
        }
    }
}

// ---------------------------------------------------------------------------
// 圆角
// ---------------------------------------------------------------------------

/// 圆角阶梯。
///
/// 组件的圆角必须从主题派生,不能写字面量 —— 这样把主题的圆角设为
/// `None` 时,整个界面可以真的全方角。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Radius {
    None,
    Small,
    Medium,
    Large,
    XLarge,
    X2Large,
    X3Large,
    X4Large,
    X5Large,
    X6Large,
    Circular,
}

impl Radius {
    /// 默认圆角:普通控件用 `Medium`(4px)。
    pub const DEFAULT: Radius = Radius::Medium;

    pub const ALL: [Radius; 11] = [
        Radius::None,
        Radius::Small,
        Radius::Medium,
        Radius::Large,
        Radius::XLarge,
        Radius::X2Large,
        Radius::X3Large,
        Radius::X4Large,
        Radius::X5Large,
        Radius::X6Large,
        Radius::Circular,
    ];

    pub const fn px(self) -> f32 {
        match self {
            Radius::None => 0.0,
            Radius::Small => 2.0,
            Radius::Medium => 4.0,
            Radius::Large => 6.0,
            Radius::XLarge => 8.0,
            Radius::X2Large => 12.0,
            Radius::X3Large => 16.0,
            Radius::X4Large => 24.0,
            Radius::X5Large => 32.0,
            Radius::X6Large => 40.0,
            Radius::Circular => 10_000.0,
        }
    }
}

// ---------------------------------------------------------------------------
// 描边
// ---------------------------------------------------------------------------

/// 描边宽度。Fluent 的 focus 指示靠加粗描边,而不是换色。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum StrokeWidth {
    Thin,
    Thick,
    Thicker,
    Thickest,
}

impl StrokeWidth {
    pub const fn px(self) -> f32 {
        match self {
            StrokeWidth::Thin => 1.0,
            StrokeWidth::Thick => 2.0,
            StrokeWidth::Thicker => 3.0,
            StrokeWidth::Thickest => 4.0,
        }
    }
}

// ---------------------------------------------------------------------------
// 动效
// ---------------------------------------------------------------------------

/// 时长档位。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Duration {
    UltraFast,
    Faster,
    Fast,
    Normal,
    Gentle,
    Slow,
    Slower,
    UltraSlow,
}

impl Duration {
    pub const fn ms(self) -> u64 {
        match self {
            Duration::UltraFast => 50,
            Duration::Faster => 100,
            Duration::Fast => 150,
            Duration::Normal => 200,
            Duration::Gentle => 250,
            Duration::Slow => 300,
            Duration::Slower => 400,
            Duration::UltraSlow => 500,
        }
    }
}

/// CSS 风格的三次贝塞尔缓动。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

/// Fluent 的 9 条标准缓动曲线。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Curve {
    AccelerateMax,
    AccelerateMid,
    AccelerateMin,
    DecelerateMax,
    DecelerateMid,
    DecelerateMin,
    EasyEaseMax,
    EasyEase,
    Linear,
}

impl Curve {
    pub const ALL: [Curve; 9] = [
        Curve::AccelerateMax,
        Curve::AccelerateMid,
        Curve::AccelerateMin,
        Curve::DecelerateMax,
        Curve::DecelerateMid,
        Curve::DecelerateMin,
        Curve::EasyEaseMax,
        Curve::EasyEase,
        Curve::Linear,
    ];

    pub const fn bezier(self) -> CubicBezier {
        use CubicBezier as B;
        match self {
            Curve::AccelerateMax => B { x1: 0.9, y1: 0.1, x2: 1.0, y2: 0.2 },
            Curve::AccelerateMid => B { x1: 1.0, y1: 0.0, x2: 1.0, y2: 1.0 },
            Curve::AccelerateMin => B { x1: 0.8, y1: 0.0, x2: 0.78, y2: 1.0 },
            Curve::DecelerateMax => B { x1: 0.1, y1: 0.9, x2: 0.2, y2: 1.0 },
            Curve::DecelerateMid => B { x1: 0.0, y1: 0.0, x2: 0.0, y2: 1.0 },
            Curve::DecelerateMin => B { x1: 0.33, y1: 0.0, x2: 0.1, y2: 1.0 },
            Curve::EasyEaseMax => B { x1: 0.8, y1: 0.0, x2: 0.2, y2: 1.0 },
            Curve::EasyEase => B { x1: 0.33, y1: 0.0, x2: 0.67, y2: 1.0 },
            Curve::Linear => B { x1: 0.0, y1: 0.0, x2: 1.0, y2: 1.0 },
        }
    }
}

// ---------------------------------------------------------------------------
// 高度(阴影)
// ---------------------------------------------------------------------------

/// 单层阴影。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shadow {
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

impl Shadow {
    pub const NONE: Shadow = Shadow {
        offset_y: 0.0,
        blur: 0.0,
        spread: 0.0,
        color: Color::TRANSPARENT,
    };
}

/// Fluent 的双层阴影:key 定义边缘,ambient 表达距离。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Elevation {
    pub key: Shadow,
    pub ambient: Shadow,
}

impl Elevation {
    pub const NONE: Elevation = Elevation {
        key: Shadow::NONE,
        ambient: Shadow::NONE,
    };
}

/// 高度档位。数字即主阴影的模糊半径。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum ElevationLevel {
    S2,
    S4,
    S8,
    S16,
    S28,
    S64,
}

impl ElevationLevel {
    pub const ALL: [ElevationLevel; 6] = [
        ElevationLevel::S2,
        ElevationLevel::S4,
        ElevationLevel::S8,
        ElevationLevel::S16,
        ElevationLevel::S28,
        ElevationLevel::S64,
    ];

    pub const fn number(self) -> u8 {
        match self {
            ElevationLevel::S2 => 2,
            ElevationLevel::S4 => 4,
            ElevationLevel::S8 => 8,
            ElevationLevel::S16 => 16,
            ElevationLevel::S28 => 28,
            ElevationLevel::S64 => 64,
        }
    }

    /// 按明暗主题解析阴影。
    ///
    /// 低高度(2/4/8)用 key `0.5n` / ambient 同模糊、同不透明度;
    /// 高高度(16/28/64)用更深的 key 与固定的 8px ambient,对应 Fluent
    /// 的 `ShadowAmbientDarker` / `ShadowKeyDarker` 令牌。
    pub const fn resolve(self, dark: bool) -> Elevation {
        let n = self.number() as f32;
        match self {
            ElevationLevel::S2 | ElevationLevel::S4 | ElevationLevel::S8 => {
                let (ambient_a, key_a) = if dark { (0.24, 0.28) } else { (0.12, 0.14) };
                Elevation {
                    key: Shadow {
                        offset_y: 0.5 * n,
                        blur: n,
                        spread: 0.0,
                        color: Color::BLACK.alpha(key_a),
                    },
                    ambient: Shadow {
                        offset_y: 0.0,
                        blur: n,
                        spread: 0.0,
                        color: Color::BLACK.alpha(ambient_a),
                    },
                }
            }
            ElevationLevel::S16 | ElevationLevel::S28 | ElevationLevel::S64 => {
                let (ambient_a, key_a) = if dark { (0.40, 0.48) } else { (0.20, 0.24) };
                Elevation {
                    key: Shadow {
                        offset_y: 0.5 * n,
                        blur: n,
                        spread: 0.0,
                        color: Color::BLACK.alpha(key_a),
                    },
                    ambient: Shadow {
                        offset_y: 0.0,
                        blur: 8.0,
                        spread: 0.0,
                        color: Color::BLACK.alpha(ambient_a),
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_ramp_is_the_fluent_one() {
        let values: Vec<f32> = Spacing::ALL.iter().map(|s| s.px()).collect();
        assert_eq!(
            values,
            vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 24.0, 32.0]
        );
    }

    #[test]
    fn radius_scale_matches_official() {
        assert_eq!(Radius::None.px(), 0.0);
        assert_eq!(Radius::Small.px(), 2.0);
        assert_eq!(Radius::Medium.px(), 4.0);
        assert_eq!(Radius::Large.px(), 6.0);
        assert_eq!(Radius::XLarge.px(), 8.0);
        assert_eq!(Radius::X2Large.px(), 12.0);
        assert_eq!(Radius::Circular.px(), 10_000.0);
    }

    #[test]
    fn curve_keywords_match_css() {
        assert_eq!(
            Curve::EasyEase.bezier(),
            CubicBezier { x1: 0.33, y1: 0.0, x2: 0.67, y2: 1.0 }
        );
        assert_eq!(
            Curve::Linear.bezier(),
            CubicBezier { x1: 0.0, y1: 0.0, x2: 1.0, y2: 1.0 }
        );
    }

    #[test]
    fn elevation_gets_stronger_with_level() {
        for dark in [false, true] {
            let mut prev_alpha = 0u8;
            for level in ElevationLevel::ALL {
                let e = level.resolve(dark);
                assert!(e.key.blur >= 2.0);
                assert!(e.key.color.a >= prev_alpha);
                prev_alpha = e.key.color.a;
            }
        }
    }
}
