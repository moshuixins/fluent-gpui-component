---
title: 测试
description: GPUI 集成测试、无障碍树与 wasm 检查。
---

# 测试

## 运行

```bash
cargo test --workspace
cargo test -p fluent-tokens --features serde
cargo clippy --workspace --all-targets -- -D warnings
```

## 集成测试

`crates/fluent-components/tests/keyboard.rs` 使用 `VisualTestContext` 模拟真实交互：

- 键盘：Tab / Shift-Tab、方向键、Home/End、Enter/Space、Esc
- 鼠标：点击、拖拽、悬停、遮罩关闭
- 焦点：陷阱、归还、roving tabindex、Tab 停靠点
- 浮层：Dialog / Drawer / Popover / Menu / Toast 的开合与退场时序
- 动画：`advance_clock` + `simulate_next_frame` 推进并断言最终状态
- 状态写回：受控 Checkbox、Switch、Select、Calendar 等

当前共 **116 个集成测试**。

## 无障碍树

```rust
cx.simulate_accessibility_activation();
cx.update(|window, cx| window.draw(cx).clear(cx));
let json = cx.update(|window, _| window.debug_a11y_tree_json()).unwrap();
assert!(json.contains("Save"));
assert!(json.contains("Button"));
```

测试覆盖核心控件的名称与 role，以及 Calendar / DatePicker 的日期与读屏标签。

## 库单测

- `fluent-tokens`：色板、品牌派生、明暗/高对比、主题覆盖、serde
- `fluent-base`：主题投影到 gpui-base、品牌切换、高对比
- `fluent-icons`：图标资源、尺寸回退、全量/按需
- `fluent-components`：组件内部纯函数与布局计算

合计 58 个默认单测；启用 `serde` 后 61 个。

::: info 截图回归
gpui 的 `VisualTestAppContext` 截图依赖 macOS 真实渲染；Windows 上运行的是 mocked rendering，
因此当前没有 golden image 测试。交互与 a11y 由 `VisualTestContext` 覆盖。
:::
