//! 主题全局与 `cx.theme()` 访问。
//!
//! 主题是 GPUI 的 global:一个 App 内唯一。切换明暗或品牌时整体替换,
//! 组件每次渲染都从 global 读取,因此不需要把颜色透传进每一层。

use fluent_tokens::typography::{
    FONT_SIZE_BASE_200, FONT_SIZE_BASE_300, FONT_SIZE_BASE_400, FONT_SIZE_BASE_500,
    FONT_SIZE_BASE_600, FontSize,
};
use fluent_tokens::{BrandRamp, ColorScheme, Radius, Spacing, Theme};

use gpui::{App, Context, FontWeight, Global, px};
use gpui_base::input::CursorBlink;
use gpui_base::{
    ColorTokens, PlotTheme, RadiusTokens, ResizableTheme, ScrollbarTheme, ShadowTokens,
    SpacingTokens, TextStyleToken, ThemeAppearance, TypographyTokens,
};

use crate::ColorExt as _;

/// 读取当前主题。
///
/// 为 `App` 与 `Context<T>` 实现了,因此无论在渲染、事件回调还是测试里
/// 都能直接 `cx.theme()`。`Window` 不暴露 global 访问,故不实现。
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

struct ThemeGlobal(Theme);

impl Global for ThemeGlobal {}

/// gpui-base 自带的组件级主题覆盖（滚动条、可调整面板、图表、光标闪烁）。
///
/// 这些不属于 Fluent token，但基础部件会读取它们；设置后会在每次
/// `set_theme` 时重新投影，不会因切换明暗/品牌而丢失。
#[derive(Clone, Default)]
pub struct BaseThemeOverrides {
    pub scrollbar: Option<ScrollbarTheme>,
    pub resizable: Option<ResizableTheme>,
    pub plot: Option<PlotTheme>,
    pub cursor_blink: Option<CursorBlink>,
}

impl BaseThemeOverrides {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_scrollbar(mut self, scrollbar: ScrollbarTheme) -> Self {
        self.scrollbar = Some(scrollbar);
        self
    }

    pub fn with_resizable(mut self, resizable: ResizableTheme) -> Self {
        self.resizable = Some(resizable);
        self
    }

    pub fn with_plot(mut self, plot: PlotTheme) -> Self {
        self.plot = Some(plot);
        self
    }

    pub fn with_cursor_blink(mut self, cursor_blink: CursorBlink) -> Self {
        self.cursor_blink = Some(cursor_blink);
        self
    }

    fn apply_to(&self, base: &mut gpui_base::Theme) {
        if let Some(scrollbar) = self.scrollbar.clone() {
            base.scrollbar = scrollbar;
        }
        if let Some(resizable) = self.resizable {
            base.resizable = resizable;
        }
        if let Some(plot) = self.plot.clone() {
            base.plot = plot;
        }
        if let Some(cursor_blink) = self.cursor_blink {
            base.cursor_blink = cursor_blink;
        }
    }
}

struct BaseThemeOverridesGlobal(BaseThemeOverrides);

impl Global for BaseThemeOverridesGlobal {}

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
    let theme = Theme::light();
    sync_base_theme(cx, &theme);
    cx.set_global(ThemeGlobal(theme));
}

