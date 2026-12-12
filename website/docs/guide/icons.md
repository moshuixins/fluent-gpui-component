---
title: 图标
description: 内置 Fluent System Icons、尺寸、样式与自动裁剪。
---

# 图标

`fluent-icons` 打包了完整 Fluent System Icons（`@fluentui/svg-icons@1.1.348`，MIT）：

- 3025 个图标名称
- 20,937 个 regular / filled / color SVG
- 每个图标由独立的 `include_bytes!` 函数持有
- 代码没引用到的图标由链接器自动裁剪，**不需要白名单或构建参数**

## 使用

```rust
use fluent_components::{Icon, IconName, IconStyle};

Icon::new(IconName::Checkmark).size(16.0);
Icon::new(IconName::People).filled(true).size(24.0);
Icon::new(IconName::Calendar).style(IconStyle::Color).size(20.0);
Icon::new(IconName::Warning).color(theme.colors.danger_foreground);
```

- `size`：请求尺寸；按最接近的 Fluent 资源尺寸回退
- `filled(true)`：实心变体
- `style(IconStyle::Regular / Filled / Color)`
- `color(Color)` / `hsla(Hsla)`：覆盖颜色；`Color` 变体保留自身颜色

图标是装饰性的；纯图标控件请在外层按钮设置 `aria_label`。

## 引用即打包

```rust
Icon::new(IconName::Add);       // Add 的 SVG 进入最终二进制
Icon::new(IconName::Checkmark); // Checkmark 进入
// 没有引用 IconName::People → 不进入二进制
```

所有 3025 个 CamelCase 常量都可直接引用，例如 `IconName::ArrowLeft`、`IconName::People`。

## 来源与许可

图标来自 [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)（MIT），
经 npm 包固定版本；完整资源与许可见仓库
`crates/fluent-icons/assets/NOTICE`。
