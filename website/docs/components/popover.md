---
title: Popover
description: Popover 是挂在触发器旁边的浮层，点击或悬停都可以打开。
---

# Popover

Popover 是挂在触发器旁边的浮层，点击或悬停都可以打开。

<WasmDemo component="popover" />

## 用法

```rust
use fluent_components::{Button, Popover, PopoverAppearance};

Popover::new("settings-popover")
    .appearance(PopoverAppearance::Normal)
    .with_arrow(true)
    .trigger(|open, _, _| {
        Button::new("settings")
            .label(if open { "Close" } else { "Open" })
            .into_any_element()
    })
    .content(|_, _| Text::new("Popover content").into_any_element());
```

- 4px 圆角、1px 透明描边、shadow16、6/8px 箭头
- trigger 点击、Esc、外部点击关闭；受控/非受控 250ms 淡出
- `size` 12/16/20、`padding`、`offset`、`anchor`
- 无 transform：10px 位移入场不可实现，改为淡入

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Popover

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 Popover。 |
| `trigger` | `build: impl FnOnce(bool, &Window, &App) -> AnyElement + 'static` | 触发器。open 是当前开合状态，可用来让按钮呈现选中态。 |
| `content` | `build: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static` | 设置内容。 |
| `offset` | `offset: f32` | 设置浮层偏移。 |
| `anchor` | `anchor: Anchor` | 弹层相对触发器的锚点(子菜单用 Anchor::RightCenter)。 |
| `appearance` | `appearance: PopoverAppearance` | 面板配色 normal / inverted / brand。 |
| `with_arrow` | `with_arrow: bool` | 面板朝向触发器的一侧显示箭头。 |
| `size` | `size: PopoverSize` | 面板内边距档位。对应 Fluent PopoverSurface 的 size。 |
| `on_open_change` | `handler: impl Fn(&bool, &mut Window, &mut App)` | 开合状态变化回调(鼠标点击触发器、Esc、外部点击都会触发)。 |
| `padding` | `padding: f32` | 直接指定内边距(覆盖 size)。菜单面板用 4px。 |
| `track_focus` | `handle: &FocusHandle` | 打开时把焦点移到这个句柄(通常是面板里的列表/第一个控件)。 |
| `open` | `open: bool` | 设置浮层的受控开合状态。 |
| `default_open` | `open: bool` | 设置浮层初始是否打开。 |

### 参数

#### PopoverSize

面板尺寸。对应 Fluent PopoverSurface 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### PopoverAppearance

面板配色。对应 PopoverSurface 的 appearance。

| 取值 | 说明 |
|---|---|
| `Normal`（默认） | 普通外观。 |
| `Inverted` | 反色外观。 |
| `Brand` | 品牌色。 |
