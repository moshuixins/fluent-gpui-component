---
title: 快速开始
description: 安装 Fluent GPUI、初始化主题并渲染第一个组件。
---

# 快速开始

Fluent GPUI 分成四个 crate。按下面的顺序接入：装依赖、初始化主题、渲染组件。

| crate | 作用 |
|---|---|
| `fluent-tokens` | Fluent 2 全局色板、语义 token、字阶、圆角、阴影；零依赖 |
| `fluent-icons` | 完整 Fluent System Icons；按引用自动裁剪 |
| `fluent-base` | 主题 global、`ControlSize`、样式桥接、gpui-base 行为转导出 |
| `fluent-components` | Fluent 2 视觉组件 |

## 安装

```toml
[dependencies]
fluent-components = { git = "https://github.com/moshuixins/fluent-gpui-component" }
fluent-base = { git = "https://github.com/moshuixins/fluent-gpui-component" }
fluent-tokens = { git = "https://github.com/moshuixins/fluent-gpui-component" }
fluent-icons = { git = "https://github.com/moshuixins/fluent-gpui-component" }

gpui = { package = "gpui-fast", version = "0.1.22" }
gpui_platform = { package = "gpui-fast-platform", version = "0.1.22" }
```

`gpui-fast` 的 proc-macro 会生成 `::gpui::` 路径，**依赖名必须别名成 `gpui`**。

## 初始化

在窗口创建后调用 `init_with_system`（或 `init`），它会同时初始化 gpui-base 的输入、焦点陷阱与浮层基础设施：

```rust
use fluent_base::init_with_system;
use gpui::{App, Bounds, WindowBounds, WindowOptions, px, size};

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                init_with_system(cx);
                cx.new(|cx| AppRoot::new(window, cx))
            },
        )
        .expect("open window");
    });
}
```

::: warning 初始化顺序
不要在任何窗口存在之前调用 `init`。`gpui-base` 的输入法与快捷键注册需要窗口级状态。
:::

## 第一个组件

```rust
use fluent_components::Button;
use gpui::{Context, IntoElement, ParentElement, Render, Window, div};

struct AppRoot;

impl AppRoot {
    fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for AppRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Button::new("save")
                .label("Save changes")
                .primary()
                .on_click(|_, _, _| println!("clicked")),
        )
    }
}
```

## 下一步

- [主题](./theme)：明暗、品牌色阶、局部 token 覆盖。
- [组件目录](../components/)：按类别浏览全部组件。
- [审计](../guide/audit)：逐组件对照 Fluent v9 的差异。
