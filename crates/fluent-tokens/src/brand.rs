//! 品牌色阶。
//!
//! Fluent 2 的整套主题由品牌色阶驱动:换一个品牌色,neutral 与 status 不变,
//! 只有 brand 档位及其派生的 alias 值改变。
//!
//! 档位固定为 16 级 `10`…`160`,与 Fluent 命名一致;`80` 是品牌"读音档",
//! 默认 Web 品牌 `#0F6CBD` 就落在这一级。

use crate::color::{Color, Oklch};

/// 品牌色阶档位。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[repr(u8)]
pub enum BrandShade {
    S10 = 0,
    S20 = 1,
    S30 = 2,
    S40 = 3,
    S50 = 4,
    S60 = 5,
    S70 = 6,
    S80 = 7,
    S90 = 8,
    S100 = 9,
    S110 = 10,
    S120 = 11,
    S130 = 12,
    S140 = 13,
    S150 = 14,
    S160 = 15,
}

impl BrandShade {
    pub const ALL: [BrandShade; 16] = [
        BrandShade::S10,
        BrandShade::S20,
        BrandShade::S30,
        BrandShade::S40,
        BrandShade::S50,
        BrandShade::S60,
        BrandShade::S70,
        BrandShade::S80,
        BrandShade::S90,
        BrandShade::S100,
        BrandShade::S110,
        BrandShade::S120,
        BrandShade::S130,
        BrandShade::S140,
        BrandShade::S150,
        BrandShade::S160,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// 令牌名里的数值,如 `S80` → `80`。
    pub const fn value(self) -> u16 {
        (self as u16 + 1) * 10
    }
}

/// 一组 16 档品牌色阶。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BrandRamp {
    colors: [Color; 16],
}

impl BrandRamp {
    /// Fluent 2 Web 默认品牌(brandWeb,key `#0F6CBD`)。
    pub const WEB: Self = Self {
        colors: [
            Color::rgb(0x06, 0x17, 0x24), // 10
            Color::rgb(0x08, 0x23, 0x38), // 20
            Color::rgb(0x0a, 0x2e, 0x4a), // 30
            Color::rgb(0x0c, 0x3b, 0x5e), // 40
            Color::rgb(0x0e, 0x47, 0x75), // 50
            Color::rgb(0x0f, 0x54, 0x8c), // 60
            Color::rgb(0x11, 0x5e, 0xa3), // 70
            Color::rgb(0x0f, 0x6c, 0xbd), // 80 ← key
            Color::rgb(0x28, 0x86, 0xde), // 90
            Color::rgb(0x47, 0x9e, 0xf5), // 100
            Color::rgb(0x62, 0xab, 0xf5), // 110
            Color::rgb(0x77, 0xb7, 0xf7), // 120
            Color::rgb(0x96, 0xc6, 0xfa), // 130
            Color::rgb(0xb4, 0xd6, 0xfa), // 140
            Color::rgb(0xcf, 0xe4, 0xfa), // 150
            Color::rgb(0xeb, 0xf3, 0xfc), // 160
        ],
    };

    /// Microsoft Teams 品牌(brandTeams)。
    pub const TEAMS: Self = Self {
        colors: [
            Color::rgb(0x2b, 0x2b, 0x40),
            Color::rgb(0x2f, 0x2f, 0x4a),
            Color::rgb(0x33, 0x33, 0x57),
            Color::rgb(0x38, 0x39, 0x66),
            Color::rgb(0x3d, 0x3e, 0x78),
            Color::rgb(0x44, 0x47, 0x91),
            Color::rgb(0x4f, 0x52, 0xb2),
            Color::rgb(0x5b, 0x5f, 0xc7),
            Color::rgb(0x75, 0x79, 0xeb),
            Color::rgb(0x7f, 0x85, 0xf5),
            Color::rgb(0x92, 0x99, 0xf7),
            Color::rgb(0xaa, 0xb1, 0xfa),
            Color::rgb(0xb6, 0xbc, 0xfa),
            Color::rgb(0xc5, 0xcb, 0xfa),
            Color::rgb(0xdc, 0xe0, 0xfa),
            Color::rgb(0xe8, 0xeb, 0xfa),
        ],
    };

    /// Microsoft Office / Microsoft 365 品牌(brandOffice)。
    pub const OFFICE: Self = Self {
        colors: [
            Color::rgb(0x29, 0x13, 0x0b),
            Color::rgb(0x4d, 0x24, 0x15),
            Color::rgb(0x79, 0x20, 0x00),
            Color::rgb(0x99, 0x48, 0x2b),
            Color::rgb(0xa5, 0x2c, 0x00),
            Color::rgb(0xc3, 0x34, 0x00),
            Color::rgb(0xe0, 0x6a, 0x3f),
            Color::rgb(0xd8, 0x3b, 0x01),
            Color::rgb(0xdd, 0x4f, 0x1b),
            Color::rgb(0xfe, 0x79, 0x48),
            Color::rgb(0xff, 0x86, 0x5a),
            Color::rgb(0xff, 0x99, 0x73),
            Color::rgb(0xe8, 0x82, 0x5d),
            Color::rgb(0xff, 0xb4, 0x98),
            Color::rgb(0xf4, 0xbe, 0xaa),
            Color::rgb(0xf9, 0xdc, 0xd1),
        ],
    };

