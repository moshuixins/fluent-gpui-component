---
title: SearchBox
description: SearchBox 在输入框里放了搜索图标和清除按钮。
---

# SearchBox

SearchBox 在输入框里放了搜索图标和清除按钮。

<WasmDemo component="search-box" />

## 用法

```rust
let search = cx.new(|cx| SearchBox::new("search", state, cx));
```

最大宽 468；值非空时显示清除按钮。
