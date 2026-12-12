---
title: Accordion
description: 可折叠内容面板。
---

# Accordion

<WasmDemo component="accordion" />

可折叠内容面板。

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
