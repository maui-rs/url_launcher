# URL Launcher

English · [简体中文](https://github.com/maui-rs/url_launcher/blob/main/README-ZH.md)

Open links from [MAUI](https://maui.rs) using a system handler, an in-app browser or an embedded web view.

## Getting started

Run this command in your MAUI project directory.

```sh
maui add url_launcher
```

## Usage

Use `cx.service` in a MAUI view to obtain the plugin service. The snippet uses the application context `cx`.

```rust
use url_launcher::{Mode, Options, UrlLauncher};

let links = cx.service::<UrlLauncher>().expect("url_launcher");
let opened = links.launch("https://maui.rs", Options {
    mode: Mode::External,
    ..Default::default()
}).await?;
```

The default `ui` feature provides `Link::new("docs", "https://maui.rs/docs", "Documentation")`. Use `on_route` for relative destinations and `on_result` for external launches. The widget supports keyboard focus, disabled state and accessible link destinations. Web browsers can report only a limited set of known schemes through `can_open`.

## Platforms and configuration

This plugin supports Android, iOS, macOS, tvOS, watchOS, Windows, Linux, FreeBSD, HarmonyOS, Web and WeChat Mini Programs.

Use `open` for the platform default. `supports` and `can_close` report the modes the host can offer. `follow` hands relative links to your router. In-app web views accept HTTP and HTTPS links and can configure headers, JavaScript and DOM storage.

- Android may need a matching `<queries>` entry in the app manifest for `can_open`.
- Add schemes queried on iOS to `LSApplicationQueriesSchemes` in Info.plist.
- Call browser launches from a user gesture. The browser may block a popup.
- WeChat supports `tel:` links and `weixin:` Mini Program IDs. The desktop and wearable systems use the handlers installed on the device.
