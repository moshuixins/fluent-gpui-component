//! # fluent-tokens
//!
//! Fluent 2 设计系统的 token 层,零依赖、可单测。
//!
//! 分层与 Fluent 一致:
//!
//! 1. **global** —— [`grey`] 的 50 档 neutral、[`BrandRamp`] 的 16 档品牌、
//!    [`palette`] 的 status 共享色。
//! 2. **alias** —— [`SemanticColors`],把 global 组合成有语义的角色
//!    (`colorNeutralBackground1` 等),一个主题一套。
//! 3. **scale** —— [`scales`] 的间距、圆角、描边、动效、高度。
//! 4. **preset** —— [`typography::TextRole`] 的文本样式组合。
//!
//! 组件应当只引用 [`Theme`] 上的值,不直接引用 global 层。

pub mod brand;
pub mod color;
pub mod grey;
pub mod palette;
pub mod scales;
pub mod theme;
pub mod typography;

pub use brand::{BrandRamp, BrandShade};
pub use color::{Color, Oklch, mix};
pub use palette::SharedPalette;
pub use scales::{
    CubicBezier, Curve, Duration, Elevation, ElevationLevel, Radius, Shadow, Spacing, StrokeWidth,
};
pub use theme::{ColorOverrides, ColorScheme, HighContrast, SemanticColors, Theme, ThemeOverrides};
pub use typography::{FontSize, FontWeight, TextRole, TextStyle};

/// 常用 re-export,方便 `use fluent_tokens::prelude::*`。
pub mod prelude {
    pub use crate::{
        BrandRamp, BrandShade, Color, ColorScheme, Radius, Spacing, StrokeWidth, TextRole, Theme,
    };
}
