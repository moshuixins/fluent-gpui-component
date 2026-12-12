# Fluent v9 全组件差异核对清单

最后更新:2026-12-12

本清单逐组件核对 `@fluentui/react-components` v9(含 `react-*-preview` /
`*-compat` / `react-drag` 等官方包)与 `fluent-components` 的公开参数、
样式 token、交互状态、动画与阴影。

状态图例:

- ✅ 对齐:参数、视觉与交互均已实现,关键路径有测试或 gallery/a11y 证据。
- ◐ 平台近似:行为/参数已覆盖,但受 gpui 能力限制使用近似实现。
- △ 已知差异:仍存在明确的行为、参数或视觉差异,在行内说明。

验证基线:

- 115 个集成测试(`crates/fluent-components/tests/keyboard.rs`)
- 58 个 lib 单测(fluent-base 13 / fluent-components 8 / fluent-icons 3 / fluent-tokens 34);`--features serde` 另加 3 个
- `cargo clippy --workspace --all-targets` 无警告
- gallery 手测 + Windows UIA 无障碍树抽查

---

## 主题

| 项 | 状态 | 说明 |
|---|---|---|
| 明暗 / 高对比 | ✅ | `Theme::light/dark/high_contrast(Black/White)`;切 scheme 会退出高对比,高对比下换品牌保留系统色 |
| 品牌 | ✅ | `BrandRamp::WEB/TEAMS`、`BrandRamp::from_key` 生成 16 档;`create_light_theme/create_dark_theme` 与 Web/Teams 预设 |
| 局部覆盖 | ✅ | `ThemeOverrides` + `ColorOverrides`(全部 105 个语义色可选)、字体族、圆角缩放、控件高度;`update_theme` 热改并刷新 |
| 字体 | ✅ | base / monospace / numeric 三个主题字体族,`Text` 的 numeric 也走主题 |
| gpui-base 同步 | ✅ | Fluent 主题同步投影到 gpui-base 的通用 token(scrollbar/selection/resizable 等基础部件跟随明暗、品牌与高对比) |
| 组件级主题 | ✅ | `BaseThemeOverrides` 覆盖滚动条 mode/motion/styles、resizable、plot、cursor blink,切换 Fluent 主题后仍保留 |
| 主题序列化 | ✅ | `fluent-tokens/serde`:Theme / ThemeOverrides / ColorOverrides JSON 往返,Color 用 `#rrggbb[aa]` |
| 子树 ThemeProvider | 平台限制 | gpui 主题是 App global,不支持局部主题;见平台限制表 |
| RTL | 平台限制 | 尚无 `dir=rtl` 镜像布局 |

## 按钮与开关

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `Button` | ✅ | appearance × color × shape × size、icon、iconPosition、disabled、disabledFocusable、ariaLabel | 24/32/40、圆角 2/4/6、1px 边框、焦点 1px+1px inset;无阴影 | hover/pressed 100ms `durationFaster` cubic 插值 | 无 |
| `ToggleButton` | ✅ | checked、checked 语义、按钮全部参数 | 同 Button,选中用 compound 填充 | 点击切换,回调上报 | 无 |
| `CompoundButton` | ✅ | primary/secondaryContent、icon、size | 双行文本,40px 图标区 | 同 Button | 无 |
| `MenuButton` | ✅ | menuIcon、expanded、按钮全部参数 | 后置 ChevronDown 图标 | 点击由外部 Menu/Popover 控制 | 无 |
| `SplitButton` | ✅ | primary + menu 两段、ariaLabel/menuAriaLabel | 中缝分隔、共享圆角 | 两段独立点击/键盘 | 无 |
| `Checkbox` | ✅ | checked/default/indeterminate、shape、size、labelPosition、onChange | 16/20px 方框、选中 compound、Checkmark 图标 | Space 切换;disabled 不可聚焦 | 无 |
| `Radio` | ✅ | checked、labelPosition、disabled、value | 圆形描边/内点 | 方向键/空格由 RadioGroup | 无 |
| `RadioGroup` | ✅ | 单一 Tab 停靠点、方向键循环、onChange | 行/列布局 | 组键盘导航 | 无 |
| `Switch` | ✅ | checked、labelPosition、size | 32×16 轨道、12px 拇指 | thumb 200ms spring 近似 CSS transition | 无 |

