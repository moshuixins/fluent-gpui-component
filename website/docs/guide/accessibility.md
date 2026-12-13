---
title: 无障碍
description: Fluent GPUI 的 role、aria 语义、键盘路径与高对比支持。
---

# 无障碍

组件的 role、状态和键盘行为按 Fluent 写，焦点与浮层基础设施复用 gpui-base。

## 语义

组件按控件类型设置 role 与状态：

| 组件 | 语义 |
|---|---|
| Button / ToggleButton | `Button`，Toggle 使用 selected 状态 |
| Checkbox | `CheckBox`，checked / mixed |
| Switch | `Switch`，checked |
| Radio / RadioGroup | `RadioButton` / `RadioGroup` |
| Tabs | `TabList` / `Tab`，`aria-selected` |
| Menu / MenuGrid | `Menu` / `MenuItem` / `MenuItemCheckBox` / `MenuItemRadio` |
| Tree | `Tree` / `TreeItem`，展开状态 |
| Table | `Grid` / `Row` / `ColumnHeader` / `GridCell` |
| Dialog / Drawer | `Dialog`，焦点陷阱与读屏名称 |
| Calendar | `Grid` / `GridCell`，日期、选中、今天与标记 |

Button、Link、Tabs、Menu 和 ListboxOption 会从可见文本派生 accessible name；`aria_label` 可覆盖。

## 键盘

- Tab / Shift-Tab：焦点遍历；禁用控件不进入 Tab 序。
- Button / Link / Tab：Enter / Space 激活。
- Checkbox / Switch / Radio：Space 切换。
- Tabs：左右或上下方向键，Home/End。
- Menu：上下移动，左右展开子菜单，Home/End，首字母跳转。
- Tree：上下移动，左右收起/展开，Enter 选择。
- Calendar：方向键、Home/End、PageUp/Down、Enter/Space。
- Dialog / Drawer：焦点陷阱、Esc 关闭、遮罩关闭、焦点归还。
- Popover / Menu：Esc 关闭，外部点击关闭。

## 高对比

```rust
use fluent_base::set_theme;
use fluent_tokens::{HighContrast, Theme};

set_theme(cx, Theme::high_contrast(HighContrast::Black));
```

高对比主题使用系统 canvas / text / accent / disabled 四类颜色，阴影透明，半透明装饰改为不透明。
gpui 没有 forced-colors 查询，需要应用根据系统状态显式切换。

## 已记录的平台限制

- 无 `inert`：Carousel 不可见页、关闭中的 Popover 无法从可访问性树移除。
- 无 `aria-live`：Calendar / Carousel 的读屏播报不可实现。
- 无局部 ThemeProvider / RTL。
- `Img` 无 alt；由外层语义容器补充。
