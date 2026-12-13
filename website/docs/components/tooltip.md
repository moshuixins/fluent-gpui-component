---
title: Tooltip
description: Tooltip 在鼠标停留或键盘聚焦时显示一段说明。
---

# Tooltip

Tooltip 在鼠标停留或键盘聚焦时显示一段说明。

<WasmDemo component="tooltip" />

## 用法

默认浅色气泡（normal），inverted 使用 BackgroundStatic：

```rust
use fluent_components::{Button, TooltipExt, TooltipOptions, TooltipRelationship};

Button::new("save").label("Save")
    .tooltip_text("Save changes");

Button::new("open").label("Open")
    .tooltip_with_options(
        TooltipOptions::new("Opens in a new window")
            .appearance(TooltipAppearance::Inverted)
            .with_arrow(true)
            .show_delay(std::time::Duration::from_millis(500))
            .relationship(TooltipRelationship::Description),
    );
```

富内容：

```rust
Button::new("info").label("Info")
    .tooltip_rich(|_, _| {
        div().child("Rich tooltip").child(Text::new("With more detail")).into_any_element()
    });
```

gpui tooltip 管线不支持受控 visible / positioning / hideDelay；悬停驱动、自动上下方定位。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### FluentTooltip

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `text: impl Into<SharedString>` | 创建 FluentTooltip。 |
| `content` | `content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static` | 富内容槽(对应 Fluent 的 content: ReactNode)。工厂在每次渲染时调用，因此可以捕获 Entity、Rc<RefCell<_>> 等并返回任意元素。 |
| `appearance` | `appearance: TooltipAppearance` | 设置外观。 |
| `with_arrow` | `with_arrow: bool` | 气泡下方的小三角。对应 Fluent 的 withArrow。 |

#### TooltipOptions

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 TooltipOptions。 |
| `appearance` | `appearance: TooltipAppearance` | 设置外观。 |
| `with_arrow` | `with_arrow: bool` | 气泡下方的小三角。对应 Fluent 的 withArrow,默认 false。 |
| `show_delay` | `delay: Duration` | 显示延迟。对应 Fluent 的 showDelay,默认 250ms。 |
| `relationship` | `relationship: TooltipRelationship` | 与触发器的无障碍关系。对应 Fluent 的 relationship,默认 Description。 |

### 参数

#### TooltipAppearance

外观。对应 Fluent 的 appearance。

| 取值 | 说明 |
|---|---|
| `Normal`（默认） | 浅色气泡(默认)。 |
| `Inverted` | 深色气泡。 |

#### TooltipRelationship

触发器与 tooltip 内容的无障碍关系。对应 Fluent 的 relationship。

| 取值 | 说明 |
|---|---|
| `Label` | tooltip 内容作为触发器的可访问名称(映射到 aria_label)。 |
| `Description`（默认） | tooltip 内容作为触发器的补充描述(映射到 aria_description,默认)。 |
| `Inaccessible` | 不建立无障碍关系。 |
