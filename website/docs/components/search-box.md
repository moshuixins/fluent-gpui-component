---
title: SearchBox
description: 带搜索与清除图标的输入框。
---

# SearchBox

<WasmDemo component="search-box" />

带搜索与清除图标的输入框。

```rust
let search = cx.new(|cx| SearchBox::new("search", state, cx));
```

最大宽 468；值非空时显示清除按钮。
