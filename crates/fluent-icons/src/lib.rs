//! Fluent System Icons，支持完整打包与按需嵌入。
//!
//! 资源来自 npm 包 `@fluentui/svg-icons@1.1.348`（MIT），构建时从
//! `assets/fluentui-svg-icons-1.1.348.tgz` 解出所需图标：
//!
//! - 默认只嵌入 [`CORE_ICONS`]（组件内部使用），二进制不会带上完整图标集；
//! - `--features full` 或 `FLUENT_ICONS=all` 嵌入完整 3025 个名称；
//! - `FLUENT_ICONS=checkmark,add,arrow_left` 追加指定图标（下划线或连字符均可）；
//! - `FLUENT_ICONS_FILE=icons.txt` 从文件读取，每行一个名称。
//!
//! 名称对应的关联常量只在已嵌入时生成；未嵌入的图标请通过
//! [`IconName::from_name`] 得到 `None`，或在构建时加入选择列表。
//!
//! ```ignore
//! use fluent_icons::IconName;
//!
//! let check = IconName::Checkmark;
//! assert!(check.asset(20.0, false).is_some());
//! ```

/// 组件内部始终包含的核心图标。
pub const CORE_ICONS: &[&str] = &[
    "checkmark",
    "dismiss",
    "chevron_down",
    "chevron_up",
    "chevron_left",
    "chevron_right",
    "more_horizontal",
    "search",
    "info",
    "warning",
    "error_circle",
    "checkmark_circle",
    "clock",
    "subtract",
    "arrow_right",
    "question",
    "calendar",
];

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

/// Fluent 图标名称。
///
/// 已嵌入的图标同时提供 CamelCase 关联常量（如 `IconName::Checkmark`）；
/// 未嵌入的名称无法构造，避免运行期静默渲染空白。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IconName(&'static str);

impl IconName {
    /// 原始 Fluent 名称，例如 `"chevron_down"`。
    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// 按名称查找已嵌入的图标。
    ///
    /// 名称必须是 `'static`，这样 [`IconName`] 可以保持 `Copy` 且不分配。
    pub fn from_name(name: &'static str) -> Option<Self> {
        icon_entry(name).map(|_| Self(name))
    }

    /// 所有已嵌入图标，按名称排序。
    pub fn names() -> impl Iterator<Item = Self> {
        ICONS.iter().map(|(name, _)| Self(name))
    }

    /// 取最接近请求尺寸/样式的 SVG 数据。
    ///
    /// 优先精确尺寸与样式，其次同尺寸的其他样式，再按尺寸距离回退。
    pub fn asset_style(self, size: f32, style: IconStyle) -> Option<&'static [u8]> {
        let entries = icon_entry(self.0)?;
        let requested = size.round().clamp(1.0, u16::MAX as f32) as u16;
        pick_asset(entries, requested, style.code())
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

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

fn icon_entry(name: &str) -> Option<IconAssets> {
    ICONS
        .binary_search_by_key(&name, |(icon_name, _)| *icon_name)
        .ok()
        .map(|index| ICONS[index].1)
}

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
    fn core_icons_are_embedded() {
        for name in CORE_ICONS {
            let icon = IconName::from_name(name)
                .unwrap_or_else(|| panic!("core icon {name} should be embedded"));
            let data = icon
                .asset(20.0, false)
                .unwrap_or_else(|| panic!("{name} should have a regular asset"));
            assert!(data.starts_with(b"<svg"), "{name} is not an SVG");
            assert!(
                icon.asset(20.0, true).is_some(),
                "{name} should have filled"
            );
        }
    }

    #[test]
    fn nearest_size_falls_back() {
        let icon = IconName::from_name("checkmark").expect("checkmark");
        assert!(icon.asset(18.0, false).is_some());
        assert!(icon.asset(999.0, false).is_some());
    }

    #[cfg(feature = "full")]
    #[test]
    fn full_set_includes_non_core_icons() {
        assert!(IconName::names().count() >= 3000);
        assert!(IconName::Add.asset(20.0, false).is_some());
        assert!(
            IconName::Checkmark
                .asset_style(20.0, IconStyle::Color)
                .is_some()
        );
    }

    #[test]
    fn unknown_icon_is_not_embedded() {
        assert!(IconName::from_name("definitely_not_a_fluent_icon").is_none());
    }

    #[test]
    fn on_demand_icons_respect_selection() {
        let selected = std::env::var("FLUENT_ICONS").unwrap_or_default();
        let full = cfg!(feature = "full") || selected.split(',').any(|name| name.trim() == "all");
        let requested = selected
            .split(',')
            .any(|name| name.trim().replace('-', "_") == "add");
        if full || requested {
            assert!(IconName::from_name("add").is_some());
        } else {
            assert!(
                IconName::from_name("add").is_none(),
                "add must not be embedded unless selected"
            );
        }
    }
}
