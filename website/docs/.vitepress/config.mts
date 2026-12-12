import { defineConfig } from 'vitepress'

export default defineConfig({
  lang: 'zh-CN',
  title: 'Fluent GPUI',
  description: 'Fluent 2 设计语言的 GPUI 组件库',
  base: '/fluent-gpui-component/',
  cleanUrls: true,
  lastUpdated: true,
  head: [
    ['link', { rel: 'icon', href: '/fluent-gpui-component/logo.svg' }],
  ],
  markdown: {
    lineNumbers: true,
    theme: { light: 'github-light', dark: 'github-dark' },
  },
  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'Fluent GPUI',
    nav: [
      { text: '指南', link: '/guide/getting-started' },
      { text: '组件', link: '/components/' },
      { text: '审计', link: '/guide/audit' },
    ],
    sidebar: {
      '/guide/': [
        {
          text: '开始',
          items: [
            { text: '快速开始', link: '/guide/getting-started' },
            { text: '主题', link: '/guide/theme' },
            { text: '图标', link: '/guide/icons' },
          ],
        },
        {
          text: '质量',
          items: [
            { text: '无障碍', link: '/guide/accessibility' },
            { text: '测试', link: '/guide/testing' },
            { text: '平台支持', link: '/guide/platform' },
            { text: 'Fluent v9 审计', link: '/guide/audit' },
          ],
        },
      ],
      '/components/': [
        {
          text: '组件',
          items: [
            { text: '总览', link: '/components/' },
            { text: '操作', link: '/components/actions' },
            { text: '输入', link: '/components/inputs' },
            { text: '选择', link: '/components/selection' },
            { text: '日期与时间', link: '/components/date-time' },
            { text: '导航', link: '/components/navigation' },
            { text: '数据', link: '/components/data' },
            { text: '展示', link: '/components/display' },
            { text: '浮层', link: '/components/overlays' },
          ],
        },
      ],
    },
    search: { provider: 'local' },
    socialLinks: [
      { icon: 'github', link: 'https://github.com/moshuixins/fluent-gpui-component' },
    ],
    editLink: {
      pattern: 'https://github.com/moshuixins/fluent-gpui-component/edit/main/website/docs/:path',
      text: '在 GitHub 编辑此页',
    },
    footer: {
      message: 'MIT OR Apache-2.0 · 基于 Fluent 2 与 GPUI',
      copyright: 'Copyright © 2025-2026 fluent-gpui-component contributors',
    },
    outline: { level: [2, 3], label: '本页目录' },
    docFooter: { prev: '上一篇', next: '下一篇' },
    darkModeSwitchLabel: '外观',
    sidebarMenuLabel: '菜单',
    returnToTopLabel: '回到顶部',
  },
})