## 输入与表单

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `TextInput` | ✅ | appearance 四档、size、disabled、invalid、contentBefore/After、InputState、type text/email/password/number/search/tel/url | 1px 描边 + 更深底边、聚焦 2px 品牌底边;password 字符遮蔽 | 底边 200ms 从中心展开;IME/选区/撤销复用 gpui-base;type=password/text 切换即时生效 | 无 |
| `SearchBox` | ✅ | 复用 TextInput + search 图标/清除 | Fluent SearchBox padding/图标 | 输入过滤由调用方 | 无 |
| `Textarea` | ✅ | size、appearance、min/maxHeight、invalid | 40/52/64 与 200/260/320 | 同 Input | Fluent 本身无 underline 外观 |
| `NumberInput` / `SpinButton` | ✅ | min/max/step/value/default/onChange、size、appearance、disabled | 右侧 24px 步进列、半高按钮 | 键盘 Up/Down/Page、长按步进 | `SpinButton` 为 `NumberInput` 别名 |
| `Slider` | ✅ | min/max/step、value/default、vertical、length、size、disabled、onChange/onRelease | 2/4px 轨道、16/20px 拇指、compound 填充 | 拖动/键盘,gpui-base 行为 | 无 |
| `RangeSlider` | ✅ | value/default {start,end}、min/max/step、size、vertical、disabled、onChange | 双拇指、区间填充 | 拖动按最近拇指,方向键/Home/End/Page | 重叠拇指层级由渲染顺序近似 |
| `OtpInput` | ◐ | 格数、value、onChange、disabled | 40×48、当前格 2px 品牌描边 | 输入/退格/方向键 | Fluent v9 无 OTP,按输入框规则自定 |
| `Label` | ✅ | size、weight、required、requiredText | 12/16、14/20、16/22 | 无 | 无 |
| `Field` | ✅ | label、required、hint、validationState/message、orientation、size | 横向 33%/1fr、纵向 2px 间距 | 无 | 无 |
| `Link` | ✅ | appearance、inline、disabled、href、onActivate | 品牌/中性、下划线 hover | 键盘 Enter/激活 | 无 |
| `InfoLabel` | ✅ | info popover、ariaLabel | 图标 + 文本、Popover 面板 | 点击/Enter 打开,Esc 关闭 | 无 |
| `ColorPicker` | ✅ | value/default、size、shape、onColorChange | 色块、弹出面板、H/S/L/A 滑杆 | 点击打开、Esc、拖拽 | 弹层动画复用 Popover |
| `ColorSwatch` | ✅ | color、size、shape、selected、disabled、onSelect | 16/20/24/32、选中环 | 点击/键盘 | 无 |
| `SwatchPicker` | ✅ | 色块列表、selected、onSelect、radiogroup 语义 | 网格/行布局 | 方向键 roving、Enter/Space | 无 |

## 日期与时间

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `Calendar` | ✅ | value/default、displayed/defaultDisplayed、view day/month/year、layout legacy/auto/sideBySide/overlay、dateRangeType、min/max、restricted、workWeekDays、firstDayOfWeek/FirstWeekOfYear、weekNumbers、sixWeeks、today、goToToday、closeButton、highlight*、allFocusable、strings(含 weekNumberFormatString / selectedDateFormatString / todayDateFormatString / monthPickerHeaderAriaLabel / yearPickerHeaderAriaLabel / dayMarkedAriaLabel)、getMarkedDays、formatters(formatDay/formatMonth/formatYear/formatMonthDayYear/formatMonthYear) | 220px 面板、28px 日格、40px 月/年格;月份/年份按 min/max 禁用并 aria-disabled;HC 主题适配;标记日期 4px 圆点 | 日/月/年 roving focus、Home/End/PageUp/Down、跨月翻页、side-by-side 分隔线、overlay header 切换、Auto 440px 响应式;goToToday 在已显示今天月份时禁用,点击只导航不改选中;周数格 role=rowheader + 格式化读屏文本;网格读屏文本含选中/今天;日/月头部按钮按视图使用对应 aria 模板;标记日期追加 dayMarkedAriaLabel | 无 |
| `DatePicker` | ✅ | value/default、open/default、placeholder、disabled、invalid、size、appearance、underlined/borderless、width、min/max/restricted、today、initialPickerDate、firstDay/FirstWeek、weekNumbers、goToToday、closeButton、isMonthPickerVisible、allFocusable、strings、allowTextInput、format/parse、required、inlinePopup、openOnClick、disableAutoFocus、positioning、calendarProps、textField | Fluent Input 外观 + 焦点底边;popup surface 0 padding、shadow16 | 输入提交/失焦校验、Popover 退场淡出、inline 面板;strings 与 getMarkedDays 透传给 Calendar | `mountNode` 无 DOM portal 概念,不暴露 |
| `TimePicker` | ✅ | value/default、open/default、start/endHour、increment、hourCycle、showSeconds、freeform、clearable、format/parse、onTimeChange/onValidation | 复用 Combobox 输入与下拉;时间文本按 12/24h | Down/Up/Enter、自由输入、越界校验 | `dateAnchor` 不适用(仅时间模型);回调只给 `Option<TimeOfDay>` |

