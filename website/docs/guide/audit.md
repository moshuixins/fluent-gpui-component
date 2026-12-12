---
title: Fluent v9 审计
description: 逐组件对照 Fluent UI React v9 的参数、样式、交互与平台限制。
---

# Fluent v9 审计

完整清单维护在仓库：

- [docs/fluent-v9-audit.md](https://github.com/moshuixins/fluent-gpui-component/blob/main/docs/fluent-v9-audit.md)
- [docs/fluent-v9-audit.md 原始 Markdown](https://raw.githubusercontent.com/moshuixins/fluent-gpui-component/main/docs/fluent-v9-audit.md)

审计覆盖：

- 每个组件的公开参数与方法
- Fluent token、尺寸、圆角、阴影
- hover / pressed / focus / disabled 状态
- 键盘与无障碍语义
- 入场/退场动画、弹簧与曲线
- 与 React v9 的明确差异及分类

## 差异分类

| 分类 | 含义 |
|---|---|
| 已对齐 | 参数、视觉与交互均已实现 |
| 平台近似 | 行为已覆盖，但受 gpui 能力限制使用近似实现 |
| 平台限制 | 缺少 transform / portal / inert / aria-live / 图标集 / Img alt 等平台能力 |
| API 模型不适用 | Fluent 参数依赖 DOM 或日期时间模型，本库对应模型不存在 |

## 主要平台限制

- 无 CSS `transform`：Dialog 缩放、Popover 位移、Drawer translate 用 inset/opacity 近似
- 无 DOM portal：不暴露 `mountNode`
- 无 `inert`：Carousel 不可见页、关闭中的 Popover 无法从可访问性树移除
- 无 `aria-live`：Calendar / Carousel 读屏播报不可实现
- 无图标集？——已内置完整 Fluent System Icons，不再是差异
- 无 `Img` alt、无 text-justify

## 验证基线

- 116 个 GPUI 集成测试
- 58 个默认单测（启用 serde 后 61）
- `cargo clippy --workspace --all-targets` 无警告
- wasm32 库 crate 编译通过
