---
title: Drawer
description: Drawer 从窗口边缘滑出，用来放设置或次要内容。
---

# Drawer

Drawer 从窗口边缘滑出，用来放设置或次要内容。

<WasmDemo component="drawer" />

## 用法

```rust
use fluent_components::{Drawer, DrawerPosition, DrawerSize};

Drawer::new("settings-drawer")
    .open(open)
    .position(DrawerPosition::End)
    .size(DrawerSize::Medium)
    .title("Settings")
    .separator(true)
    .child(Text::new("Drawer body"));
```

- start / end / bottom；small 320 / medium 592 / large 940 / full
- 焦点陷阱、Esc、遮罩关闭、焦点归还
- 400ms 滑入；关闭时 400ms 滑出 + 遮罩淡出后卸载
- 滑动用 inset 模拟 transform

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Drawer

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Drawer。 |
| `open` | `open: bool` | 设置抽屉的受控开合状态。 |
| `position` | `position: DrawerPosition` | 设置位置。 |
| `size` | `size: DrawerSize` | 设置尺寸。 |
| `title` | `title: impl Into<SharedString>` | 设置标题。 |
| `aria_label` | `label: impl Into<SharedString>` | 无标题时的面板读屏名称。 |
| `show_header` | `show_header: bool` | 是否渲染头部(标题 + 关闭按钮)。NavDrawer 等内容自带头部时关闭。 |
| `width` | `width: f32` | 覆盖尺寸档位的面板宽度(px)。 |
| `content_padding` | `padding: f32` | 主体内边距，默认 24。 |
| `separator` | `separator: bool` | 是否显示分隔线。 |
| `closable` | `closable: bool` | 允许关闭。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 关闭请求(遮罩点击 / Esc / 关闭按钮)。调用方据此把 open 置 false。 |
| `child` | `child: impl IntoElement` | 添加子元素。 |
| `footer` | `footer: impl IntoElement` | 脚部操作(通常是按钮)。 |

### 参数

#### DrawerPosition

停靠方向。对应 Fluent 的 position。

| 取值 | 说明 |
|---|---|
| `Start`（默认） | 位于起始侧。 |
| `End` | 位于末尾侧。 |
| `Bottom` | 从底部滑出。 |

#### DrawerSize

尺寸。对应 Fluent 的 size(small 320 / medium 592 / large 940 / full)。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |
| `Full` | 占满窗口。 |