## 选择与数据

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `Select` | ✅ | options、value/default、placeholder、appearance、size、disabled、onChange | 输入同源外观、Listbox shadow16 | 点击/方向键/Home/End/字母跳转 | 自绘 Listbox 而非原生 select |
| `Dropdown` | ✅ | options、单选/多选、groups、clearable、value/default、onOptionSelect | 触发器 + listbox、选中 checkmark | 点击、键盘、清除 | 无 |
| `Combobox` | ✅ | options、单选/多选、freeform、clearable、open/default、onChange/onOptionSelect | 输入 + listbox、焦点底边 | 输入过滤由 `on_change` 驱动;Down/Up/Enter/Esc/Tab | 无内置过滤(与 React 一致) |
| `TagPicker` | ✅ | options、selected/default、selectionMode、appearance、size、open/default、placeholder、disabled、invalid、width、group_header/group、menu | Tag 内嵌输入框、分组标题、Popover | 输入过滤、Down/Up/Enter/Backspace/Esc | 无 `TagPickerCell` 等 React 槽类型;分组通过 builder(API 模型不适用) |
| `List` | ✅ | items、ListGroup/group、ListItem::height、selectionMode、selected/default、height、onSelectionChange | Fluent 行、选中/hover;行高由内容测量(最小 40)或显式 height 决定;分组标题 32px、不可选 | 键盘 Up/Down/Home/End/Enter,活动行自动滚入视口并跳过分组标题;内容变化 remeasure | 无 |
| `Table` / `DataGrid` | ✅ | columns(初始宽度)、rows、selectionMode、selectAll、sort cycle、size、onSelect/onSort、resizableColumns、onColumnResize、reorderableColumns、onColumnReorder | Fluent 表头/行/选中;列右缘 8px 拖拽带、hover 分隔线 | 键盘 active row、表头排序;拖拽列宽(最小 48px)、拖拽表头按最近中心重排,重排不触发排序 | `DataGrid` 为别名 |
| `Tree` | ✅ | nodes、size、height、selected、selectionMode single/multi、selectedItems、onSelect/onSelectionChange/onExpand、draggable、onMove(dragged,target,Before/After/Inside) | Fluent 行高 32/28、缩进、箭头;多选行 16px 复选框;拖拽浮动预览、2px Before/After 线、Inside 描边;focus ring | Up/Down/Left/Right/Enter、点击展开;多选空格切换;拖拽到行纵向 1/4/3/4 区域得到 Before/After,文件夹中部 Inside;禁止拖入自身子树 | 无 |

