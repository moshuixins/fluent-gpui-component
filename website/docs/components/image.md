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
