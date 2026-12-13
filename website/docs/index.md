---
layout: home

hero:
  name: Fluent GPUI
  text: 用 Rust 写 Fluent 2 界面。
  tagline: 一套 GPUI 组件。API 按 Fluent UI React v9 设计，行为复用 gpui-base，视觉、主题和图标由本库实现。
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/getting-started
    - theme: alt
      text: 浏览组件
      link: /components/

features:
  - title: 按 Fluent v9 实现
    details: 参数、状态色、间距、圆角和动画都按 Fluent UI React v9 写。和上游不一致的地方记在审计文档里。
  - title: 主题
    details: Light、Dark、高对比和品牌色阶。也能只改几个 token，或把主题存成 JSON。
  - title: 图标
    details: 内置 Fluent System Icons。代码没引用到的图标不会进最终二进制。
  - title: 无障碍
    details: role、aria、键盘路径和焦点陷阱按 Fluent 写，并有集成测试。
  - title: 跨平台
    details: 同一套组件跑 Windows、macOS、Linux 和 wasm32。
  - title: 测试
    details: 116 个 GPUI 集成测试，覆盖键盘、指针、焦点、浮层和动画时序。
---

## 先跑起来

依赖装好后，在 `Render` 里直接组合组件。

<div class="home-window">
<div class="home-window-bar"><span class="home-lights"><i></i><i></i><i></i></span><span class="home-window-title">main.rs</span></div>

```rust
impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Text::new("Hello, Fluent"))
            .child(
                Button::new("save")
                    .label("Save")
                    .primary()
                    .on_click(|_, _, _| println!("saved")),
            )
    }
}
```

</div>

## 从这里开始

<div class="component-grid">
  <a class="component-card" href="./guide/getting-started">
    <strong>快速开始</strong>
    <span>装依赖，初始化主题，渲染第一个组件</span>
  </a>
  <a class="component-card" href="./guide/theme">
    <strong>主题</strong>
    <span>品牌色、明暗切换和局部覆盖</span>
  </a>
  <a class="component-card" href="./components/">
    <strong>组件目录</strong>
    <span>按用途浏览全部组件页</span>
  </a>
  <a class="component-card" href="./guide/audit">
    <strong>Fluent v9 审计</strong>
    <span>看每个组件和上游的差异</span>
  </a>
</div>

## 设计原则

- **颜色只从 alias 层取。** 组件里不写 grey/brand 的具体档位。
- **圆角从主题派生。** `radius_scale` 设为 0，整个界面就变成方角。
- **焦点是描边。** 和 Fluent 一样，键盘焦点用 2px 描边，不靠换色。
- **间距用 px。** 不依赖根字号。
- **行为复用 gpui-base。** 输入、焦点陷阱、键盘遍历和浮层基础不重复实现。