## 导航与结构

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `Tabs` | ✅ | vertical、size、appearance 四档、selected/default、onChange | 指示条 3px compound、胶囊/下划线 | 方向键、300ms spring 指示条 | 无(本库对应 TabList,面板由调用方渲染) |
| `Breadcrumb` | ✅ | items、size、divider、maxItems、overflowAriaLabel、icon/href/current/disabled/onClick | Fluent 字号/间距、hover 下划线;`…` 省略按钮 24px | Tab/Enter;容器宽度不足或超过 maxItems 时保留首项 + 末尾项,中间项进入 Popover 菜单,宽度恢复自动展开 | 无 |
| `Accordion` | ✅ | collapsible、multiple、openItems/default、onToggle、appearance、size、iconPosition | Fluent 面板、32/44/56 | 键盘切换;展开/收起先测量内容高度,再以 200ms 高度+透明度过渡并裁剪,收起结束才卸载 | 无 |
| `Nav` | ✅ | selected/default、item icon/badge/disabled/href、category 展开、section/divider、maxItems、collapseWidth、narrowMaxItems、tabbable | 选中 3px 品牌条、semibold;More 行为导航项样式 | 点击/Enter/Space;tabbable=false(默认)单一 Tab 停靠点 + Up/Down/Home/End 移动、Left/Right 收起/展开分类并进入子项;tabbable=true 每项进入 Tab 序;超出 maxItems 或宽度低于 collapseWidth 时根级条目收进 More Popover 菜单(含分类/分组/分隔线),宽度恢复自动展开 | 无 |
| `NavDrawer` | ✅ | open、position start/end/bottom、size 默认 260·small 320·medium 592·large 940·full、ariaLabel、tabbable、nav/children、onOpenChange | 复用 Drawer 面板:无标题栏/关闭按钮/分隔线,内容 padding 0;shadow64 | 焦点陷阱、Esc/遮罩关闭;400ms 滑入,关闭时滑出 + 遮罩淡出后卸载;Nav 内容与面板贴边;`tabbable` 透传给 Nav | 滑动用 inset 模拟 transform |
| `Toolbar` | ✅ | vertical、disabled、size small/medium/large、ToolbarButton / ToolbarToggleButton / ToolbarRadioButton、child、group、divider;复用 gpui-base role=toolbar 与方向键循环 | 1px 描边、4px 圆角、4px 间距;padding small 0/4、medium 4/8、large 4/20;专用按钮的控件高度随 size 同步(small 24 / medium 32 / large 40) | 方向键循环焦点;按钮点击、toggle checked、radio checked 由受控状态驱动 | 无 |
| `Menu` | ✅ | 普通项、checkbox/radio/switch、link、groupHeader、separator、icon/secondary/subText、submenu、hoverDelay(默认 500ms)、openOnHover(子菜单默认 true) | 4px 面板、138–300、shadow16 | 键盘 roving、子菜单右侧 Popover;悬停 500ms 自动展开、离开 500ms 收回(父项与面板共同判定),点击可切换 | 无 |
| `MenuGrid` | ✅ | circular、item icon/subText/subActions/submenu/onClick、group + header、row/cell/span | role=menu、组头 32px;非对称网格按 cell span 分配行宽 | 方向键跨行/跨格、Home/End/首字母/Enter;组头跳过 | 无 |
| `Carousel` | ◐ | cards、active/default、onActiveIndexChange、appearance、groupSize(数字或 auto)、align、circular、draggable、motion slide/fade、navLayout 五种、navAppearance、autoplayButton/interval、gap | 220–400px 视口、nav pill、elevated shadow16 | 弹簧平移、300ms 交叉淡入、拖拽 15% 阈值 + 释放速度惯性投影、自动播放;auto 按 viewport 宽度与 auto-size 卡片自然宽度(含 gap)计算,窗口变化重算 | 无 inert/aria-live(平台) |
| `Overflow` | ✅ | axis、direction、padding、minimumVisible、measureGap、hasHiddenItems、group_id、group_label、menuContent、grouped_menu_content、onOverflowChange、OverflowHandle::update_overflow | 32px 行、菜单 shadow16;分组标题 32px Caption1Strong | 测量/收纳、Start/End、纵向、Look 菜单;默认菜单按 group_id 分区,grouped_menu_content 收到 OverflowGroup 列表 | 无 |

