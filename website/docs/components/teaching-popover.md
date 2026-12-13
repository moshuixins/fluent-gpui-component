---
title: TeachingPopover
description: TeachingPopover 分步骤介绍界面，可以上一步、下一步，也可以跳过。
---

# TeachingPopover

TeachingPopover 分步骤介绍界面，可以上一步、下一步，也可以跳过。

<WasmDemo component="teaching-popover" />

## 用法

```rust
use fluent_components::{TeachingPopover, TeachingStep};

TeachingPopover::new("tour")
    .target(Button::new("start").label("Start tour"))
    .step(TeachingStep::new("Welcome", Text::new("Step one")))
    .step(TeachingStep::new("Next", Text::new("Step two")))
    .on_finish(|_, _| {});
```

步骤切换/首次打开时内容区 200ms 淡入；Back/Next/Finish、Esc/外部关闭。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### TeachingPopover

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>` | 创建 TeachingPopover。 |
| `target` | `target: impl IntoElement` | 锚点元素。 |
| `step` | `step: TeachingStep` | 设置步长。 |
| `steps` | `steps: impl IntoIterator<Item = TeachingStep>` | 批量添加步骤。 |
| `title` | `title: impl Into<SharedString>` | 设置标题。 |
| `body` | `body: impl IntoElement` | 设置正文内容。 |
| `open` | `open: bool` | 设置受控开合状态。 |
| `default_open` | `open: bool` | 设置初始是否打开。 |
| `current_step` | `step: usize` | 设置受控步骤。 |
| `default_step` | `step: usize` | 设置初始步骤。 |
| `appearance` | `appearance: TeachingPopoverAppearance` | 设置外观。 |
| `dont_show` | `dont_show: bool` | 设置不再显示。 |
| `on_open_change` | `handler: impl Fn(bool, &mut Window, &mut App)` | 开合状态变化回调。 |
| `on_step_change` | `handler: impl Fn(usize, &mut Window, &mut App)` | 步骤变化回调。 |
| `on_finish` | `handler: impl Fn(&mut Window, &mut App)` | 完成回调。 |
| `on_dont_show` | `handler: impl Fn(&mut Window, &mut App)` | 点击不再显示的回调。 |

#### TeachingStep

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `title: impl Into<SharedString>`<br>`body: impl IntoElement` | 创建 TeachingStep。 |

### 参数

#### TeachingPopoverAppearance

外观。

| 取值 | 说明 |
|---|---|
| `Neutral`（默认） | 中性色。 |
| `Brand` | 品牌色。 |
