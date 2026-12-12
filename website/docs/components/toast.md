---
title: Toast / ToastHost
description: Toast 队列与宿主。
---

# Toast / ToastHost

<WasmDemo component="toast" />

Toast 队列与宿主。

```rust
use fluent_components::{ToastHost, ToastIntent, ToastOptions};

let toast_host = cx.new(|_| ToastHost::new());

toast_host.update(cx, |host, cx| {
    host.show(
        ToastOptions::new("Saved")
            .intent(ToastIntent::Success)
            .body("Your changes are safe.")
            .timeout(Some(std::time::Duration::from_secs(5))),
        cx,
    );
});
```

- 320px、shadow8、1px 透明描边
- 测量高度后 200ms 进场、100ms 退场；栈内其余项平滑移动
- 悬停暂停计时，离开按剩余时间继续
- 最多 5 条，超限最旧项动画退出