## 展示

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `Text` | ✅ | size 100–600、weight、font base/mono/numeric、align、wrap | 官方字号/行高逐档一致 | 无 | `justify` 退化为 start |
| `Divider` | ✅ | appearance、vertical、inset、content、alignContent | 1px 线、内容两侧 12px | 无 | 无 |
| `Image` | ◐ | fit、shape、bordered、shadow、block | 圆角裁剪、shadow4 | 无 | 未暴露 `alt`(gpui Img 限制) |
| `Avatar` | ✅ | 13 尺寸、shape、color、image/icon/initials/name、presence/badge、active/activeAppearance、background/foreground | 品牌/调色板、ring 2/3/4px、shadow4/8/16/28 | 无 | 无 |
| `AvatarGroup` | ◐ | stack/spread/pie、size、max、onOverflowClick、自定义 overflow | 2px 分隔环;pie 根圆裁剪、2/3 槽位、2/3/4px 分隔缝 | 溢出 +N 可聚焦;pie 支持 1/2/3 槽位,超过 3 人自动并入 +N | 3 槽位右侧子项无法缩放(gpui 无 transform),以完整子元素扇区裁剪替代 |
| `Persona` | ✅ | avatar/name/primary/secondary/tertiary/quaternary、presence/presenceOnly、textAlignment | Body1/Caption1 层级 | 无 | 无 |
| `Tag` | ✅ | appearance、size、shape、icon、dismissible、onDismiss | filled/outline/brand、20/24/32 | 关闭按钮可聚焦 | 无 |
| `InteractionTag` / `TagGroup` | ✅ | primary/secondary 区域、appearance × size × shape、selected/disabled、onClick/onDismiss | 两段 hover/pressed 独立 | Tab/Enter/Space | 无 |
| `MessageBar` | ✅ | intent、layout、shape、title/message/content/action(s)/dismissible/onDismiss | 意图底色/边框、图标 | 关闭按钮 | 无 |
| `Rating` | ✅ | value/default(f32)、max、step 0.5/1、size、color、readOnly、disabled、onChange | canvas 五角星(空心 EvenOdd 轮廓);悬停/点击按指针横向位置填充半星 | 点击半星/整星、hover 预览、方向键按 step 步进、Home/End | 无 |
| `RatingDisplay` | ✅ | value(f32)、max、count、compact、size、color | canvas 五角星:空心为 EvenOdd 内外轮廓,填充按每颗星的 value 小数比例裁剪;数值/评价数 | 无 | 无 |
| `Badge` | ✅ | appearance、color、shape、size、icon/iconPosition | 6/10/16/20/24/32 | 无 | 无 |
| `CounterBadge` | ✅ | count、overflowCount、showZero、dot、appearance/color/shape/size | 同上 | 无 | 无 |
| `PresenceBadge` | ✅ | 7 状态、6 尺寸 | 状态色 + 背景描边环 | 无 | 无 |
| `Card` | ✅ | appearance 四档、size、floating、selected、horizontal、onClick | 圆角 2/4/6、shadow4/8、outline | hover/pressed | 无 |
| `CardHeader` / `CardPreview` / `CardFooter` | ✅ | image/imageSize/header/description/action;preview children;footer children/action | 三列语义:图片固定列(右 margin 12)+ 文字列 1fr(标题/说明两行、行距 0)+ action 固定列(左 margin 12),垂直居中;32px 默认图像;贴边预览 | 无 | 无 |
| `Progress` | ✅ | value/max、thickness、shape、color、indeterminate | 轨道/填充、palette 状态色 | indeterminate 3s 滑动 | 渐变模拟 CSS,无 transform |
| `Spinner` | ✅ | 8 尺寸、stroke 2/3/4、label、labelPosition | 整环 + 弧段 | 1.5s 旋转、弧长往返 | canvas 绘制,非 SVG |
| `Skeleton` | ✅ | animation wave/pulse、appearance opaque/translucent、shape、size | stencil 色、圆角 | 3s/1s 循环 | 扫光用渐变近似,CSS 能力限制 |

## 浮层

| 组件 | 状态 | 参数 | 样式 / 阴影 | 交互 / 动画 | 差异 |
|---|---|---|---|---|---|
| `Popover` | ◐ | trigger/content、open/default、onOpenChange、size、padding、offset、anchor、appearance normal/inverted/brand、withArrow | 4px 圆角、1px 透明描边、shadow16、6/8px 箭头 | trigger 点击、Esc、外部关闭、焦点恢复;受控/非受控 250ms 淡出 | 无 10px 位移动画(无 transform);关闭期间内容仍可聚焦(无 inert) |
| `Tooltip` | ◐ | content(纯文本或 AnyElement 工厂)、appearance normal/inverted、withArrow、showDelay、relationship label/description/inaccessible | 240px、4/11/6、1px 透明描边、shadow8、9×6 箭头 | 250ms 可配 showDelay;hover 驱动,指针离开立即隐藏 | 受 gpui tooltip 管线限制:无受控 visible/onVisibleChange、无显式 positioning、无 hideDelay;富内容无法自动映射 relationship;箭头为 canvas 三角 |
| `Dialog` | ◐ | open、title、description/body/actions、onClose | 8px 圆角、shadow64、24px padding、maxWidth 600 | 焦点陷阱、Esc/遮罩关闭;250ms 淡入/淡出 | 无 0.85→1 缩放(无 transform) |
| `AlertDialog` | ◐ | open、title/body/actions、onClose | 同 Dialog | 焦点陷阱、模态;250ms 淡入/淡出 | 无 0.85→1 缩放(无 transform) |
| `Drawer` | ◐ | open、position start/end/bottom、size、title、separator、closable | 面板、shadow64 | 焦点陷阱、Esc/遮罩;400ms 滑入,关闭时 400ms 滑出 + 遮罩淡出后卸载 | 滑动用 inset 模拟 transform |
| `TeachingPopover` | ✅ | target、steps、open/default、step/default、appearance neutral/brand、dontShow、回调 | Fluent 教学卡、头部/底部 | Back/Next/Finish、Esc/外部关闭;首次打开/步骤切换内容区 200ms 淡入(step generation 单调递增,回退步骤也重播) | 无 |
| `Toast` / `ToastHost` | ✅ | show/dismiss/dismissAll、intent、title/body/action、timeout、position | 320px、shadow8、1px 透明描边 | 测量高度后 200ms 高度+透明度进场、100ms 退场;栈内其余项平滑移动;悬停暂停计时、离开后按剩余时间继续;最多 5 条,超限最旧项动画退出 | 无 |

