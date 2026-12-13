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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Accordion

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 Accordion。 |
| `item` | `item: AccordionItem` | 添加一个可折叠面板。 |
| `collapsible` | `collapsible: bool` | 是否允许折叠。 |
| `multiple` | `multiple: bool` | 是否允许同时展开多个面板。 |
| `open_items` | `items: I`<br>`I: IntoIterator<Item = S>` | 设置当前展开的面板 id。 |
| `default_open_items` | `items: I`<br>`I: IntoIterator<Item = S>` | 设置初始展开的面板 id。 |
| `appearance` | `appearance: AccordionAppearance` | 设置外观。 |
| `size` | `size: AccordionSize` | 设置尺寸。 |
| `expand_icon_position` | `position: AccordionIconPosition` | 设置展开图标的位置。 |
| `on_toggle` | `handler: impl Fn(&AccordionToggle, &mut Window, &mut App)` | 展开状态变化回调。 |

#### AccordionItem

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `value: impl Into<SharedString>`<br>`header: impl Into<SharedString>`<br>`content: impl IntoElement` | 创建 AccordionItem。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `icon` | `icon: impl IntoElement` | 标题前的图标。 |

### 参数

#### AccordionAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Transparent`（默认） | 完全透明。 |
| `Filled` | 实心填充。 |
| `Subtle` | 低强调样式。 |

#### AccordionSize

尺寸。对应 Fluent 的 size。

| 取值 | 说明 |
|---|---|
| `Small` | 小尺寸。 |
| `Medium`（默认） | 中尺寸。 |
| `Large` | 大尺寸。 |

#### AccordionIconPosition

展开图标的位置。对应 Fluent 的 expandIconPosition。

| 取值 | 说明 |
|---|---|
| `Start` | 位于起始侧。 |
| `End`（默认） | 位于末尾侧。 |
