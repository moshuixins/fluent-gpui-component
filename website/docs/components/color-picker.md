---
title: ColorPicker
description: ColorPicker 用来选颜色，点开色块后显示可选的色板和滑块。
---

# ColorPicker

ColorPicker 用来选颜色，点开色块后显示可选的色板和滑块。

<WasmDemo component="color-picker" />

::: info 相关
示例里也用到 SwatchPicker。
:::

## 用法

```rust
use fluent_components::{ColorPicker, ColorSwatch, SwatchPicker};
use gpui::hsla;

ColorPicker::new("accent").default_value(hsla(0.58, 0.7, 0.45, 1.0));
ColorSwatch::new("red", hsla(0.0, 0.8, 0.5, 1.0)).selected(true);
SwatchPicker::new("palette")
    .colors([hsla(0.0, 0.8, 0.5, 1.0), hsla(0.6, 0.8, 0.5, 1.0)])
    .selected(hsla(0.6, 0.8, 0.5, 1.0));
```

`ColorPicker` 复用 gpui-base ColorPickerState；弹层复用 Popover。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### ColorPicker

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 ColorPicker。 |
| `value` | `value: Hsla` | 设置受控颜色。 |
| `default_value` | `value: Hsla` | 设置初始颜色。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `size` | `size: ColorPickerSize` | 设置尺寸。 |
| `shape` | `shape: ColorSwatchShape` | 设置形状。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_color_change` | `handler: impl Fn(Option<Hsla>, &mut Window, &mut App)` | 颜色变化回调。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |

#### ColorSwatch

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`color: Hsla` | 创建 ColorSwatch。 |
| `selected` | `selected: bool` | 设置选中项。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `size` | `size: ColorSwatchSize` | 设置尺寸。 |
| `shape` | `shape: ColorSwatchShape` | 设置形状。 |
| `aria_label` | `label: impl Into<SharedString>` | 设置读屏名称。 |
| `on_click` | `handler: impl Fn(&mut Window, &mut App)` | 点击回调。 |

### 参数

#### ColorPickerSize

触发器尺寸。对应 ColorPicker 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### ColorSwatchSize

独立色板的尺寸。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### ColorSwatchShape

色块形状。

| 取值 | 说明 |
|---|---|
| `Rounded`（默认） | 圆角。 |
| `Circular` | 圆形。 |
| `Square` | 方角。 |
