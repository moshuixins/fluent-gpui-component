---
title: OtpInput
description: 一次性验证码输入。
---

# OtpInput

<WasmDemo component="otp-input" />

一次性验证码输入。

```rust
use fluent_base::OtpState;
use fluent_components::OtpInput;

let otp = cx.new(|cx| OtpState::new(6, window, cx));
OtpInput::new("code", otp);
```

Fluent v9 没有 OtpInput，本组件按通用输入框规则自定：40×48、当前格 2px 品牌描边。
