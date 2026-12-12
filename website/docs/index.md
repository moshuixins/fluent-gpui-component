---
layout: home

hero:
  name: Fluent GPUI
  text: Fluent 2 组件库 for GPUI
  tagline: 按 Microsoft Fluent UI React v9 逐组件对齐参数、样式、交互、动画与无障碍语义。
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/getting-started
    - theme: alt
      text: 浏览组件
      link: /components/
    - theme: alt
      text: GitHub
      link: https://github.com/moshuixins/fluent-gpui-component

features:
  - title: Fluent v9 对齐
    details: 组件参数、token、状态色、焦点与动画逐项对照；差异记录在审计文档中。
  - title: 主题完整
    details: Light / Dark / High Contrast、16 档品牌色阶、ThemeOverrides、组件级主题与 serde 持久化。
  - title: 图标按需
    details: 内置完整 Fluent System Icons；每个图标独立引用，未使用的图标由链接器自动裁剪。
  - title: 无障碍
    details: role / aria 语义、键盘路径、焦点陷阱、读屏名称与 a11y tree 集成测试。
  - title: 跨平台
    details: 库 crate 支持 wasm32；Windows / macOS / Linux 原生构建，同一套 GPUI 组件。
  - title: 可验证
    details: 116 个 GPUI 集成测试覆盖键盘、指针、焦点、浮层、动画时序与状态写回。
---

## 从这里开始

<div class="component-grid">
  <a class="component-card" href="./guide/getting-started">
    <strong>快速开始</strong>
    <span>安装依赖、初始化主题与第一个组件</span>
  </a>
  <a class="component-card" href="./guide/theme">
    <strong>主题</strong>
    <span>品牌色阶、明暗、高对比、局部 token 覆盖</span>
  </a>
  <a class="component-card" href="./components/">
    <strong>组件目录</strong>
    <span>按操作、输入、选择、导航、数据、展示、浮层分组</span>
  </a>
  <a class="component-card" href="./guide/audit">
    <strong>Fluent v9 审计</strong>
    <span>逐组件差异与 gpui 平台限制说明</span>
  </a>
</div>

## 设计原则

- **颜色只从 alias 层取**：组件不直接使用 grey/brand 原始档位。
- **圆角从主题派生**：`radius_scale = 0.0` 时整个界面变为方角。
- **焦点是描边**：与 Fluent 一致，键盘焦点通过 2px 描边表达，不换色。
- **间距用精确 px**：不引入 root font size 隐式依赖。
- **行为复用 gpui-base**：输入、焦点陷阱、键盘遍历与浮层基础设施不重复实现。