---

## gpui 平台限制与处理

| 限制 | 影响组件 | 处理方式 | 是否可消除 |
|---|---|---|---|
| 无 CSS `transform` | Dialog 缩放、Popover 退场位移、Drawer 滑动、AvatarGroup pie 右侧扇区缩放、Toast 入场位移、Carousel 平移 | 用 margin/inset 百分比、opacity、spring 模拟;位移类退场改为纯淡出 | 否 |
| 无 CSS `transition` | 所有 hover/pressed/颜色 | Button 自绘 cubic 插值;Switch/Tabs/输入底边用 spring;文字色瞬时 | 否 |
| 无 DOM portal / `mountNode` | DatePicker、Popover、Menu | Popover 本身是独立 popup 窗口;不暴露 `mountNode` | 否 |
| 无 `inert` | Carousel 不可见页、关闭中的 Popover | 只能视觉隐藏;无可访问性移除 | 否 |
| 无 `aria-live` | Calendar、Carousel announcement | 通过 `aria-label` 与回调替代,不做读屏播报 | 否 |
| 无 tooltip 受控/定位 API | Tooltip | hover 驱动、自动上下方定位、showDelay 可配;不暴露 visible/onVisibleChange/hideDelay/positioning | 否 |
| gpui `GridTemplate` 仅支持等宽 `repeat` | CardHeader | 无法表达 `min-content 1fr min-content`;用列语义等价的三列 flex(图片固定列 + 文字列 1fr + action 固定列,12px margin,行距 0) | 否(视觉等价) |
| 无 `aria-multiselectable` | Tree 多选 | 根 `role=Tree` 无法标注 multiselectable;每行复选框以 `role=CheckBox` + toggled 暴露 | 否 |
| 无 HTML `<input type>` 语义 | TextInput email/number/search/tel/url | 仅暴露语义类型与 `TextInputType`;password 使用 gpui-base masked,无浏览器原生键盘/校验 UI | 否 |
| 无局部 ThemeProvider / RTL | 主题 | gpui 主题是 App global,不支持子树主题;`dir=rtl` 的镜像布局未实现 | 否 |
| 无 forced-colors 系统查询 | 全部 | `Theme::high_contrast(Black/White)` 显式切换;阴影透明、半透明装饰改不透明系统色 | 部分(需应用选择主题) |
| 完整图标集 | 全部组件 | `fluent-icons` 打包完整 3025 个名称(约 2.1 万 regular/filled/color SVG);每个图标独立引用,未使用项由链接器自动裁剪 | 否(已支持) |
| gpui `Img` 无 alt | Image | 不暴露 `alt`;可由外层语义容器补充 | 否 |
| 无 text-justify | Text | `align=justify` 降级为 start | 否 |
| `flex_wrap` 不收缩父容器 | Gallery 中长行 | gallery 手动分行 | 否 |
| 系统标题栏由 DWM 着色 | Gallery | 无 `TitlebarOptions` 外观字段 | 否 |

## 剩余差异分类(2026-12-12 复核)

分类口径:

- **可实现**:参数/行为/视觉在 gpui 中可以做,只是尚未实现或需要改 API。
- **gpui 平台限制**:缺少 transform、portal、inert、aria-live、text-justify、
  图标集、Img alt 等平台能力,只能近似或明确不暴露。
- **API 模型不适用**:Fluent 参数依赖 DOM 或日期时间模型,本库对应模型不存在,
  不属于遗漏。

### 平台限制 / 模型不适用(不再逐个实现)

