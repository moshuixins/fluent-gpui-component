---
title: TextInput
description: TextInput 是单行文本输入框，外观与 Fluent Input 一致。
---

# TextInput

TextInput 是单行文本输入框，外观与 Fluent Input 一致。

<WasmDemo component="text-input" />

## 用法

输入框由 `InputState`（gpui-base）与 `TextInput` 组件 entity 组成：

```rust
use fluent_base::InputState;
use fluent_components::TextInput;
use gpui::{App, AppContext, Window};

let state = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
let input = cx.new(|cx| TextInput::new("name", state, cx).invalid(false));
```

在 `Render` 中直接渲染 entity：

```rust
input.clone()
```

支持 `appearance`（outline / underline / filled-darker / filled-lighter）、`size`、`disabled`、`invalid`、`contentBefore` / `contentAfter`、`type`（text / email / password / number / search / tel / url）。

密码使用 gpui-base masked 字符；搜索框会自动出现 Search 图标与清除按钮。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### TextInput

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`state: Entity<InputState>`<br>`cx: &mut gpui::Context<Self>` | 创建 TextInput。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
| `invalid` | `invalid: bool` | 校验失败态：描边转为危险色。 |
| `size` | `size: ControlSize` | 设置尺寸。 |
| `appearance` | `appearance: InputAppearance` | outline(默认)/ underline / filled-darker / filled-lighter。 |
| `input_type` | `input_type: TextInputType` | 输入类型(对应 Fluent type)。Password 会启用字符遮蔽; Email/Number/Search/Tel/Url 保留语义类型，键盘与校验由调用方处理 (gpui 没有原生 <input type> 的浏览器行为)。 |
| `content_before` | `content: impl IntoElement` | 输入框左侧内容(图标、前缀)。Fluent 的 contentBefore。 |
| `content_after` | `content: impl IntoElement` | 输入框右侧内容(图标、单位)。Fluent 的 contentAfter。 |

### 参数

#### TextInputType

输入类型。对应 Fluent TextInput 的 type。

| 取值 | 说明 |
|---|---|
| `Text`（默认） | 普通文本。 |
| `Email` | 邮箱。 |
| `Password` | 密码。 |
| `Number` | 数字。 |
| `Search` | 搜索。 |
| `Tel` | 电话。 |
| `Url` | 网址。 |
