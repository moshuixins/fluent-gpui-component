//! Fluent System Icons，完整打包、按链接引用自动裁剪。
//!
//! 资源来自 npm 包 `@fluentui/svg-icons@1.1.348`（MIT）。构建时为每个
//! 图标生成独立的 `include_bytes!` 函数，并由对应的 `IconName` 常量引用：
//!
//! ```ignore
//! let icon = IconName::Checkmark;          // 引用哪个常量
//! let svg = icon.asset(20.0, false);        // 只有这个图标的数据被链接
//! ```
//!
//! 未在代码中引用的 `IconName` 常量不会被最终二进制保留，由链接器的
//! dead-code elimination 自动裁剪；不需要维护图标白名单或构建参数。
//! 3025 个名称、约 2.1 万个 regular/filled/color SVG 都可直接使用。
//!
//! 注意：裁剪发生在最终链接阶段；`fluent-icons` 本身仍会编译全部资源。

use std::fmt;
use std::hash::{Hash, Hasher};

/// 图标样式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum IconStyle {
    /// 线性图标，可用 `text_color` 着色。
    #[default]
    Regular,
    /// 实心图标，可用 `text_color` 着色。
    Filled,
    /// 彩色插画图标，保留自身颜色，不参与着色。
    Color,
}

impl IconStyle {
    const fn code(self) -> u8 {
        match self {
            IconStyle::Regular => 0,
            IconStyle::Filled => 1,
            IconStyle::Color => 2,
        }
    }
}

/// Fluent 图标。
///
/// 每个图标是对应的 CamelCase 常量，例如 `IconName::Checkmark`、
/// `IconName::Add`、`IconName::ArrowLeft`。
#[derive(Clone, Copy)]
pub struct IconName {
    name: &'static str,
    assets: fn() -> IconAssets,
}

impl IconName {
    /// 原始 Fluent 名称，例如 `"chevron_down"`。
    pub const fn as_str(self) -> &'static str {
        self.name
    }

    /// 取最接近请求尺寸/样式的 SVG 数据。
    ///
    /// 优先精确尺寸与样式，其次同尺寸的其他样式，再按尺寸距离回退。
    pub fn asset_style(self, size: f32, style: IconStyle) -> Option<&'static [u8]> {
        let requested = size.round().clamp(1.0, u16::MAX as f32) as u16;
        pick_asset((self.assets)(), requested, style.code())
    }

    /// 便捷方法：regular / filled。
    pub fn asset(self, size: f32, filled: bool) -> Option<&'static [u8]> {
        self.asset_style(
            size,
            if filled {
                IconStyle::Filled
            } else {
                IconStyle::Regular
            },
        )
    }
}

impl PartialEq for IconName {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for IconName {}

impl Hash for IconName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl fmt::Debug for IconName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "IconName({})", self.name)
    }
}

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

fn pick_asset(entries: IconAssets, requested: u16, style: u8) -> Option<&'static [u8]> {
    if let Some((_, _, data)) = entries
        .iter()
        .find(|(size, entry_style, _)| *size == requested && *entry_style == style)
    {
        return Some(data);
    }
    if let Some((_, _, data)) = entries
        .iter()
        .find(|(size, entry_style, _)| *size == requested && *entry_style != style)
    {
        return Some(data);
    }
    let mut best_same_style: Option<(u16, &'static [u8])> = None;
    let mut best_any: Option<(u16, &'static [u8])> = None;
    for (size, entry_style, data) in entries {
        let distance = size.abs_diff(requested);
        if best_any.is_none_or(|(best, _)| distance <= best) {
            best_any = Some((distance, data));
        }
        if *entry_style == style && best_same_style.is_none_or(|(best, _)| distance <= best) {
            best_same_style = Some((distance, data));
        }
    }
    best_same_style.or(best_any).map(|(_, data)| data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_available() {
        for icon in [
            IconName::Checkmark,
            IconName::Add,
            IconName::Calendar,
            IconName::People,
        ] {
            let data = icon
                .asset(20.0, false)
                .unwrap_or_else(|| panic!("{} should have a regular asset", icon.as_str()));
            assert!(data.starts_with(b"<svg"), "{} is not an SVG", icon.as_str());
            assert!(icon.asset(20.0, true).is_some());
        }
        assert!(
            IconName::Checkmark
                .asset_style(20.0, IconStyle::Color)
                .is_some()
        );
    }

    #[test]
    fn nearest_size_falls_back() {
        assert!(IconName::Checkmark.asset(18.0, false).is_some());
        assert!(IconName::Checkmark.asset(999.0, false).is_some());
    }

    #[test]
    fn name_and_equality_are_stable() {
        assert_eq!(IconName::ChevronDown.as_str(), "chevron_down");
        assert_eq!(IconName::Checkmark, IconName::Checkmark);
        assert_ne!(IconName::Checkmark, IconName::Dismiss);
    }
}
