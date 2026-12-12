---
title: 平台支持
description: Windows、macOS、Linux 与 WebAssembly 构建说明。
---

# 平台支持

## Rust 版本

最低 **Rust 1.100**。1.98 / 1.99 会因上游 `gpui-pre-macros` 的未稳定 API 报 `E0658`，1.100.0 已验证。

`Cargo.toml` 中的 `rust-version = "1.100"` 会阻止更低版本。

## WebAssembly

库 crate 支持 `wasm32-unknown-unknown`：

```bash
rustup target add wasm32-unknown-unknown
cargo check -p fluent-components --target wasm32-unknown-unknown
```

动画和拖拽计时使用与 `BackgroundExecutor::now()` 相同的 `Instant`（wasm 下为 `web_time::Instant`）。

::: warning gallery 的 web 构建
gallery 依赖的 `gpui-fast-platform` 会拉入 `wasm_thread`，其 nightly feature 在 stable 上会失败。
需要 nightly 或 `RUSTC_BOOTSTRAP=1`；库本身不受影响。
:::

## 原生平台

- Windows：DPR / IME / 系统明暗跟随
- macOS：Metal 渲染；截图测试需要 macOS
- Linux：X11 / Wayland 由 gpui-fast-platform 处理

## 依赖别名

```toml
gpui = { package = "gpui-fast", version = "0.1.22" }
```

proc-macro 生成 `::gpui::` 路径，别名不能改。
