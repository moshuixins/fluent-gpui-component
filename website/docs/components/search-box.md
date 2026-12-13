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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### SearchBox

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`state: Entity<InputState>`<br>`cx: &mut gpui::Context<Self>` | 创建 SearchBox。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `appearance` | `appearance: InputAppearance` | 设置外观。 |