/// 整体替换主题并触发重绘。
pub fn set_theme(cx: &mut App, theme: Theme) {
    sync_base_theme(cx, &theme);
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

/// 把 Fluent 主题投影到 gpui-base 的通用 token。
///
/// gpui-base 自己维护一个 `Theme` global（scrollbar、text selection、resizable
/// 等基础部件读取它）。这里把 Fluent 语义色映射到它的通用角色，避免暗色/
/// 品牌/高对比主题下基础部件仍停留在默认浅色。
fn sync_base_theme(cx: &mut App, theme: &Theme) {
    let mut base = base_theme_for(theme);
    if let Some(overrides) = cx.try_global::<BaseThemeOverridesGlobal>() {
        overrides.0.apply_to(&mut base);
    }
    cx.set_global(base);
}

/// 设置 gpui-base 组件级主题覆盖，并重新投影当前 Fluent 主题。
pub fn set_base_theme_overrides(cx: &mut App, overrides: BaseThemeOverrides) {
    cx.set_global(BaseThemeOverridesGlobal(overrides));
    if let Some(theme) = cx.try_global::<ThemeGlobal>().map(|global| global.0) {
        sync_base_theme(cx, &theme);
        cx.refresh_windows();
    }
}

/// 读取当前的 gpui-base 组件级主题覆盖。
pub fn base_theme_overrides(cx: &App) -> BaseThemeOverrides {
    cx.try_global::<BaseThemeOverridesGlobal>()
        .map(|global| global.0.clone())
        .unwrap_or_default()
}

fn base_theme_for(theme: &Theme) -> gpui_base::Theme {
    let mut base = gpui_base::Theme::default();
    base.appearance = if theme.is_dark() {
        ThemeAppearance::Dark
    } else {
        ThemeAppearance::Light
    };

    let c = theme.colors;
    let mut colors = if theme.is_dark() {
        ColorTokens::dark()
    } else {
        ColorTokens::light()
    };
    colors.background = c.neutral_background_1.hsla();
    colors.foreground = c.neutral_foreground_1.hsla();
    colors.surface = c.neutral_background_1.hsla();
    colors.surface_foreground = c.neutral_foreground_1.hsla();
    colors.primary = c.brand_background.hsla();
    colors.primary_foreground = c.neutral_foreground_on_brand.hsla();
    colors.secondary = c.neutral_background_3.hsla();
    colors.secondary_foreground = c.neutral_foreground_1.hsla();
    colors.muted = c.neutral_background_2.hsla();
    colors.muted_foreground = c.neutral_foreground_3.hsla();
    colors.accent = c.brand_background_2.hsla();
    colors.accent_foreground = c.neutral_foreground_1.hsla();
    colors.destructive = c.danger_background.hsla();
    colors.destructive_foreground = c.neutral_foreground_on_brand.hsla();
    colors.border = c.neutral_stroke_1.hsla();
    colors.input = c.neutral_stroke_1.hsla();
    colors.ring = c.stroke_focus_2.hsla();
    colors.selection = c.text_selection(theme.is_high_contrast()).hsla();
    base.tokens.colors = colors;

    let mut radius = RadiusTokens::default();
    radius.none = px(0.0);
    radius.sm = px(theme.radius(Radius::Small));
    radius.md = px(theme.radius(Radius::Medium));
    radius.lg = px(theme.radius(Radius::Large));
    radius.xl = px(theme.radius(Radius::XLarge));
    radius.full = px(theme.radius(Radius::Circular));
    base.tokens.radius = radius;

    let mut spacing = SpacingTokens::default();
    spacing.xxs = px(Spacing::XXS.px());
    spacing.xs = px(Spacing::XS.px());
    spacing.sm = px(Spacing::S.px());
    spacing.md = px(Spacing::M.px());
    spacing.lg = px(Spacing::L.px());
    spacing.xl = px(Spacing::XL.px());
    spacing.xxl = px(Spacing::XXL.px());
    base.tokens.spacing = spacing;

    let mut typography = TypographyTokens::default();
    typography.sans = theme.font_family.into();
    typography.mono = theme.mono_family.into();
    typography.xs = text_style(FONT_SIZE_BASE_200);
    typography.sm = text_style(FONT_SIZE_BASE_300);
    typography.md = text_style(FONT_SIZE_BASE_400);
    typography.lg = text_style(FONT_SIZE_BASE_500);
    typography.xl = text_style(FONT_SIZE_BASE_600);
    typography.mono_md = text_style(FONT_SIZE_BASE_300);
    base.tokens.typography = typography;

    base.tokens.shadow = ShadowTokens::elevations(theme.colors.shadow_key.hsla());
    base
}

fn text_style(font: FontSize) -> TextStyleToken {
    let mut token = TextStyleToken::default();
    token.size = px(font.size);
    token.line_height = px(font.line_height);
    token.weight = FontWeight::NORMAL;
    token
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_theme_follows_fluent_palette() {
        let fluent = Theme::dark();
        let base = base_theme_for(&fluent);
        assert_eq!(base.appearance, ThemeAppearance::Dark);
        assert_eq!(
            base.tokens.colors.background,
            fluent.colors.neutral_background_1.hsla()
        );
        assert_eq!(
            base.tokens.colors.primary,
            fluent.colors.brand_background.hsla()
        );
        assert_eq!(
            base.tokens.colors.selection,
            fluent.colors.text_selection(false).hsla()
        );
    }

    #[test]
    fn base_theme_honors_radius_and_fonts() {
        let fluent = Theme::light()
            .with_radius_scale(0.0)
            .with_font_family("Test Sans")
            .with_mono_family("Test Mono");
        let base = base_theme_for(&fluent);
        assert_eq!(base.tokens.radius.md.as_f32(), 0.0);
        assert_eq!(base.tokens.typography.sans.as_ref(), "Test Sans");
        assert_eq!(base.tokens.typography.mono.as_ref(), "Test Mono");
        assert_eq!(base.tokens.typography.md.size.as_f32(), 16.0);
    }

    #[test]
    fn base_theme_high_contrast_uses_opaque_selection() {
        let fluent = Theme::high_contrast(fluent_tokens::HighContrast::Black);
        let base = base_theme_for(&fluent);
        assert_eq!(base.appearance, ThemeAppearance::Dark);
        assert_eq!(
            base.tokens.colors.selection,
            fluent.colors.text_selection(true).hsla()
        );
        assert_eq!(base.tokens.colors.selection.a, 1.0);
    }

    #[test]
    fn base_component_overrides_apply() {
        let mut base = base_theme_for(&Theme::light());
        let handle = gpui::hsla(0.6, 0.5, 0.5, 1.0);
        let mut resizable = ResizableTheme::default();
        resizable.handle = Some(handle);
        let overrides = BaseThemeOverrides::new()
            .with_scrollbar(ScrollbarTheme::new().with_mode(gpui_base::ScrollbarMode::Hover))
            .with_resizable(resizable)
            .with_cursor_blink(CursorBlink::steady());
        overrides.apply_to(&mut base);
        assert_eq!(base.scrollbar.mode(), gpui_base::ScrollbarMode::Hover);
        assert_eq!(base.resizable.handle, Some(handle));
        assert_eq!(base.cursor_blink, CursorBlink::steady());
    }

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