| 组件 | 差异项 | 分类 | 结论 |
|---|---|---|---|
| `Popover` | 10px 位移入场/退场、关闭期间 inert | gpui 平台限制 | 无 transform/inert;退场以 250ms 淡出实现,内容仍可聚焦 |
| `Dialog` / `AlertDialog` | 0.85→1 缩放 | gpui 平台限制 | 无 transform;以 250ms 淡入淡出等价 |
| `Drawer` / `NavDrawer` | 沿停靠侧的真实 translate 滑动 | gpui 平台限制 | 用 inset 偏移逐帧模拟,视觉与 400ms 曲线一致 |
| `Tooltip` | 受控 visible/onVisibleChange、显式 positioning、hideDelay | gpui 平台限制 | gpui tooltip 管线只提供 hover 驱动与固定定位 |
| `Carousel` | 不可见页 inert、announcement(aria-live) | gpui 平台限制 | 无 inert/aria-live;页码 tablist 提供可访问跳转 |
| `AvatarGroup` | pie 3 槽位右侧子项按扇形缩放 | gpui 平台限制 | 无 transform;以完整子元素扇区裁剪替代 |
| `Text` | `align=justify` | gpui 平台限制 | 无 text-justify,降级为 start |
| `Image` | `alt` | gpui 平台限制 | `Img` 无 alt 参数;由外层语义容器补充 |
| `CardHeader` | `min-content 1fr min-content` grid | gpui 平台限制 | `GridTemplate` 只支持等宽 repeat;三列 flex 视觉等价 |
| `Tree` | 根节点 `aria-multiselectable` | gpui 平台限制 | 无该 aria 属性;每行 CheckBox + toggled 暴露 |
| `TextInput` / `SearchBox` | 浏览器原生 input type 语义/校验 UI | gpui 平台限制 | 仅暴露 `TextInputType`;password 走 gpui-base masked |
| `Progress` / `Skeleton` / `Spinner` | 渐变/扫光/SVG 弧 | gpui 平台限制 | canvas + 渐变近似,视觉等价 |
| 多个组件 | 完整 Fluent 图标集 | 已支持 | 完整图标随 `fluent-icons` 打包,未引用项由链接器自动裁剪;组件内置图标已全部换成 SVG |
| `DatePicker` | `mountNode` | gpui 平台限制 | 无 DOM portal;Popover 本身是独立 popup 窗口 |
| `TimePicker` | `dateAnchor` | API 模型不适用 | 本库 TimePicker 仅有时间模型,无日期可锚定 |
| `OtpInput` | 与 Fluent 参数一一对应 | API 模型不适用 | Fluent v9 无 OtpInput,按输入框规则自定 |
| `Select` | 原生 `<select>` | API 模型不适用 | gpui 无原生 select;自绘 Listbox 并保持同源外观 |
| `TagPicker` | React 专有 `TagPickerCell` 等槽类型 | API 模型不适用 | 以 builder(`group_header`/`group`/`menu`)表达同一组合 |
| `Tabs` | 内容面板切换过渡 | API 模型不适用 | 本库 `Tabs` 对应 Fluent `TabList`;面板由调用方渲染,`TabPanel` 不在组件内 |
| `RangeSlider` | 重叠拇指的严格 z-order | gpui 平台限制 | 以渲染顺序近似;命中按最近拇指 |
| 全部 | forced-colors 系统查询 | gpui 平台限制 | 通过显式 `Theme::high_contrast` 切换,不能自动侦测系统主题 |
| Gallery | `flex_wrap` 不收缩父容器 | gpui 平台限制 | 仅影响 gallery 示例布局,组件内部不依赖 |
| Gallery | 系统标题栏 DWM 着色 | gpui 平台限制 | 无 `TitlebarOptions` 外观字段 |

### 可实现项

无。本轮已消除的差异:

- `NavDrawer` 新组件与尺寸映射;
- `CalendarStrings` 六个读屏字段与 `getMarkedDays`;
- `Nav`/`NavDrawer` 的 `tabbable`、roving tabindex 与方向键导航;
- `Toolbar` 的 `ToolbarButton` / `ToolbarToggleButton` / `ToolbarRadioButton`,
  且控件高度跟随 Toolbar `size`。

其余差异均已归入「平台限制」或「API 模型不适用」,不存在标注为可实现的
未完成项。`TimePicker` 的日期型回调属于时间模型不适用的同一类,已在组件行记录。
