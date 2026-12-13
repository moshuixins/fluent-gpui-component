---
title: Accordion
description: Accordion 把几段内容收进可展开的面板里，一次可以只展开一个，也可以同时展开多个。
---

# Accordion

Accordion 把几段内容收进可展开的面板里，一次可以只展开一个，也可以同时展开多个。

<WasmDemo component="accordion" />

## 用法

```rust
use fluent_components::{Accordion, AccordionItem, AccordionSize};

Accordion::new("faq")
    .size(AccordionSize::Medium)
    .multiple(true)
    .item(AccordionItem::new(
        "one",
        "What is Fluent GPUI?",
        Text::new("A Fluent 2 component library for GPUI."),
    ));
```

展开/收起先测量内容高度，再做 200ms 高度 + 透明度过渡；收起动画结束才卸载。
