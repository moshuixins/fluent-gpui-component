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
