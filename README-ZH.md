# URL Launcher

[English](https://github.com/maui-rs/url_launcher/blob/main/README.md) · 简体中文

在 [MAUI](https://maui.rs) 中通过系统应用、应用内浏览器或内嵌网页打开链接。

## 开始使用

在 MAUI 项目目录下运行以下命令：

```sh
maui add url_launcher
```

## 用法

在视图中通过 `cx.service` 取得插件服务。以下代码使用 MAUI 的应用上下文 `cx`。

```rust
use url_launcher::{Mode, Options, UrlLauncher};

let links = cx.service::<UrlLauncher>().expect("url_launcher");
let opened = links.launch("https://maui.rs", Options {
    mode: Mode::External,
    ..Default::default()
}).await?;
```

默认启用的 `ui` 功能提供 `Link::new("docs", "https://maui.rs/docs", "Documentation")`。相对地址用 `on_route` 处理，外部链接用 `on_result` 接收打开结果。组件支持键盘焦点、禁用状态和无障碍链接地址。Web 端的 `can_open` 只能判断常见协议。

## 平台与配置

支持 Android、iOS、macOS、tvOS、watchOS、Windows、Linux、FreeBSD、鸿蒙、Web 和微信小程序。

使用 `open` 按系统默认方式打开链接。通过 `supports` 和 `can_close` 查询当前平台支持的模式及关闭能力。`follow` 将相对链接交给应用路由。内嵌网页支持 HTTP、HTTPS，可设置请求头、JavaScript 和 DOM 存储。

- Android 使用 `can_open` 前，可能需要在应用清单的 `<queries>` 中声明待查询的应用或协议。
- iOS 查询自定义协议前，需在 Info.plist 的 `LSApplicationQueriesSchemes` 中添加协议名。
- Web 建议直接在点击事件中打开链接，避免浏览器拦截弹窗。
- 微信小程序支持 `tel:` 电话链接以及使用 `weixin:` 指定目标小程序 ID。桌面和可穿戴设备的支持情况取决于系统已安装的处理程序。
