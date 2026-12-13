---
title: Toast / ToastHost
description: Toast 是短暂的提示，出现在窗口角落里，可以自动消失。
---

# Toast / ToastHost

Toast 是短暂的提示，出现在窗口角落里，可以自动消失。

<WasmDemo component="toast" />

## 用法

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

## API

下面列出公开的构造方法、builder 方法和可配置的参数类型。未显式设置的参数使用 Fluent 默认值；枚举的默认项在表里标出。

### 方法

#### ToastHost

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | — | 创建 ToastHost。 |
| `position` | `position: ToastPosition` | 设置 Toast 停靠的窗口角落。 |
| `show -> u64` | `options: ToastOptions`<br>`cx: &mut Context<Self>` | 追加一条 toast,返回它的 id。超过 5 条时移除最旧的一条。 |
| `dismiss` | `id: u64`<br>`cx: &mut Context<Self>` | 开始关闭(100ms 高度+透明度退场后移除)。 |
| `dismiss_all` | `cx: &mut Context<Self>` | 关闭全部 Toast。 |

#### ToastOptions

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `title: impl Into<SharedString>` | 创建 ToastOptions。 |
| `intent` | `intent: ToastIntent` | 设置消息意图。 |
| `body` | `body: impl Into<SharedString>` | 设置正文内容。 |
| `action` | `action: ToastAction` | 添加一个操作按钮。 |
| `timeout` | `timeout: Option<Duration>` | 自动消失时间；传 None 表示常驻。 |

#### ToastAction

| 方法 | 参数 | 说明 |
|---|---|---|
| `new` | `label: impl Into<SharedString>`<br>`handler: impl Fn(&mut Window, &mut App)` | 创建 ToastAction。 |

### 参数

#### ToastIntent

语义。对应 Fluent 的 Toast intent。

| 取值 | 说明 |
|---|---|
| `Info`（默认） | 信息色。 |
| `Success` | 成功色。 |
| `Warning` | 警告色。 |
| `Error` | 错误色。 |

#### ToastPosition

Toaster 停靠位置。

| 取值 | 说明 |
|---|---|
| `TopStart` | 左上角。 |
| `TopEnd`（默认） | 右上角。 |
| `BottomStart` | 左下角。 |
| `BottomEnd` | 右下角。 |
