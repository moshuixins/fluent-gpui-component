//! 颜色基础类型与感知色彩空间。
//!
//! [`Color`] 是 sRGB + alpha 的通用表示;[`Oklch`] 用于从单个品牌主色生成
//! 感知均匀的色阶(见 [`crate::brand`])。

use core::fmt;

/// sRGB 颜色,8 位通道 + alpha。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);

    /// 解析 `#rrggbb` / `rrggbb` / `#rrggbbaa` / `rrggbbaa`。
    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.strip_prefix('#').unwrap_or(hex);
        if !s.is_ascii() {
            return None;
        }
        let byte = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
        match s.len() {
            6 => Some(Self::rgb(byte(0)?, byte(2)?, byte(4)?)),
            8 => Some(Self::rgba(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
            _ => None,
        }
    }

    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// 按 0..=1 的不透明度生成半透明色,对应 Fluent 的 `alpha*` 令牌。
    ///
    /// 保持 `const`,因为高度令牌在 const 上下文里构造阴影色。
    pub const fn alpha(self, opacity: f32) -> Self {
        let o = if opacity < 0.0 {
            0.0
        } else if opacity > 1.0 {
            1.0
        } else {
            opacity
        };
        self.with_alpha((o * 255.0 + 0.5) as u8)
    }

    pub const fn is_opaque(self) -> bool {
        self.a == 255
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// 线性混合两个颜色,`t = 0` 返回 `a`。
///
/// **alpha 必须按预乘(premultiplied)方式插值**,否则透明色会插出脏色:
/// `transparent`(0,0,0,0)→`grey96`(245,245,245,255)直接按通道插值,中点是
/// (123,123,123,128),叠在白底上会先变暗再变亮 —— 悬停淡入看起来就是"闪"。
/// 预乘后中点是 (245,245,245,128),只会变淡,不会变暗。
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    let a_alpha = a.a as f32 / 255.0;
    let b_alpha = b.a as f32 / 255.0;
    let out_alpha = lerp(a_alpha, b_alpha);
    if out_alpha <= 0.0 {
        return Color::TRANSPARENT;
    }
    let channel = |ca: u8, cb: u8| {
        let pa = ca as f32 / 255.0 * a_alpha;
        let pb = cb as f32 / 255.0 * b_alpha;
        ((lerp(pa, pb) / out_alpha) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: (out_alpha * 255.0).round() as u8,
    }
}

/// OKLCH 感知色彩空间。`h` 单位为度,`l` 为 0..=1。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}

impl Oklch {
    pub fn from_color(color: Color) -> Self {
        let lin = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (lin(color.r), lin(color.g), lin(color.b));

        let l = 0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_993 * b;
        let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
        let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;

        let (l_, m_, s_) = (l.cbrt(), m.cbrt(), s.cbrt());

        let ok_l = 0.210_454_26 * l_ + 0.793_617_8 * m_ - 0.004_072_047 * s_;
        let ok_a = 1.977_998_5 * l_ - 2.428_592_2 * m_ + 0.450_593_7 * s_;
        let ok_b = 0.025_904_037 * l_ + 0.782_771_77 * m_ - 0.808_675_77 * s_;

        let c = (ok_a * ok_a + ok_b * ok_b).sqrt();
        let h = if c < 1e-6 {
            0.0
        } else {
            ok_b.atan2(ok_a).to_degrees().rem_euclid(360.0)
        };
        Self { l: ok_l, c, h }
    }

    /// 转回 sRGB。超出色域时对 chroma 做二分收缩,保证结果可显示。
    pub fn to_color(self) -> Color {
        let l = self.l.clamp(0.0, 1.0);
        let probe = Oklch { l, ..self };
        let chroma = if in_gamut(probe.to_linear_rgb()) {
            self.c.max(0.0)
        } else {
            let mut lo = 0.0f32;
            let mut hi = self.c.max(0.0);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if in_gamut(Oklch { c: mid, ..probe }.to_linear_rgb()) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        let (r, g, b) = Oklch { c: chroma, ..probe }.to_linear_rgb();
        Color::rgb(encode(r), encode(g), encode(b))
    }

    fn to_linear_rgb(self) -> (f32, f32, f32) {
        let h = self.h.to_radians();
        let a = self.c * h.cos();
        let b = self.c * h.sin();

        let l_ = self.l + 0.396_337_78 * a + 0.215_803_76 * b;
        let m_ = self.l - 0.105_561_346 * a - 0.063_854_17 * b;
        let s_ = self.l - 0.089_484_18 * a - 1.291_485_5 * b;

        let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);

        (
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        )
    }
}

fn in_gamut((r, g, b): (f32, f32, f32)) -> bool {
    const EPS: f32 = 1e-4;
    (-EPS..=1.0 + EPS).contains(&r)
        && (-EPS..=1.0 + EPS).contains(&g)
        && (-EPS..=1.0 + EPS).contains(&b)
}

fn encode(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let c = Color::from_hex("#0f6cbd").unwrap();
        assert_eq!(c, Color::rgb(0x0f, 0x6c, 0xbd));
        assert_eq!(c.to_hex(), "#0f6cbd");
        assert_eq!(Color::from_hex("0f6cbd80").unwrap().a, 0x80);
        assert!(Color::from_hex("#12345").is_none());
        assert!(Color::from_hex("#gggggg").is_none());
    }

    #[test]
    fn mix_uses_premultiplied_alpha() {
        // 不透明色仍按通道线性插值。
        let mid = mix(Color::BLACK, Color::WHITE, 0.5);
        assert_eq!(mid, Color::rgb(128, 128, 128));

        // 透明色 → 浅灰:中点必须是浅灰(245)而不是脏灰(123)。
        let grey96 = Color::from_hex("#f5f5f5").unwrap();
        let mid = mix(Color::TRANSPARENT, grey96, 0.5);
        assert!(
            mid.r > 240 && mid.g > 240 && mid.b > 240,
            "transparent→grey mid should stay light, got {mid}"
        );
        assert!((mid.a as i32 - 128).abs() <= 1, "alpha should be ~50%");
    }

    #[test]
    fn oklch_roundtrips_within_tolerance() {
        for hex in ["#0f6cbd", "#ffffff", "#000000", "#7f7f7f", "#c50f1f", "#107c10"] {
            let c = Color::from_hex(hex).unwrap();
            let back = Oklch::from_color(c).to_color();
            let d = (c.r as i32 - back.r as i32)
                .abs()
                .max((c.g as i32 - back.g as i32).abs())
                .max((c.b as i32 - back.b as i32).abs());
            assert!(d <= 2, "{hex} roundtrip drifted by {d}: {back}");
        }
    }

    #[test]
    fn out_of_gamut_inputs_are_clamped() {
        // L=0.97 配极高 chroma 在 sRGB 里不可能,必须被压回可见范围。
        let c = Oklch { l: 0.97, c: 0.4, h: 30.0 }.to_color();
        assert!(c.is_opaque());
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Color {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_hex())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Color {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = <std::string::String as serde::Deserialize>::deserialize(deserializer)?;
        Color::from_hex(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid color: {text}")))
    }
}