    pub const fn from_colors(colors: [Color; 16]) -> Self {
        Self { colors }
    }

    pub const fn get(&self, shade: BrandShade) -> Color {
        self.colors[shade.index()]
    }

    pub const fn colors(&self) -> &[Color; 16] {
        &self.colors
    }

    /// 品牌主色(80 档)。
    pub const fn key(&self) -> Color {
        self.colors[7]
    }

    /// 由任意品牌主色生成 16 档色阶,key 落在 80 档。
    ///
    /// 明度阶梯使用固定的感知曲线(OKLCH 的 `L`),色相取自 key,饱和度在
    /// 两端收敛:这样无论品牌色是鲜艳还是灰暗,得到的 16 档都保持可读的
    /// 明暗层次 —— 这是换品牌不需要重画组件的前提。
    pub fn from_key(key: Color) -> Self {
        let base = Oklch::from_color(key);

        // 固定的明度阶梯:暗端 0.17 → 亮端 0.94,80 档约在 0.527。
        const L_MIN: f32 = 0.17;
        const L_MAX: f32 = 0.94;
        const KEY_INDEX: f32 = 7.0;

        let base_l = |i: f32| L_MIN + (L_MAX - L_MIN) * (i / 15.0);
        // 让阶梯尽量经过 key 的实际明度,但限制平移量,避免极端品牌色把
        // 整个阶梯推成一片死黑或死白。
        let shift = (base.l - base_l(KEY_INDEX)).clamp(-0.10, 0.10);

        let mut colors = [Color::BLACK; 16];
        for (i, slot) in colors.iter_mut().enumerate() {
            let i_f = i as f32;
            let l = (base_l(i_f) + shift).clamp(0.02, 0.99);

            let d = (i_f - KEY_INDEX) / 8.0;
            let falloff = (1.0 - 0.62 * d.abs().powf(1.35)).max(0.06);
            let c = base.c * falloff;

            *slot = Oklch {
                l,
                c,
                h: base.h,
            }
            .to_color();
        }
        Self { colors }
    }

    pub fn from_key_hex(hex: &str) -> Option<Self> {
        Color::from_hex(hex).map(Self::from_key)
    }
}

impl Default for BrandRamp {
    fn default() -> Self {
        Self::WEB
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: &Color) -> u32 {
        c.r as u32 + c.g as u32 + c.b as u32
    }

    #[test]
    fn official_ramps_span_dark_to_light() {
        // 官方 ramp 并非逐档严格递增:brandOffice 的 40→50 档(#99482b→#a52c00)
        // 亮度有回退,这是 Fluent 原始数据。因此这里只断言整体跨度。
        for ramp in [BrandRamp::WEB, BrandRamp::TEAMS, BrandRamp::OFFICE] {
            let first = ramp.get(BrandShade::S10);
            let last = ramp.get(BrandShade::S160);
            assert!(
                luminance(&first) < luminance(&last),
                "ramp must span dark to light: {} -> {}",
                first,
                last
            );
        }
    }

    #[test]
    fn web_and_teams_are_strictly_monotonic() {
        for ramp in [BrandRamp::WEB, BrandRamp::TEAMS] {
            for w in ramp.colors().windows(2) {
                assert!(
                    luminance(&w[0]) < luminance(&w[1]),
                    "ramp must lighten from 10 to 160: {} -> {}",
                    w[0],
                    w[1]
                );
            }
        }
    }

    #[test]
    fn web_key_is_fluent_blue() {
        assert_eq!(BrandRamp::WEB.key().to_hex(), "#0f6cbd");
    }

    #[test]
    fn generated_ramp_is_monotonic_and_near_key() {
        for hex in ["#0f6cbd", "#5b5fc7", "#d83b01", "#107c10", "#808080"] {
            let key = Color::from_hex(hex).unwrap();
            let ramp = BrandRamp::from_key(key);
            for w in ramp.colors().windows(2) {
                assert!(
                    luminance(&w[0]) <= luminance(&w[1]),
                    "{hex} ramp not monotonic"
                );
            }
            let generated = ramp.key();
            let drift = (generated.r as i32 - key.r as i32)
                .abs()
                .max((generated.g as i32 - key.g as i32).abs())
                .max((generated.b as i32 - key.b as i32).abs());
            assert!(drift <= 40, "{hex} key drifted by {drift} -> {generated}");
        }
    }

    #[test]
    fn shade_values_match_token_names() {
        assert_eq!(BrandShade::S10.value(), 10);
        assert_eq!(BrandShade::S160.value(), 160);
        assert_eq!(BrandShade::S80.index(), 7);
    }
}
