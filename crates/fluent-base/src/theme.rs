//! 主题全局与 `cx.theme()` 访问。
//!
//! 主题是 GPUI 的 global:一个 App 内唯一。切换明暗或品牌时整体替换,
//! 组件每次渲染都从 global 读取,因此不需要把颜色透传进每一层。

use fluent_tokens::{BrandRamp, ColorScheme, Theme};

use gpui::{App, Context, Global};

/// 读取当前主题。
///
/// 为 `App` 与 `Context<T>` 实现了,因此无论在渲染、事件回调还是测试里
/// 都能直接 `cx.theme()`。`Window` 不暴露 global 访问,故不实现。
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

struct ThemeGlobal(Theme);

impl Global for ThemeGlobal {}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        &self.global::<ThemeGlobal>().0
    }
}

impl<T> ActiveTheme for Context<'_, T> {
    fn theme(&self) -> &Theme {
        &self.global::<ThemeGlobal>().0
    }
}

/// 安装默认主题(light + Fluent Web 品牌)。应在打开窗口前调用一次。
///
/// 同时初始化 `gpui-base`(gpui-kit 的行为层):它需要自己的 Theme global、
/// 全局状态与浮层基础设施,输入框等控件依赖这些。
pub fn init(cx: &mut App) {
    gpui_base::init(cx);
    // Combobox 的输入框位于 Popover 触发器里,而 Popover 在触发器上下文把
    // Space/Enter 绑成 Confirm、Esc 绑成 Cancel。更具体的嵌套上下文用
    // NoAction 盖掉它们:空格回到编辑器,Enter/Esc 由 Combobox 的捕获监听
    // 处理(否则按键会在监听器之前被 Popover 消费)。
    cx.bind_keys([
        gpui::KeyBinding::new("space", gpui::NoAction, Some("Popover > ComboboxInput")),
        gpui::KeyBinding::new("enter", gpui::NoAction, Some("Popover > ComboboxInput")),
        gpui::KeyBinding::new("escape", gpui::NoAction, Some("Popover > ComboboxInput")),
        // DatePicker 的只读输入框自己处理 Enter/Space;Escape 也自己收起,
        // 避免 Popover 触发器先把按键吞掉。
        gpui::KeyBinding::new("space", gpui::NoAction, Some("Popover > DatePickerInput")),
        gpui::KeyBinding::new("enter", gpui::NoAction, Some("Popover > DatePickerInput")),
        gpui::KeyBinding::new("escape", gpui::NoAction, Some("Popover > DatePickerInput")),
        gpui::KeyBinding::new("space", gpui::NoAction, Some("Popover > TagPickerInput")),
        gpui::KeyBinding::new("enter", gpui::NoAction, Some("Popover > TagPickerInput")),
        gpui::KeyBinding::new("escape", gpui::NoAction, Some("Popover > TagPickerInput")),
    ]);
    cx.set_global(ThemeGlobal(Theme::light()));
}

/// 整体替换主题并触发重绘。
pub fn set_theme(cx: &mut App, theme: Theme) {
    cx.set_global(ThemeGlobal(theme));
    cx.refresh_windows();
}

/// 就地修改主题并触发重绘。
pub fn update_theme(cx: &mut App, update: impl FnOnce(&mut Theme)) {
    let mut theme = cx.global::<ThemeGlobal>().0;
    update(&mut theme);
    set_theme(cx, theme);
}

/// 切换明暗,保留当前品牌。
pub fn set_scheme(cx: &mut App, scheme: ColorScheme) {
    let mut theme = cx.global::<ThemeGlobal>().0;
    theme.set_scheme(scheme);
    set_theme(cx, theme);
}

/// 切换明暗。
pub fn toggle_scheme(cx: &mut App) {
    let scheme = cx.global::<ThemeGlobal>().0.scheme.toggle();
    set_scheme(cx, scheme);
}

/// 更换品牌色阶,保留明暗。
pub fn set_brand(cx: &mut App, brand: BrandRamp) {
    let mut theme = cx.global::<ThemeGlobal>().0;
    theme.set_brand(brand);
    set_theme(cx, theme);
}

/// 按操作系统外观初始化:深色系统用暗主题。
///
/// 会先做 [`init`] 的全部工作 —— 两条初始化路径不能只做一半,否则
/// `gpui-base` 的全局状态缺失,输入框一创建就 panic。
pub fn init_with_system(cx: &mut App) {
    init(cx);
    let theme = if cx.window_appearance() == gpui::WindowAppearance::Dark {
        Theme::dark()
    } else {
        Theme::light()
    };
    set_theme(cx, theme);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_tokens_stay_in_sync_after_brand_swap() {
        let mut theme = Theme::light();
        let before = theme.colors.neutral_background_1;
        theme.set_brand(BrandRamp::TEAMS);
        // 换品牌不应动 neutral。
        assert_eq!(theme.colors.neutral_background_1, before);
        assert_eq!(theme.colors.brand_background.to_hex(), "#5b5fc7");
    }
}
