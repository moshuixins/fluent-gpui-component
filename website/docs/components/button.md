---
title: Button
description: Button 是按钮。appearance、color、shape 和 size 分开设置，也可以只放一个图标。
---

# Button

Button 是按钮。appearance、color、shape 和 size 分开设置，也可以只放一个图标。

<WasmDemo component="button" />

## 用法

```rust
use fluent_components::{Button, ButtonColor, ButtonShape};
use fluent_base::ControlSize;

Button::new("save")
    .label("Save")
    .primary()
    .on_click(|_, _, _| println!("saved"));
```

### appearance × color × shape

Fluent 的 `danger` 属于 **color**，不是 appearance：

```rust
Button::new("delete").label("Delete").primary().danger();
Button::new("more").label("More").outline();
Button::new("icon").icon(Icon::new(IconName::Dismiss)).aria_label("Close");
```

| 轴 | 取值 |
|---|---|
| appearance | secondary（默认）/ primary / outline / subtle / transparent |
| color | neutral（默认）/ brand / danger |
| shape | rounded（默认）/ circular / square |
| size | small 24 / medium 32 / large 40 |

按钮支持 `disabled`、`disabled_focusable`、`icon`、`icon_position`、`aria_label`、`tooltip_text`。
只有图标时自动使用 icon-only 尺寸。

### 视觉

- minWidth 64 / 96
- 圆角 2 / 4 / 6
- 1px 边框 + 焦点 1px + 1px inset
- hover / pressed 100ms `durationFaster` cubic 插值

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### Button

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<ElementId>` | 创建 Button。 |
| `label` | `label: impl Into<SharedString>` | 设置文本。 |
| `appearance` | `appearance: Appearance` | 填充方式。 |
| `color` | `color: ButtonColor` | 色相。 |
| `shape` | `shape: ButtonShape` | 圆角形状。 |
| `size` | `size: ControlSize` | 控件尺寸。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `disabled_focusable` | `disabled_focusable: bool` | 视觉上是禁用态，但仍可 Tab 聚焦(不响应点击)。 |
| `icon` | `icon: impl IntoElement` | 图标。只有图标、没有文字时，按钮自动变成 icon-only 尺寸。 |
| `aria_label` | `label: impl Into<SharedString>` | 无障碍名称；纯图标按钮应显式提供。对应 aria-label。 |
| `icon_position` | `position: IconPosition` | 图标在文字前(默认)还是后。 |
| `tooltip_text` | `tooltip: impl Into<SharedString>` | 悬停时显示 Fluent 工具提示。 |
| `on_click` | `handler: impl Fn(&ClickEvent, &mut Window, &mut App)` | 点击回调。 |
| `primary` | — | 主按钮：appearance=primary、color=brand。 |
| `secondary` | — | 使用次按钮样式。 |
| `outline` | — | 描边按钮：appearance=outline、color=brand。 |
| `subtle` | — | 无描边，悬停时出现浅底。 |
| `transparent` | — | 完全透明，无悬停反馈。 |
| `danger` | — | 危险按钮：保持当前 appearance,只把色相换成 danger。  Fluent 里 danger 是 color,不是 appearance —— 所以 secondary().danger() 是红描边按钮，primary().danger() 是红色实心。 |

### 参数

#### Appearance

填充方式。对应 Fluent 2 的 appearance。

| 取值 | 说明 |
|---|---|
| `Secondary`（默认） | 默认：浅底 + 描边。 |
| `Primary` | 实心填充。 |
| `Outline` | 透明底 + 描边。 |
| `Subtle` | 无描边，悬停浮出浅底。 |
| `Transparent` | 完全透明，无悬停反馈。 |

#### ButtonColor

色相。对应 Fluent 2 的 color。

| 取值 | 说明 |
|---|---|
| `Neutral`（默认） | 中性色。 |
| `Brand` | 品牌色。 |
| `Danger` | 危险色。 |

#### ButtonShape

形状。对应 Fluent 2 的 shape。

| 取值 | 说明 |
|---|---|
| `Rounded`（默认） | 圆角。 |
| `Circular` | 圆形。 |
| `Square` | 方角。 |

#### IconPosition

图标相对文字的位置。对应 Fluent 的 iconPosition。

| 取值 | 说明 |
|---|---|
| `Before`（默认） | 位于前面。 |
| `After` | 位于后面。 |
