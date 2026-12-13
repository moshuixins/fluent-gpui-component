---
title: Select
description: Select 是下拉选择，选项列表由组件自己绘制，不依赖系统菜单。
---

# Select

Select 是下拉选择，选项列表由组件自己绘制，不依赖系统菜单。

<WasmDemo component="select" />

## 用法

```rust
use fluent_components::{Select, SelectOption};

Select::new("fruit")
    .option(SelectOption::new("apple", "Apple"))
    .option(SelectOption::new("banana", "Banana"))
    .value("apple")
    .on_change(|value, _, _| println!("{value}"));
```

自绘 Listbox：4px 圆角、shadow16、宽度跟随触发器；Down/Up、Home/End、字母跳转、Enter 提交、Esc 取消。
