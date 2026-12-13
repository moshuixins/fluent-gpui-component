---
title: Image
description: Image 显示图片，可以设置裁剪方式、圆角、描边和阴影。
---

# Image

Image 显示图片，可以设置裁剪方式、圆角、描边和阴影。

<WasmDemo component="image" />

## 用法

```rust
use fluent_components::{Image, ImageFit, ImageShape};

Image::new("cover.jpg")
    .fit(ImageFit::Cover)
    .shape(ImageShape::Rounded)
    .bordered(true);
```

`Img` 不支持 alt；需要读屏名称时由外层语义容器补充。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Image

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `source: impl Into<ImageSource>` | 创建 Image。 |
| `width` | `width: f32` | 设置宽度。 |
| `height` | `height: f32` | 设置高度。 |
| `fit` | `fit: ImageFit` | 设置图片裁剪方式。 |
| `shape` | `shape: ImageShape` | 设置形状。 |
| `bordered` | `bordered: bool` | 显示描边。 |
| `shadow` | `shadow: bool` | 显示阴影。 |
| `block` | `block: bool` | 宽度撑满容器。 |

### 参数

#### ImageFit

裁剪方式。对应 Fluent 的 fit。

| 取值 | 说明 |
|---|---|
| `Default`（默认） | 默认样式。 |
| `Center` | 保持原始尺寸，居中显示。 |
| `Contain` | 保持比例，完整放进容器。 |
| `Cover` | 保持比例，填满容器并裁掉超出部分。 |
| `None` | 不缩放，按原始尺寸显示。 |

#### ImageShape

形状。对应 Fluent 的 shape。

| 取值 | 说明 |
|---|---|
| `Square`（默认） | 方角。 |
| `Rounded` | 圆角。 |
| `Circular` | 圆形。 |
