---
title: Icon
description: Icon 显示 Fluent System Icons 中的图标，可以按尺寸、线框/实心和颜色选择资源。
---

# Icon

Icon 显示 Fluent System Icons 中的图标，可以按尺寸、线框/实心和颜色选择资源。

<WasmDemo component="icon" />

## 用法

```rust
use fluent_components::{Icon, IconName, IconStyle};

Icon::new(IconName::Checkmark).size(16.0);
Icon::new(IconName::Calendar).style(IconStyle::Color);
```

完整 Fluent System Icons；未引用图标由链接器自动裁剪。详见[图标指南](../guide/icons)。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Icon

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `name: IconName` | 创建 Icon。 |
| `size` | `size: f32` | 渲染尺寸（正方形）。取最接近的 Fluent 资源尺寸。 |
| `filled` | `filled: bool` | 使用 filled 变体（false 回到 regular）。 |
| `style` | `style: IconStyle` | 直接指定 regular / filled / color。 |
| `color` | `color: Color` | 覆盖颜色；默认 NeutralForeground1。 |
| `hsla` | `color: Hsla` | 用 gpui 的 Hsla 覆盖颜色。 |

### 参数

#### `IconStyle`

| 取值 | 说明 |
|---|---|
| `Regular`（默认） | 线性图标，可以用 `color` / `hsla` 着色。 |
| `Filled` | 实心图标，可以用 `color` / `hsla` 着色。 |
| `Color` | 彩色插画图标，保留自身颜色，不参与着色。 |

#### `IconName`

`IconName` 由构建脚本生成，每个常量对应一个 Fluent System Icon，例如 `IconName::Checkmark`、`IconName::Calendar`。完整的 3025 个名称见 `crates/fluent-icons` 的生成结果；代码没引用到的图标不会进入最终二进制。
