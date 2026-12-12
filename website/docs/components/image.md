---
title: Image
description: 带 fit/shape 的图片。
---

# Image

<WasmDemo component="image" />

带 fit/shape 的图片。

```rust
use fluent_components::{Image, ImageFit, ImageShape};

Image::new("cover.jpg")
    .fit(ImageFit::Cover)
    .shape(ImageShape::Rounded)
    .bordered(true);
```

`Img` 不支持 alt；需要读屏名称时由外层语义容器补充。
