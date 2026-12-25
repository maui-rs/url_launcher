//! Open system handlers or an in-app browser. Keep relative app routes local.
use anyhow::{Result, ensure};
use maui_plugin::Services;
use serde::Serialize;
use serde_json::json;
use std::{collections::BTreeMap, rc::Rc};
pub use url::Url;
mod bridge;
#[cfg(feature = "ui")]
mod link;
#[cfg(feature = "ui")]
pub use link::Link;
#[cfg(any(
    windows,
    target_os = "freebsd",
    all(target_os = "linux", not(target_env = "ohos"))
))]
mod desktop;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    #[default]
    Default,
    InAppWebView,
    InAppBrowser,
    External,
    ExternalNonBrowser,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    pub mode: Mode,
    pub headers: BTreeMap<String, String>,
    pub javascript: bool,
    pub dom_storage: bool,
    pub show_title: bool,
    pub window: String,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            mode: Mode::Default,
            headers: BTreeMap::new(),
            javascript: true,
            dom_storage: true,
            show_title: false,
            window: String::new(),
        }
    }
}
impl Options {
    fn validate(&self, url: &str) -> Result<()> {
        ensure!(
            !url.chars().any(char::is_control),
            "control character in URL"
        );
        let u = Url::parse(url)?;
        ensure!(
            !matches!(
                u.scheme(),
                "javascript" | "data" | "intent" | "vbscript" | "blob" | "file"
            ),
            "disallowed link scheme"
        );
        let web = matches!(u.scheme(), "http" | "https");
        ensure!(
            web || !matches!(self.mode, Mode::InAppBrowser | Mode::InAppWebView),
            "in-app pages require HTTP or HTTPS"
        );
        for (k, v) in &self.headers {
            ensure!(
                !k.is_empty()
                    && k.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
                    && !v.contains(['\r', '\n', '\0']),
                "invalid request header"
            );
        }
        Ok(())
    }
}
#[derive(Clone)]
pub struct UrlLauncher(bridge::Bridge);
impl UrlLauncher {
    async fn request(&self, op: &str, url: &str, options: Options) -> Result<bool> {
        if matches!(op, "open" | "can") {
            options.validate(url)?
        }
        let mut data = serde_json::to_value(options)?;
        data["op"] = op.into();
        data["url"] = url.into();
        Ok(serde_json::from_value(self.0.call(data).await?)?)
    }
    pub async fn open(&self, url: impl AsRef<str>) -> Result<bool> {
        self.launch(url, Options::default()).await
    }
    pub async fn launch(&self, url: impl AsRef<str>, options: Options) -> Result<bool> {
        self.request("open", url.as_ref(), options).await
    }
    pub async fn can_open(&self, url: impl AsRef<str>) -> Result<bool> {
        self.request("can", url.as_ref(), Options::default()).await
    }
    pub async fn supports(&self, mode: Mode) -> Result<bool> {
        self.request(
            "supports",
            "",
            Options {
                mode,
                ..Default::default()
            },
        )
        .await
    }
    pub async fn can_close(&self, mode: Mode) -> Result<bool> {
        self.request(
            "canClose",
            "",
            Options {
                mode,
                ..Default::default()
            },
        )
        .await
    }
    pub async fn close(&self) -> Result<bool> {
        Ok(serde_json::from_value(
            self.0
                .call(json!({"op":"close","mode":"default","url":""}))
                .await?,
        )?)
    }
    pub async fn follow(&self, link: Option<&str>, route: impl FnOnce(&str)) -> Result<bool> {
        let Some(link) = link else { return Ok(false) };
        if matches!(
            Url::parse(link),
            Err(url::ParseError::RelativeUrlWithoutBase)
        ) {
            ensure!(
                !link.starts_with("//") && !link.contains('\\'),
                "ambiguous link"
            );
            route(link);
            Ok(true)
        } else {
            self.open(link).await
        }
    }
}
pub fn register(s: &mut Services) -> Result<(), &'static str> {
    let l = UrlLauncher(bridge::Bridge::new(s)?);
    s.register(Rc::new(l)).map_err(|_| "duplicate UrlLauncher")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input() {
        let mut o = Options {
            mode: Mode::InAppBrowser,
            ..Default::default()
        };
        assert!(o.validate("mailto:hello@example.com").is_err());
        assert!(o.validate("https://maui.rs").is_ok());
        o.headers.insert("x".into(), "foo\r\nOther: b".into());
        assert!(o.validate("https://maui.rs").is_err());
        assert!(Options::default().validate("JavaScript:alert(1)").is_err());
        let mut s = Services::default();
        register(&mut s).unwrap();
        let l = s.get::<UrlLauncher>().unwrap();
        let mut path = String::new();
        assert!(
            futures_lite::future::block_on(l.follow(Some("/inbox"), |p| path = p.into())).unwrap()
        );
        assert_eq!(path, "/inbox");
    }
}
