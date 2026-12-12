# fluent-gpui-component

[![CI](https://github.com/moshuixins/fluent-gpui-component/actions/workflows/ci.yml/badge.svg)](https://github.com/moshuixins/fluent-gpui-component/actions/workflows/ci.yml)
[![Docs](https://github.com/moshuixins/fluent-gpui-component/actions/workflows/docs.yml/badge.svg)](https://moshuixins.github.io/fluent-gpui-component/)

Fluent 2 设计语言的 GPUI 组件库。构建在 [`gpui-fast`](https://crates.io/crates/gpui-fast) 之上。

组件文档：https://moshuixins.github.io/fluent-gpui-component/

文档站为每个组件提供独立页面，并内嵌该组件的真实 GPUI WebAssembly 示例（`?component=<slug>` 按需路由加载）。

逐组件的 Fluent v9 参数/样式/动画/阴影对照与 gpui 平台限制处理，见
[docs/fluent-v9-audit.md](docs/fluent-v9-audit.md)。

## 为什么单独做一套

现有的 GPUI 组件库(`gpui-kit` / `gpui-component`)使用 shadcn 风格的语义词表
(`background` / `primary` / `muted` / `ring`)。Fluent 2 的颜色体系不同:

- neutral 是 **50 档** `grey[2..99]`,不是十几档;
- brand 是 **16 档** `10..160`,由品牌主色驱动;
- alias 层有约 180 个语义 token,`colorNeutralBackground1` 这种命名直接编码了
  调色板、角色、变体;
- 交互态的规则不同:light 下 hover 变暗、pressed 更暗,**focus 不换色而是加粗描边**。

把 Fluent 硬塞进 shadcn 词表会丢掉这些约束,所以这里的 token 层是原生 Fluent 结构。

## 分层

```
应用 / gallery
      │
      ▼
fluent-components   视觉语言:变体、尺寸、状态色、focus 环
      │
      ▼
fluent-base         Fluent 桥接:主题全局、语义色、尺寸、样式扩展(不拥有交互行为)
      │
      ▼
    gpui-base       全部行为(来自 gpui-kit,Apache-2.0):按钮、复选框、开关、单选、
                    输入引擎、根容器、焦点、浮层基础设施
      │
      ▼
fluent-tokens       纯数据:global 色板、alias 语义、间距/圆角/字阶/阴影
      │
      ▼
      gpui-fast
```

依赖只能向下。`fluent-tokens` **零依赖**,可以脱离 GPUI 单测(当前 34 个测试)。

### 为什么 tokens 要零依赖

色板、字阶、阴影这些数据不该因为 GPUI 升级而改动。把它们隔离出来之后,
`gpui-fast` 的 API 变动只影响 `fluent-base` 的桥接层,数据层与测试不受影响。

### 为什么 base 与 components 分开

同一个按钮的行为(禁用时不进入 Tab 序列、点击上报 `ClickEvent`、读屏器报
`role=button`)只应该实现一次。视觉(填充/描边/悬停色)则可能有多种:
Windows 高对比主题、品牌定制、完全另一套设计语言。

base 层遵循一条硬规则:**不拥有任何视觉决策**。没有默认高度、没有内边距、
没有背景色、没有圆角。这些全部由 components 或应用叠加。

## 设计不变量

1. **颜色只从 alias 层取。** 组件里不出现 `grey(14)` 或 `brand[80]`,只出现
   `theme.colors.neutral_foreground_1`。
2. **圆角必须从主题派生。** 组件不写字面量圆角,`theme.radius(Radius::Medium)`
   乘以 `radius_scale`,因此 `radius_scale = 0.0` 时整个界面真的全方角。
3. **focus 是描边,不是换色。** 这与 Fluent 一致:键盘焦点通过加粗 2px 描边
   表达,颜色保持不变。
4. **间距用 px 精确值。** 不使用 `rem` 系列样式方法(那会引入 root font size
   的隐式依赖);Fluent 的间距阶梯是精确的像素值。
5. **复用 GPUI 原生交互态。** hover / active / focus-visible 只用 GPUI 自己的
   修饰符,不另造一套选择器。
6. **公开数据结构私有字段。** 跨层传递的状态用 builder 构造、方法读取。

## 主题定制

`Theme` 是 GPUI global,切换时整体替换并刷新窗口。常用入口:

```rust
use fluent_tokens::{BrandRamp, Color, Theme, ThemeOverrides, ColorOverrides};

// 1. 从品牌主色生成完整 16 档色阶
let brand = BrandRamp::from_key(Color::rgb(0x8b, 0x2f, 0xd8));
let theme = Theme::create_light_theme(brand)
    .with_radius_scale(0.0)          // 全方角
    .with_numeric_family("Cascadia Mono");
set_theme(cx, theme);

// 2. 只覆盖少量 token,其余沿用基础主题
let mut theme = Theme::dark().with_overrides(&ThemeOverrides {
    colors: ColorOverrides {
        brand_background: Some(Color::rgb(0x8b, 0x2f, 0xd8)),
        ..Default::default()
    },
    font_family: Some("Segoe UI Variable Text"),
    ..Default::default()
});
set_theme(cx, theme);

// 3. 就地修改当前主题(保留明暗/品牌)
update_theme(cx, |theme| theme.radius_scale = 0.0);

// 4. 覆盖 gpui-base 组件级主题(滚动条/可调整面板/图表/光标)
set_base_theme_overrides(cx, BaseThemeOverrides::new()
    .with_scrollbar(ScrollbarTheme::new().with_mode(ScrollbarMode::Hover))
    .with_cursor_blink(CursorBlink::steady()));

// 5. 持久化:启用 `serde` feature 后 Theme / ThemeOverrides 可直接 JSON 往返
let json = serde_json::to_string(&theme)?;
let restored: Theme = serde_json::from_str(&json)?;
```

`ThemeOverrides` 覆盖 scheme / brand / 任意语义色 / base·mono·numeric 字体 /
圆角缩放 / 控件高度;`BaseThemeOverrides` 覆盖 gpui-base 的组件级主题。
主题 JSON 序列化需启用 `serde` feature。`set_theme` 同时把主题投影到 gpui-base 的通用 token,
因此滚动条、文本选区、可调整面板等基础部件也会跟随明暗、品牌与高对比。
主题是全局的,不支持局部 `ThemeProvider`;RTL 也未实现。

## token 数据来源

所有数值来自 Fluent 官方 `@fluentui/tokens` 包(生成自 Microsoft 的 token
pipeline),逐文件核对:

| 类别 | 来源文件 | 内容 |
|---|---|---|
| neutral | `global/colors.ts` | `grey` 50 档(2–99) |
| brand | `global/brandColors.ts` | `brandWeb` / `brandTeams` / `brandOffice` 各 16 档 |
| status | `global/colors.ts` + `statusColorMapping.ts` | success=green、warning=orange、danger=cranberry |
| alias | `alias/lightColor.ts` / `darkColor.ts` | 约 180 个语义 token 的映射规则 |
| 排版 | `global/fonts.ts` / `typographyStyles.ts` | 10 档字号、17 个文本 preset |
| 间距 | `global/spacings.ts` | 0/2/4/6/8/10/12/16/20/24/32 |
| 圆角 | `global/borderRadius.ts` | 0/2/4/6/8/12/16/24/32/40/circular |
| 描边 | `global/strokeWidths.ts` | 1/2/3/4px |
| 动效 | `global/durations.ts` / `curves.ts` | 8 档时长、9 条 cubic-bezier |
| 高度 | Fluent 2 elevation 规范 | 6 档,key + ambient 双层 |

已知的官方数据特性:`brandOffice` 的 40→50 档亮度不单调(`#99482b` → `#a52c00`),
这是原始数据本身如此,测试按此放宽。

## 环境要求

- **Rust 1.100+**。最低版本由 `gpui-fast 0.1.22` 的传递依赖决定:
  1.98 / 1.99 会因 `trim_prefix_suffix` 等未稳定 API 报 `E0658`,
  1.100.0 已实际编译验证。Cargo 的 `rust-version = "1.100"` 会阻止更低版本。
- 依赖必须**别名成 `gpui`**:`gpui = { package = "gpui-fast", version = "0.1.22" }`。
  gpui-fast 的 proc-macro 生成 `::gpui::` 路径,改名会找不到符号。
- 平台层用 `gpui-fast-platform` 的 `application()` 启动。

### 网络

仓库的 `.cargo/config.toml` 显式清空了 `http.proxy`。原因是本机存在一个失效的
系统代理,`cargo` 会继承它并导致所有拉取超时。

## 键盘可达性

Tab 导航不是"给元素打个标记"就能工作的,这里有一段值得记住的链路:

1. **元素必须 `focusable()` + `track_focus(&handle)`。** 只设 `tab_stop()` 不够 ——
   元素根本不会获得焦点。
2. **进入 Tab 序列的标志在 `FocusHandle` 上。** `cx.focus_handle().tab_stop(true)` 才是
   注册点;元素上的 `.tab_stop()` 只是设置交互索引。`FocusHandle` 必须跨帧稳定,
   所以按元素 id 用 `window.use_keyed_state` 缓存。
3. **Tab 按键必须由全局观察者接管。** GPUI 的键盘事件沿**焦点链**分发;窗口里
   还没有焦点时(应用刚启动)这条链是空的,元素上的 `on_key_down` /
   `capture_key_down` 一次都不会被调用,第一次 Tab 永远建立不了焦点。
   `App::observe_keystrokes` 不依赖焦点,所以 [`Root`] 用它驱动遍历。
4. **Space / Enter 的激活交给 GPUI 内置的键盘点击。** 它在 keydown 登记、keyup
   触发 `ClickEvent`,并在焦点移走时取消。自己再写一遍 `on_key_down` 会让一次
   按键切换两次。

因此:**窗口内容必须包在 `Root` 里**,否则 Tab 不会工作。

```rust
cx.open_window(options, |window, cx| {
    let view = cx.new(|_| MyView);
    cx.new(|cx| Root::new(view, window, cx))
})
```

`Root` 是 `Render` 的 Entity 而不是 `RenderOnce`,因为 `observe_keystrokes` 返回的
`Subscription` 一旦被丢弃,观察就解除了。

### 已验证的键盘行为

`crates/fluent-components/tests/keyboard.rs` 用 GPUI 的测试运行时模拟真实按键:

| 场景 | 期望 |
|---|---|
| `tab` → `space` | Checkbox 切换一次 |
| `tab` → `space` | Switch 切换一次 |
| 仅 `space`(无焦点) | 不触发 |
| 禁用控件 + `tab` → `space` | 不触发(不进 Tab 序列) |
| `tab` → `space` ×3 | 切换三次 |
| 直接 `focus_next()` | 焦点落到控件上 |
| `tab` → `enter` | InfoButton 打开 Popover |
| `esc` | InfoButton 关闭 Popover,焦点回到按钮 |
| `tab` → `down` → `enter` | Select 打开、移动高亮并提交 |
| `tab` → `down` → `esc` | Select 关闭且不提交 |
| `tab` → `down` → `enter` | Dropdown 单选提交并关闭 |
| 多选 Enter/Space | Dropdown 切换且保持展开 |
| 输入 + `enter` | Combobox 提交高亮项,单选关闭 |
| 输入 + `esc` | Combobox 关闭并恢复选择文本 |
| `tab` → `space` | Accordion 收起当前项 |
| `tab` → `enter` | Accordion 展开下一项 |
| `tab` → `enter` | Breadcrumb 激活当前链接 |
| Nav Tab/Enter | 选择项、展开分类并选择子项 |
| Rating 方向键 | 加减评分,Home/End 到两端 |
| AvatarGroup Tab/Enter | 溢出头像回调隐藏人数 |
| InteractionTag Tab/Enter | 主区域点击、关闭段 dismiss |
| Tree Down/Right | 选择首节点并展开文件夹 |
| List Enter/Space | 单选/多选切换,方向键移动活动行 |
| Table 表头/行 | 点击表头切换排序,点行选择 |
| ColorPicker | 点击色块打开,Esc 关闭 |
| SwatchPicker Tab/Enter | 选择第一个色块 |
| TeachingPopover | Next 步进、末步 Finish 关闭 |
| Overflow | 窄容器显示 ⋯,菜单项选择后关闭 |
| Carousel | 下一页、页码方向键 + Enter、循环上一页、自动播放推进 |
| Carousel 拖拽 | 左拖超过 15% 页宽后翻页 |
| Carousel fade/groupSize | 分组后两页、末页卡片半宽 |
| Calendar | 点击选日、方向键 + Enter、header 进月视图并选月返回日视图 |
| Calendar 边界 | min/max/restricted 不可选;week 模式回调整周 |
| DatePicker | 点击打开、选日关闭、Esc 关闭、Enter 重开 |
| DatePicker 文本 | 输入 1/5/2027 + Enter 提交 |
| TimePicker | Down+Enter 选下一档、自由输入 14:45、18:00 越界 |
| Menu 子菜单 | 点击父项展开;悬停 500ms 自动展开、离开 500ms 收回 |
| RangeSlider | 两个拇指分别用方向键步进 |
| TagPicker | 打开、Down+Enter 添加标签、Backspace 删除 |
| MenuGrid | Tab 进入、Down 移动、Enter 激活 |
| `tab` → `right` | Slider 步进;点击轨道跳到对应值 |
| Toast timeout | 到时退场并移除;悬停暂停 |

注意测试里的 `tap()` 辅助函数要**补发 keyup**:测试框架只提供 keydown 模拟,
而键盘点击在 keyup 才触发。

## 浮层

`Popover` 直接建立在 `gpui_base::Popover` 上 —— 它是**自包含**的(用
`use_keyed_state` 管开关、内置定位器),锚点、外部点击关闭、Esc 关闭都由它负责,
不需要额外宿主。面板视觉是我们加的:`colorNeutralBackground1` 底、8px 圆角、
1px `colorNeutralStroke2` 描边、shadow16 双层阴影。

```rust
Popover::new("menu")
    .trigger(|open, _, _| Button::new("open").label("Open").into_any_element())
    .content(|_, _| Menu::new("m")
        .action("New file", |_, _, _| {})
        .separator()
        .action("Delete", |_, _, _| {})
        .into_any_element())
```

`Menu` 只是竖排列表,每个菜单项用 `gpui_base::Button` 做行为容器,因此可聚焦、
可用 Space/Enter 激活 —— 键盘可达性不需要单独实现。

### Dialog

`gpui-base` 的 `Dialog` 就已经是完整的模态实现:全屏遮罩、居中、**焦点陷阱**
(`focus_trap`)、无障碍 `modal` 标记、Esc 与遮罩点击关闭、回调顺序。而且它
**不需要宿主** —— `open` 时用 `absolute` + 视口尺寸自行覆盖。

所以我们的 `Dialog` 只做两件事:套 Fluent 的 Surface 外观,以及排版
Title / Description / Actions。

```rust
Dialog::new()
    .open(self.open)
    .title("Delete file?")
    .description("This action cannot be undone.")
    .action(Button::new("cancel").label("Cancel").on_click(/* 关闭 */))
    .action(Button::new("ok").label("Delete").primary().danger())
    .on_close(/* 关闭 */)
```

一个必须注意的层级问题:`Dialog` 的根元素是**全屏定位容器**,面板样式必须设在
`.popup(...)` 上。若误设在 `Dialog` 自身(`.style(...)`),背景与阴影会把整个
视口涂满 —— 我第一次就是这样,截图里整个窗口变成了白色。

`AlertDialog` 是同一套外观的语义变体,区别来自 Fluent 规范而非样式:
`role=alertdialog`(读屏器立即播报)、**点遮罩不能关闭**(必须显式选动作)、
确认与取消走 `on_ok`/`on_cancel` 决策钩子。这些都由 `gpui_base::AlertDialog`
提供。

## 文本输入

编辑内核**直接复用 gpui-kit 的 `gpui-base`**,不做自研。它提供 rope 存储、光标、
选区、鼠标点击定位、词级移动、IME 组字、撤销栈 —— 五万行量级的工程积累,自己
重写既没有收益,也几乎不可能做对中文输入法。

`fluent-components::TextInput` 只负责 Fluent 外观:背景、描边、圆角、内边距、
三档高度、校验态;文本与光标交给 `gpui_base::Input`。

```rust
// InputState 需要窗口上下文(它要接平台 IME)
let state = cx.new(|cx| InputState::new(window, cx).default_value("Fluent 2"));
TextInput::new(state).invalid(false)
```

### 输入框必须用 `InputBase` 包一层

gpui-base 把输入拆成两层,这个分层不能省:

| 层 | 职责 |
|---|---|
| `InputBase` | 外框:带唯一 element id、焦点、禁用、padding 点击转发 |
| `Input` | 编辑引擎本体(rope、光标、选区、IME) |

只渲染 `Input`(编辑引擎本身)时,单个输入框能工作,但**同一窗口的第二个起,
选区高亮不绘制** —— 因为编辑引擎内部用固定的 element id,缺了外框提供的
命名空间边界。症状极具迷惑性:选区数据正常(`selected_range` 有值)、Ctrl+A/C
正常(能复制出来),只是看不见高亮。

正确组装(照 gpui-kit 的 component 层):

```rust
InputBase::new(unique_id)
    .semantic_owner(state.entity_id())
    .focused(focused)
    .disabled(disabled)
    .on_mouse_down(/* 把外框 padding 的点击转发给内部 */)
    .child(Input::new(&state))
```

我们还踩过另一个相关的坑:直接渲染 `Input` 并给它**自绘选区**能绕过现象,但那是
掩盖问题 —— 换成 `InputBase` 之后,上游的绘制本身就正确了。

### 两个必须记住的坑

1. **`gpui-base` 的 `gpui-fast` feature 会让 exe 无法启动。** 它启用了
   `windows-manifest-provided-by-host`(假设清单由 gpui-shell 提供),而 Cargo 的
   feature 是并集 —— gpui-fast 因此跳过清单嵌入,缺少清单的 exe 在 Windows 上
   加载失败:进程直接退出,退出码 127,**没有任何输出**。解法是在自己的
   `build.rs` 里用 `embed-resource` 补上(见 `examples/gallery/build.rs`)。
2. **初始化只有一条路径。** `gpui_base::init` 负责注册它的 `GlobalState`;任何
   "换个入口初始化主题"的快捷函数都必须先调它,否则输入框一创建就 panic。

## 与 Fluent 官方实现的逐组件对照

本轮把 `@fluentui/react-*` v9 的 `use*Styles.styles.raw.js` 全部拉下来,逐个组件
核对尺寸、间距、取色 token 与状态规则;WinUI 3 的 XAML 模板
(`microsoft/microsoft-ui-xaml`, `controls/dev/CommonStyles`)作为抽查补充:
Button / CheckBox / TextBox 的 32px 高度、4px 圆角、14px 字号与之一致。
两端有差异时以 React v9 为准,例如 ContentDialog 的 MaxWidth 是 548
(React 是 600)、ToolTip padding 是 `9,6,9,8`(React 是 `4,11,6,11`)。

| 组件 | 对照后修正 |
|---|---|
| `Button` | appearance × color × shape 三轴(见下节);minWidth 64/96;`icon` / `iconPosition` / `ariaLabel` / `disabledFocusable`;Toggle/Compound/MenuButton 同样透传 `ariaLabel`,SplitButton 另有 `menuAriaLabel`;icon-only 24/32/40;焦点是 1px 描边 + 1px inset,不改底色;hover/pressed 用 100ms `durationFaster` + `curveEasyEase` 过渡(spring 实现) |
| `ToggleButton` / `CompoundButton` / `MenuButton` / `SplitButton` | 复用 Button 的行为与 100ms 过渡:ToggleButton 的 checked 用 selected 配色(isAccessible 转品牌实心);CompoundButton 双行(主 14/16 semibold、副 12/14 regular,40px 图标,8/14/18 padding);MenuButton 尾随 12/16px ChevronDown,展开用 selected 配色;SplitButton 主段去右圆角、菜单段去左圆角并画 1px 分隔线,菜单段最小宽 24/32/40 |
| `Badge` | 尺寸表 6 / 10 / 16 / 20 / 24 / 32,minWidth=height;padding 4 / 6 / 6 / 8;字号只有两档(≤small 用 caption2Strong,≥medium 用 caption1Strong);取色改为 palette(red / darkOrange / green / yellow)+ important/informative 用中性色;新增 `icon` / `iconPosition` |
| `Checkbox` / `Switch` / `Radio` | 选中态改用 `colorCompoundBrand*`;新增 Checkbox 的 `size`(16/20)与 `shape`(square/circular)、Switch 的 `size`(40×20 / 32×16)与 `labelPosition`(above/after/before)、Radio 的 `labelPosition`(after/below);indicator/track 四周 8px 外边距、label 8px 内边距,行高 32(switch 36);hover/pressed 全部走对应 token;switch 未选中轨道改为 1px 描边透明胶囊,thumb 200ms `durationNormal` + `curveEasyEase` 滑动 |
| `SearchBox` | Input + Fluent `Search` 图标 + 清除按钮 `Dismiss`(值非空时);最大宽 468,左右内边距 6/8/10,点击清除会清空 `InputState` |
| `Link` | `appearance` default / subtle、`inline`、`disabled`;默认品牌链接色,hover/pressed 换色并出下划线;焦点用下划线近似 Fluent 的双下划线 |
| `InfoLabel` | Label + Fluent `Info` 图标按钮(Popover Small/12px 内边距);图标 16px、Foreground3,hover 转 Foreground1;可 Tab 聚焦,Enter/Space 开合,Esc 关闭并归还焦点 |
| `Image` | `fit` default / center / contain / cover / none、`shape` square / rounded / circular、`bordered`、`shadow`(shadow4)、`block`;圆角裁剪由外层容器负责 |
| `Avatar` | 13 档尺寸(16…120)、circular / square、`active` + `activeAppearance` ring/shadow(inactive 0.8 透明度);image → icon → initials → name 推导;color(brand/neutral/colorful/red/orange/yellow/marigold/green/berry);右下角可叠 PresenceBadge(尺寸随手像缩放) |
| `AvatarGroup` | layout stack(叠放)/ spread(平铺)/ pie;size、max + `+N` 溢出头像、onOverflowClick、自定义 overflow;头像间 2px 背景分隔环;pie 按 Fluent 扇形几何:根节点圆形裁剪,2 槽位左右对半、3 槽位左半圆 + 右上/右下四分之一,分隔缝 2/3/4px;gpui 无 transform,3 槽位右侧以完整子元素扇区裁剪代替缩放 |
| `TagPicker` | options / selectedOptions·defaultSelectedOptions / selectionMode single·multiselect / appearance·size / open·defaultOpen / placeholder·disabled·invalid / onSelectionChange·onOpenChange;选中项以 Tag 排在输入框内、可逐个关闭;输入过滤、Down/Up/Enter/Backspace/Esc;`group_header` / `group` 渲染 `TagPickerOptionGroup` 标题;role=ComboBox + ListBox |
| `Tag` | appearance filled / outline / brand、size extra-small / small / medium、shape rounded / circular;`icon`、`secondary_text`、`dismissible` + `on_dismiss`;filled 用 NeutralBackground3,outline 用 1px NeutralStroke1 |
| `InteractionTag` / `TagGroup` | 主区域与关闭段各自可聚焦、独立 hover/pressed;appearance × size × shape、selected / disabled、onClick / onDismiss;TagGroup 是 role=list 的换行容器,gap 8 |
| `MessageBar` | intent info / success / warning / error、layout singleline / multiline、shape rounded / square;标题、正文、操作槽、关闭按钮;底色用 status subtle 背景,意图图标用 Fluent filled 图标 |
| `Toast` / `ToastHost` | 命令式队列:show(options) / dismiss / dismissAll;intent info/success/warning/error、title/body/action、timeout(默认 5s,None 常驻);320px、shadow8、1px 透明描边;测量内容高度后以 200ms 高度+透明度进场、100ms 退场,栈内其余项随高度平滑移动;悬停暂停自动消失并保留剩余时间;最多保留 5 条,超限时最旧项动画退出 |
| `Drawer` | open / position start·end·bottom / size 320·592·940·full / title / separator / closable;焦点陷阱、Esc、遮罩关闭与焦点归还复用 gpui-base Sheet;面板 400ms 从停靠侧滑入,关闭时滑出并让遮罩同步淡出,400ms 后卸载(退场期间 BaseSheet 保持挂载) |
| `TeachingPopover` | target / steps / open·defaultOpen / step·defaultStep / appearance neutral·brand / dontShow;标题+关闭、正文、Don't show again、1 of N、Back/Next(末步 Finish);onOpenChange / onStepChange / onFinish / onDontShow;定位与 Esc/外部关闭复用 Popover;步骤切换/首次打开时内容区 200ms 淡入,generation 保证回退到旧步骤也重播 |
| `Accordion` | collapsible / multiple / openItems / defaultOpenItems / onToggle(value, open, openItems);appearance transparent / filled / subtle、size 32/44/56、图标 start/end;面板展开/收起先测量内容高度,再做 200ms 高度+透明度过渡并裁剪溢出,收起动画结束才卸载(unmountOnExit) |
| `Breadcrumb` | size small(24)/ medium(32)/ large(40)、可替换 divider;item 支持 icon / href / current / disabled / on_click;非当前项 Tab 可达并出焦点环,hover 下划线;`max_items` 显式折叠 + 容器宽度不足时自动把中间项收进 `…` Popover 菜单,宽度恢复自动展开 |
| `Select` | 与 Input 同源的 appearance × size、invalid / disabled;`value` / `defaultValue` / `onChange`;自绘 Listbox(4px 圆角、shadow16、宽度跟随触发器);Down/Up 打开并移动高亮,Home/End 与字母 typeahead,Enter/Space 提交,Esc 取消并归还焦点 |
| `RangeSlider` | value·defaultValue `{start,end}` / min·max·step / size small·medium / vertical·length / disabled / onChange;双拇指 role=slider,方向键步进、Home/End、PageUp/Down,拖动按最近拇指拾取并保持 start ≤ end |
| `Slider` | size small(轨道 2 / 拇指 16 / 高 24)/ medium(4 / 20 / 32);vertical + length;min / max / step;value / defaultValue / onChange / onRelease;轨道 NeutralStroke1 + CompoundBrandBackground,拇指白底品牌环,hover 加深,聚焦 2px 焦点环 |
| `ColorPicker` | 行为复用 gpui-base ColorPickerState(颜色/预览/hex/HSLA 滑杆/开合);触发器 24/32/40 色块,面板含 44px 预览、hex 输入与 H/S/L/A 滑杆;value/defaultValue/onColorChange/onOpenChange |
| `ColorSwatch` / `SwatchPicker` | 色块 20/24/32、rounded/circular/square;选中品牌描边 + 对比色 ✓;SwatchPicker 为 role=radiogroup,每个色块可聚焦、单选 |
| `Persona` | avatar / name / primaryText / secondaryText / tertiaryText / quaternaryText / presence / presenceOnly / textAlignment(start/center);primary body1 semibold,其余 caption1 逐级变浅 |
| `Toolbar` | 行为复用 gpui-base Toolbar(role=toolbar、方向键循环焦点、纵向 Up/Down);1px NeutralStroke2、4px 圆角、NeutralBackground1 底;`size` small(0/4)/ medium(4/8,默认)/ large(4/20) padding,并同步 `ToolbarButton` / `ToolbarToggleButton` / `ToolbarRadioButton` 的控件高度(24/32/40);`divider()` 与 `ToolbarGroup`(分组内同样继承 size) |
| `Overflow` | 自动测量可用空间,放不下的项收进尾部 MoreHorizontal 图标 Popover 菜单;`overflowAxis` horizontal/vertical、`overflowDirection` start/end、`padding`(默认 10)、`minimumVisible`、`measureGap`(内部 gap 默认计入)、`hasHiddenItems`、`menuContent` 自定义菜单、`grouped_menu_content` 接收按 group_id 聚合的 OverflowGroup 列表、`group_label` 为分组提供标题、`OverflowHandle::update_overflow()` 命令式重算、`OverflowItem::group_id` 分组、每项 icon/disabled/onClick、`onOverflowChange` 上报 `hasOverflow`、逐项与逐组可见性;默认菜单按 group_id 分区;每项与菜单项都可聚焦、Enter/Space 激活;容器与菜单使用 role=group/menu |
| `Carousel` | cards / activeIndex·defaultActiveIndex / onActiveIndexChange、appearance flat·elevated、groupSize(数字或 auto)、align start·center·end、circular、draggable、motion slide·fade、navLayout 五种、autoplayButton + interval;页码 tablist(左右键移焦点、Home/End、Enter/Space 跳页),卡片 tabpanel;slide 用弹簧平移,fade 300ms 交叉淡入;auto 在布局后用 viewport 宽度与 auto-size 卡片自然宽度计算每页数量(含 gap),窗口尺寸变化会重算;拖拽释放时按最近 120ms 速度做惯性投影(快速短滑不足 15% 也能翻页,慢速短拖回弹)。已知差异:无 inert/aria-live(平台) |
| `Calendar` | value·defaultValue / displayedDate·defaultDisplayedDate / layout legacy·auto·sideBySide·overlay / view day·month·year / dateRangeType day·week·workWeek·month / min·max·restricted / workWeekDays / firstDayOfWeek·firstWeekOfYear·showWeekNumbers / today·showGoToToday·showCloseButton / highlightCurrentMonth·highlightSelectedMonth / strings / getMarkedDays;onSelectDate(date, range)、onNavigateDate、onViewChange、onDismiss;日/月/年三个网格方向键+Home/End/PageUp/Down+Enter/Space,跨月自动翻页并移交焦点;月份格与年份格按 min/max 禁用(禁用配色、不可点击、aria-disabled);sideBySide 时 day 网格 + 1px 分隔线 + month 网格并排,goToToday 排在 month 列底部;overlay 时 header 在 day/month 间切换;220px 紧凑面板、28px 日格、40px 月格;formatters(formatDay/Month/Year/MonthDayYear/MonthYear)覆盖日期文本;goToToday 在已显示今天月份时禁用、点击只导航不改选中。auto 按窗口宽度 440px 阈值在 sideBySide / overlay 间切换;CalendarStrings 含周数/选中日期/今天日期/月·年头部/标记日期的读屏模板,周数格与网格标签按模板输出,标记日期显示 4px 圆点 |
| `DatePicker` | value·defaultValue / open·defaultOpen / placeholder·disabled·invalid·size·appearance·underlined·borderless·width / minDate·maxDate·restrictedDates / today·initialPickerDate / firstDayOfWeek·firstWeekOfYear·showWeekNumbers·showGoToToday·showCloseButton·isMonthPickerVisible / allowTextInput·formatDate·parseDateFromString·required·allFocusable / inlinePopup·openOnClick·disableAutoFocus·positioning(position·align·offset)·calendarProps·textField / onSelectDate·onOpenChange·onValidationResult;Fluent Input 外观与焦点底边强调条,弹层复用 Popover+Calendar,inlinePopup 直接排在输入框下方;Enter 提交、blur 只校验(required/invalid/out-of-bounds) |
| `TimePicker` | value·defaultValue / open·defaultOpen / startHour·endHour(exclusive)·increment(默认 30) / hourCycle h11·h12·h23·h24 / showSeconds / freeform·clearable / formatTime·parseTimeFromString / onTimeChange·onOpenChange·onValidationResult;以内核 Combobox 提供输入、下拉、键盘与清除;自由输入按 Enter 解析并校验范围 |
| `Nav` | selectedValue / defaultSelectedValue / onSelectedChange;item 支持 icon / badge / disabled / href;NavCategory 可展开(子项缩进 32px)、NavSectionHeader、NavDivider;选中态 3px 品牌指示条 + semibold;`tabbable`(默认 false)单一 Tab 停靠点 + Up/Down/Home/End 移动、Left/Right 收起/展开分类并进入子项,设为 true 时每项进入 Tab 序;`max_items` 显式折叠,`collapse_width` + `narrow_max_items` 在窄容器下自动把多余根级条目收进 More 菜单(分类/分组/分隔线在菜单中展开),宽度恢复自动展开 |
| `NavDrawer` | `open` / `position` start·end·bottom / `size`(不传为 260,small 320·medium 592·large 940·full)/ `aria_label` / `tabbable`;`nav(Nav)` 设置内容并把 tabbable 透传给 Nav;内部复用 Drawer 的面板与遮罩,但去掉标题栏、关闭按钮与分隔线,内容 padding 为 0 让 Nav 行贴边;焦点陷阱、Esc/遮罩关闭、400ms 滑入/滑出;`on_open_change` 上报开合,用于受控写回 |
| `Tree` | 行为复用 gpui-base Tree:Up/Down 选择、Left/Right 收起/展开、Enter 切换、点击与滚动;Fluent 行高 32/28、每级缩进 16px、Chevron 展开箭头、图标槽、选中/hover/焦点环;selected / on_select / on_expand;`selection_mode` single / multi,多选在展开箭头后渲染 16px 复选框,点击或 Space 切换,selected_items 受控 + on_selection_change 上报;`draggable(true)` + on_move 提供浮动拖拽预览、Before/After/Inside 投放指示(文件夹中部为 Inside,禁止拖入自身子树),组件不自动改数据 |
| `List` | gpui 可变高度 `list` 虚拟化:每行按内容测量(最小 40、上下 padding 8,带 secondary text 自然变高),`ListItem::height` 可显式覆盖,内容签名变化时 remeasure;`ListGroup::new(...).item(...)` + `List::group` 渲染 32px 分组标题(不可选、键盘导航跳过);selectionMode single / multiselect / none、selectedItems / defaultSelectedItems、onSelectionChange;整表一个 Tab 停靠点,Up/Down/Home/End 移动活动行并滚动到可见区,Enter/Space 切换;图标/次要文字、选中与焦点环 |
| `Table` / `DataGrid` | 语义结构复用 gpui-base Table 部件;selectionMode none/single/multiselect、selectedRows/defaultSelectedRows、onSelectionChange;受控排序 sortState/defaultSortState、onSortChange(点击表头循环 asc/desc/none);small 32 / medium 44 行高、表头 semibold、多选 16px 复选框(全选/半选)、选中行 3px 品牌条;`resizableColumns` 拖拽列右缘调整宽度(最小 48px,onColumnResize 连续上报),`reorderableColumns` 拖拽表头重排(跨过相邻列中心即换位,onColumnReorder 上报新顺序,重排拖拽不会触发排序) |
| `Rating` | value / defaultValue(f32) / max / step 0.5·1 / size / color(marigold/neutral/brand)/ disabled / readOnly;canvas 星形(空心为 EvenOdd 轮廓),点击按指针横向位置取整或半星,悬停预览、方向键按 step 步进、Home/End;RatingDisplay 按 value 小数比例裁剪填充,支持 max/count/compact |
| `Dropdown` | 组合式下拉:`multiselect` / `clearable` / `OptionGroup` / `Divider`;`selectedOptions` / `defaultSelectedOptions` / `onOptionSelect(optionValue, optionText, selectedOptions)`;单选提交后关闭,多选保持展开;悬停触发器把箭头换成清除按钮 |
| `Combobox` | 可编辑输入框 + Listbox:appearance × size、`multiselect` / `freeform` / `clearable` / `selectedOptions` / `on_option_select` / `on_change`(文本过滤);Down/Up 移动、Enter 提交、Esc 恢复输入、点击外部关闭;输入用真实 `InputState`,组件按 id 自建缓存 |
| `TextInput` / `Textarea` | 水平 padding 改为 8 / 12 / 18;invalid 用 `colorPaletteRedBorder2`;聚焦底边永远 2px `colorCompoundBrandStroke`(invalid 时也一样);Textarea min/maxHeight 40/52/64 与 200/260/320;新增 `appearance`(outline / underline / filled-darker / filled-lighter)、`contentBefore`/`contentAfter`(有内容时 root padding 6/10/12 + 编辑器补 2/2/6)与 `input_type` text/email/password/number/search/tel/url(password 使用 gpui-base masked 字符遮蔽),hover 底边/描边用对应 token |
| `NumberInput` | SpinButton 几何:左侧 8/10、右侧 24px 步进列、按钮半高;按钮文字 `Foreground3` + hover/pressed 色;聚焦底边同样加粗;`appearance` 同上(无 Textarea 的 underline 限制,SpinButton 官方支持 underline) |
| `Divider` | 内容两侧 12px;线色/内容前景色按 appearance 取;新增 `alignContent`(start/end 侧线限制 8px);纵向 inset 改为上下 12px;纵向带内容 minHeight 84 |
| `Icon` | `IconName` 全部 3025 个 CamelCase 常量、`size`、`style(IconStyle::Regular/Filled/Color)`、`filled`、`color` / `hsla`;Fluent System Icons SVG 按最接近尺寸取资源,用 `text_color` 着色;每个图标数据由独立函数引用,未使用的图标由链接器自动裁剪;装饰性图标不单独进 Tab 序 |
| `Progress` | API 改为 `value` / `max` / `thickness` / `shape` / `color`;轨道 `NeutralBackground6`、填充 `CompoundBrandBackground`、状态色用 palette;indeterminate 3s 滑动 |
| `Spinner` | 尺寸补 `extra-tiny`;16..44 八档;线宽 2/3/4;标签字阶随尺寸;`labelPosition` 补 `above`;1.5s 整环旋转 + 弧长 30°..255° 往返 |
| `Skeleton` | API 改为 `animation` / `appearance` / `shape` / `size`;用 `NeutralStencil1/2`;wave 3s、pulse 1s |
| `Tabs` | 新增 `size` / `appearance`(transparent / subtle / subtle-circular / filled-circular);padding 6/6、12/10、16/10;选中文字是 `Foreground1`(不是品牌色);指示条 3px `CompoundBrandStroke` 并两端缩进;悬停浮出待选条;选中指示条由 strip 层统一绘制,测量 tab 位置后用 spring 跨 tab 滑动(300ms);胶囊外观无下划线,自带 pill 底色与 6/8px 间距 |
| `Label` | 尺寸直接对应字号(12/16、14/20、16/22),默认 regular;large 固定 semibold;必填星号 4px 间距;`required_text` 支持自定义必填标记 |
| `Field` | 横向布局 33% / 1fr;竖向标签 2px 内边距 + 2px 外边距;校验消息用 palette 前景色并带 12px 状态图标 |
| `Card` | 圆角 2 / 4 / 6;gap 与 padding 同值;filled / filled-alternative 用 shadow4(交互 hover 抬到 shadow8),outline/subtle 无阴影;新增 `selected` 与 `on_click`(hover/pressed 换色) |
| `CardHeader` / `CardPreview` / `CardFooter` | CardHeader:`image`(`image_size`,默认 32)/ `header` / `description` / `action`;按 Fluent 三列语义布局:图片固定列(右 margin 12)+ 文字列(1fr,标题/说明两行、无行距)+ action 固定列(左 margin 12),整体垂直居中;CardPreview:贴边内容并裁剪;CardFooter:左侧内容 + 右侧 action(自动推到最右) |
| `Tooltip` | **默认改为浅色气泡**(normal);inverted 才用 `BackgroundStatic`;maxWidth 240;padding 4/11/6;1px 透明描边;shadow8;内容槽支持纯文本与任意 `AnyElement`(`FluentTooltip::content` / `TooltipExt::tooltip_rich`,工厂每次显示重建);`TooltipOptions` 暴露 appearance / withArrow / showDelay / relationship;`tooltip_with_arrow` / `tooltip_inverted_with_arrow` 用 canvas 画 9×6 下方箭头 |
| `Popover` | appearance normal / inverted / brand;半径 4、1px 透明描边、shadow16(ambient 0 0 2);`size` 12/16/20;`withArrow` 按 size 画 6/8px 高箭头,方向随 anchor;菜单用 `padding(4)`;入场 400ms `durationSlower` 淡入、受控关闭 250ms 淡出后卸载(滑动因无 transform 未做) |
| `MenuGrid` | circular(默认 true)、MenuGridGroup + 组头、MenuGridItem 的 icon / sub_text / firstSubAction / secondSubAction / submenu / disabled / onClick / aria-label;MenuGridRow + MenuGridCell(span) 支持一行多格的非对称网格;子菜单用右侧 MoreHorizontal 图标触发器(Popover);role=menu,上下键跨行、左右键跨格、Home/End、首字母跳转、Enter/Space 激活 |
| `Menu` | 面板 4px / 138–300;项最小高 32、padding 6、文字 `Foreground2`;分隔线 -5px 吃到面板边缘;`MenuItem` 支持 `secondaryText` / `subText` / `icon`、`MenuItemCheckbox`(16px checkmark)、`MenuItemRadio`、`MenuItemSwitch`(32×16)、`MenuGroupHeader`(32 高、12px semibold);`Menu::submenu` / `MenuItem::submenu` 用右侧锚定的嵌套 Popover,父项显示 ChevronRight 图标;`hoverDelay`(默认 500ms)与 `openOnHover`(子菜单默认 true)控制悬停自动展开、离开同延迟收回(父项与子菜单面板都算 hover 区域),点击仍可切换 |
| `Dialog` / `AlertDialog` | 标题 subtitle1(20/28);区块间距 8;maxWidth 600;描述用 `Foreground1`;遮罩与面板 250ms `durationGentle` 淡入,关闭时保持挂载 250ms 淡出后卸载(缩放 0.85→1 因无 transform 未做) |
| `RadioGroup` | 组本身无 gap,间距来自每个 Radio 的 8px margin |
| `PresenceBadge` | 7 种状态(available/away/busy/dnd/offline/out-of-office/unknown)、6 档尺寸(6/10/12/16/20/28);用 marigold/lightGreen/berry 色阶与 1px Background1 描边环;状态图标用 Fluent SVG |
| `Text` | 新增 `wrap`(默认 true,false 时 nowrap);逐档核对官方 `typographyStyles`:100–600 的字号/行高 10/14、12/16、14/20、16/22、20/28、24/32 全部一致;weight regular/medium/semibold/bold、font base/monospace/numeric 也对齐。gpui 没有 text-justify,`align="justify"` 退化为 start |
| `OtpInput` | Fluent 2 的 React v9 与 WinUI 3 都**没有 OTP 组件**,无上游可对照;按通用输入框规则自定为 40×48 格、1px `NeutralStroke1`、当前格 2px 品牌描边、Body2 居中 |

| 尚未覆盖 | 说明 |
|---|---|
| 弃用的 shadow 外观 | `filled-darker-shadow` / `filled-lighter-shadow` 未实现(官方已标记 deprecated) |
| Textarea 的 underline | Fluent 的 Textarea 本身没有 underline;传入会得到无描边透明框 |

| Image 的 alt | gpui `Img` 不支持无障碍标签,`alt` 未暴露 |

### 动效与交互态

Fluent 用 CSS `transition` 达成的效果,gpui 没有对应能力,本库用两种办法逼近:

| Fluent 动效 | React 参数 | 本库实现 |
|---|---|---|
| Button hover/pressed 变色 | 100ms `curveEasyEase`,background/border/color | 自己按时间推进 + 精确 cubic-bezier 插值 base→hover→pressed(文字/图标色同步);每帧 `request_animation_frame`,不走 spring(spring 起步过快且会过冲) |
| Switch thumb 滑动 | 200ms `curveEasyEase`,transform | `with_spring(Duration::Normal)` 定位 thumb,可中断/重定向 |
| Dialog 遮罩/面板入场 | 250ms `curveDecelerateMid`,opacity + scale | 250ms 淡入(scale 没有 transform,未做) |
| Popover 入场 | 400ms `curveDecelerateMid`,fade + 10px 方向滑动 | 400ms 淡入(滑动未做) |
| 输入框底部强调条 | 200ms `curveDecelerateMid`,scaleX(0→1) | 左右 inset 从 50% spring 到 0,从中心展开/收回 |
| Tab 指示条 | 300ms `curveDecelerateMax`,translate+scale | 测量 tab 位置后,共享指示条用两个 spring(位置/长度)从上一个 tab 滑到新位置 |
| Checkbox/Radio/Switch 按下 | pressed token 换色 | 用 keyed state 记录 mouse down/up + `window.refresh()`,按下时切到 pressed token(不用 hover 近似) |
| Spinner / Skeleton / Progress | 1.5s / 3s·1s / 3s 循环 | 已实现(`with_animation`) |

Spring 参数在 `fluent-base::motion` 里由 Fluent 的 `Duration` 反推(临界阻尼),
`Curve` 则提供精确的 cubic-bezier 缓动函数;新组件应复用这两个入口,不要手写毫秒数。

## API 设计原则

**公开方法与参数严格对齐 Fluent UI 2 文档**,而不是按实现方便来命名。最典型的
例子是 Button:它有**三个正交轴**,不是一个大枚举。

| 属性 | 取值 | 作用 |
|---|---|---|
| `appearance` | `secondary`(默认)/ `primary` / `outline` / `subtle` / `transparent` | 填充方式 |
| `color` | `neutral`(默认)/ `brand` / `danger` | 色相 |
| `shape` | `rounded`(默认)/ `circular` / `square` | 圆角形状 |
| `icon` / `iconPosition` | 任意元素 / `before`(默认)或 `after` | 图标;只有图标时自动变 icon-only 尺寸 |
| `disabledFocusable` | bool | 视觉禁用但仍可 Tab 聚焦 |

```rust
Button::new("delete").label("Delete").primary().danger()   // 红色实心
Button::new("cancel").label("Cancel").secondary().danger() // 红描边、透明底
```

**`danger` 是 `color` 不是 `appearance`** —— 这是很容易做错的地方。把它塞进
appearance 会得到一个"六选一"的枚举,然后你会发现无法表达"危险色的描边按钮"。

同样的对齐也应用在其它组件上:

```rust
// checked: boolean | 'mixed'
Checkbox::new("all").checked(Checked::Mixed)          // 半选:品牌填充 + 白色减号
Checkbox::new("x").checked(true)                       // bool 也能直接传(From<bool>)

// labelPosition: 'after' | 'before'
Checkbox::new("y").label("同意").label_position(LabelPosition::Before)
```

## 与 gpui-base 的分工

**交互行为一律不自己写。** 按钮的 role/禁用/Tab/Space 激活、复选框与开关的状态机、
输入引擎、Tab 遍历与焦点陷阱,全部来自 `gpui-base`。本项目在它之上只做两件事:

1. **把 Fluent 的视觉规则翻译成样式**(六种按钮外观、焦点加粗描边、品牌色状态);
2. **补它没有的东西**(Fluent token 体系、品牌色阶生成、`TextInput` 外框等)。

判断标准很简单:能描述成"颜色/间距/圆角/字体"的,我们做;能描述成"状态/焦点/键盘/"
"无障碍语义"的,用 gpui-base。

已迁移:`Button`、`Checkbox`、`Switch`、`Radio`、`RadioGroup`、`TextInput`、
`Textarea`、`NumberInput`、`OtpInput`、`Tabs`、`Root`。`Progress` 没有交互行为,
只做展示,不存在"行为该由谁拥有"的问题。

## 致谢

本项目的**行为层**大量复用 [gpui-kit](https://github.com/longbridge/gpui-kit)
的 `gpui-base`(Apache-2.0):文本输入引擎、根容器、焦点管理、浮层与焦点陷阱等
基础设施均由其提供。设计 token 数值来自 Microsoft 的
[@fluentui/tokens](https://github.com/microsoft/fluentui)。没有这两个项目,这个
组件库不可能在合理时间内达到可用状态。

本项目自身采用 [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)。

图标来自 [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)(MIT),
经 npm 包 `@fluentui/svg-icons@1.1.348` 固定版本;完整资源与许可见
`crates/fluent-icons/assets/NOTICE`。

## 运行

```bash
cargo test --workspace        # token 层与 base 层单测,不需要 GPU
cargo run -p gallery          # 组件展示应用(跟随系统明暗)
cargo run -p gallery -- --dark  # 以暗色启动,便于对照截图
cargo run -p fluent-story -- calendar  # 单组件 WebAssembly/native 示例(默认 button)

# 图标默认全部可用;最终二进制只保留代码实际引用到的图标。
```

## 平台与测试

**WebAssembly:** `fluent-tokens` / `fluent-base` / `fluent-components` /
`fluent-icons` 均可编译到 `wasm32-unknown-unknown`:

```bash
rustup target add wasm32-unknown-unknown
cargo check -p fluent-components --target wasm32-unknown-unknown
```

动画/拖拽计时使用与 `BackgroundExecutor::now()` 相同的 `Instant`(wasm 下为
`web_time::Instant`)。gallery 的 web 构建还受上游 `wasm_thread` 影响,需要
nightly 或 `RUSTC_BOOTSTRAP=1`。

**无障碍:** 组件输出 Fluent 对应的 role / aria-label / aria-selected /
aria-expanded / aria-disabled / aria-checked 语义;Tab 序、焦点环、焦点陷阱、
Esc/遮罩关闭与高对比主题由组件或 gpui-base 提供。`tests/keyboard.rs` 通过
`debug_a11y_tree_json()` 检查名称与角色,覆盖日历、表单和核心控件。

**集成测试:** 116 个 `#[gpui::test]` 使用 `VisualTestContext` 模拟真实按键、
点击、焦点与 a11y 激活,覆盖键盘导航、浮层、动画时序和状态写回。截图/像素
回归依赖 gpui 的 `VisualTestAppContext`(macOS 真实渲染),Windows 上不运行。

## 状态

已实现并通过编译与视觉验证:

| crate | 内容 |
|---|---|
| `fluent-tokens` | grey 50 档、brand 16 档(含 OKLCH 生成器)、status 三色、light/dark 完整 alias 映射、`Theme::high_contrast(Black/White)` forced-colors 调色板、`Theme::create_light_theme/create_dark_theme`、`ThemeOverrides`/`ColorOverrides` 局部覆盖、numeric font、`serde` 可选序列化、字阶 17 个 preset、间距/圆角/描边/动效/高度 |
| `fluent-base` | 主题 global 与 `cx.theme()`、`set_theme`/`set_brand`/`update_theme`,并把 Fluent 主题同步为 gpui-base 的通用 token(scrollbar/selection 等基础部件跟随主题);`BaseThemeOverrides` 可覆盖滚动条/面板/图表/光标闪烁;`ControlSize`、颜色与几何桥接、`StyleBuilderExt` |
| `fluent-icons` | 完整 Fluent System Icons(`@fluentui/svg-icons@1.1.348`,3025 个名称/约 2.1 万 regular·filled·color SVG);全部名称可引用,构建时按图标生成独立 `include_bytes!` 函数,最终二进制由链接器 DCE 只保留实际使用的图标 |
| `fluent-components` | **操作**:`Button`(appearance × color × shape × size)、`ToggleButton`、`CompoundButton`、`MenuButton`、`SplitButton`<br>**选择**:`Select`、`Dropdown`(单选/多选/分组/清除)、`Combobox`(可编辑/多选/freeform)、`TagPicker`、`Checkbox`(三态)、`Switch`、`Radio`、`RadioGroup`<br>**输入**:`TextInput`、`SearchBox`、`Textarea`、`NumberInput`、`Slider`、`RangeSlider`、`SpinButton`(NumberInput 别名)、`ColorPicker`、`SwatchPicker`、`OtpInput`、`Calendar`、`DatePicker`、`TimePicker`、`Label`、`InfoLabel`、`Field`、`Link`<br>**导航**:`Tabs`、`Breadcrumb`、`Accordion`、`Toolbar`、`Nav`、`NavDrawer`、`Tree`<br>**展示**:`Text`(六级字号 + wrap)、`Divider`、`Icon`、`Image`、`Avatar`、`AvatarGroup`、`Persona`、`Tag`、`InteractionTag`、`MessageBar`、`Rating`、`List`、`Table`、`Overflow`、`Carousel`、`Badge` / `CounterBadge` / `PresenceBadge`(appearance × color × shape × size)、`Card`、`Progress`、`Spinner`、`Skeleton`<br>**浮层**:`Popover`、`Menu`、`MenuGrid`、`Dialog`、`AlertDialog`、`Drawer`、`TeachingPopover`、`Tooltip`(属性式)、`ToastHost` |

gallery 已验证:light / dark / high-contrast 主题、品牌切换(Web ↔ Teams)、受控状态写回与重绘。
键盘路径由 `tests/keyboard.rs` 的 116 个集成测试覆盖。

### 已知限制

- **图标按引用自动裁剪。** `fluent-icons` 编译全部 3025 个名称,但每个图标
  的数据只由其 `IconName` 常量引用的独立函数持有;代码没引用到的图标不会
  进入最终二进制(链接器 DCE),无需白名单或构建参数。
- **gpui 没有 CSS transition/transform。** 颜色/位移过渡用 `with_spring` 近似
  (Button 100ms、Switch 200ms、Tabs 300ms);Dialog 的 scale、Popover 的 10px
  滑动受此限制尚未实现,文字色也仍是瞬时切换。
- **`flex_wrap` 未能收缩容器。** 在 `gpui-fast 0.1.22` 上,子元素过多时
  flex 行仍会把父容器撑出窗口,`flex_wrap()` 没有按预期换行。当前在 gallery
  里通过手动分行规避。
- **系统标题栏颜色跟随 OS accent**,这是 Windows DWM 的行为,
  `TitlebarOptions` 在这版里没有暴露外观字段。
- 合成输入(`mouse_event` / `SendKeys`)不会被 gpui 的窗口接受,因此自动化截图
  只能验证静态渲染;交互路径依赖集成测试。
- **焦点环的视觉未经截图确认。** 2px 描边已经接上,但无法用合成 Tab 截到;
  键盘行为本身由集成测试保证。
- **没有 `inert`。** Carousel 的不可见页、Popover 关闭中的内容无法从 Tab 序/
  无障碍树移除;仅能隐藏视觉。
- **没有 `aria-live`。** Carousel 的 `announcement`、Calendar 的读屏播报无法
  实现;目前只保留控件自身的 aria-label。
- **没有 DOM portal / mountNode。** Popover 本身是独立 popup 窗口;DatePicker
  的 `mountNode` 无对应概念,故不暴露。
- **forced-colors 无系统查询 API。** gpui 不提供 Windows 高对比状态,本库提供
  `Theme::high_contrast(Black/White)` 由应用显式切换;半透明装饰在该主题下
  改为不透明系统色。
- **Popover 退场**受控/非受控均保持挂载 250ms 淡出;但因无 transform,仍没有
  Fluent 的 10px 位移;Dialog 的 0.85→1 缩放同样无法实现。
