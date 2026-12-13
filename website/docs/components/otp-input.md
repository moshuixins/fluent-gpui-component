---
title: OtpInput
description: OtpInput 把验证码拆成固定数量的单字符输入格。
---

# OtpInput

OtpInput 把验证码拆成固定数量的单字符输入格。

<WasmDemo component="otp-input" />

## 用法

```rust
use fluent_base::OtpState;
use fluent_components::OtpInput;

let otp = cx.new(|cx| OtpState::new(6, window, cx));
OtpInput::new("code", otp);
```

Fluent v9 没有 OtpInput，本组件按通用输入框规则自定：40×48、当前格 2px 品牌描边。

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### OtpInput

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `id: impl Into<SharedString>`<br>`state: Entity<OtpState>` | 创建 OtpInput。 |
| `disabled` | `disabled: bool` | 是否禁用。禁用后不响应点击，也不进入 Tab 序。 |
