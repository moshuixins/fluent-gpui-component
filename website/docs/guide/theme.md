---
title: 主题
description: Fluent 2 主题、品牌色阶、局部 token 覆盖与组件级基础主题。
---

# 主题

主题是 GPUI 的 App global。`set_theme` 会整体替换主题、同步投影到 gpui-base 的通用 token，并刷新窗口。

## 内置主题

```rust
use fluent_base::{set_theme, toggle_scheme, update_theme};
use fluent_tokens::{BrandRamp, Color, HighContrast, Theme};

set_theme(cx, Theme::light());
set_theme(cx, Theme::dark());
set_theme(cx, Theme::high_contrast(HighContrast::Black));

// 品牌预设
set_theme(cx, Theme::teams_light_theme());
set_theme(cx, Theme::web_dark_theme());

// 从品牌主色生成 16 档色阶
let brand = BrandRamp::from_key(Color::rgb(0x8b, 0x2f, 0xd8));
set_theme(cx, Theme::create_light_theme(brand));

toggle_scheme(cx);                         // 明暗切换，保留品牌
update_theme(cx, |theme| theme.radius_scale = 0.0);
```

高对比主题下切换品牌会保留系统色；显式切换明暗会退出高对比模式。

## 局部覆盖

`ThemeOverrides` 只修改提供的 token，其余沿用基础主题：

```rust
use fluent_tokens::{Color, ColorOverrides, Theme, ThemeOverrides};

let theme = Theme::dark().with_overrides(&ThemeOverrides {
    colors: ColorOverrides {
        brand_background: Some(Color::rgb(0x8b, 0x2f, 0xd8)),
        ..ColorOverrides::default()
    },
    font_family: Some("Segoe UI Variable Text"),
    numeric_family: Some("Cascadia Mono"),
    radius_scale: Some(0.5),
    control_height: Some(40.0),
    ..ThemeOverrides::default()
});

set_theme(cx, theme);
```

`ThemeOverrides` 支持：

- `scheme` / `brand`
- 全部 105 个 Fluent 语义色
- base / monospace / numeric 三个字体族
- `radius_scale`、`control_height`

## 字体

```rust
let theme = Theme::light()
    .with_font_family("Segoe UI Variable Text")
    .with_mono_family("Cascadia Code")
    .with_numeric_family("Bahnschrift");
```

`Text` 的 `TextFont::Base/Monospace/Numeric` 都从主题读取。

## gpui-base 组件主题

滚动条、可调整面板、图表与光标闪烁由 gpui-base 自己维护。通过 `BaseThemeOverrides` 覆盖，切换明暗/品牌后仍然保留：

```rust
use fluent_base::{
    set_base_theme_overrides, BaseThemeOverrides, CursorBlink,
    ScrollbarMode, ScrollbarTheme,
};

set_base_theme_overrides(
    cx,
    BaseThemeOverrides::new()
        .with_scrollbar(ScrollbarTheme::new().with_mode(ScrollbarMode::Hover))
        .with_cursor_blink(CursorBlink::steady()),
);
```

## 序列化

启用 `serde` feature 后，`Theme` / `ThemeOverrides` 可以直接 JSON 往返；颜色序列化为 `#rrggbb[aa]`：

```toml
fluent-tokens = { git = "...", features = ["serde"] }
```

```rust
let json = serde_json::to_string(&theme)?;
let restored: Theme = serde_json::from_str(&json)?;
```

反序列化的字体名会 intern 为进程级字符串，以保持 `Theme: Copy`。

::: info 全局主题
gpui 主题是 App global，不支持子树级 `ThemeProvider`；`dir=rtl` 镜像布局也尚未实现。
:::
