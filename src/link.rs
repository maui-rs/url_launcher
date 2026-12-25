use super::{Options, Url, UrlLauncher};
use maui::{AnyElement, App, ElementId, Window, div, prelude::*};
use std::rc::Rc;

type Route = Box<dyn Fn(&str, &mut Window, &mut App)>;
type ResultHandler = Rc<dyn Fn(anyhow::Result<bool>, &mut App)>;

/// A keyboard-accessible link. Relative destinations stay in the application.
#[derive(maui::IntoElement)]
pub struct Link {
    id: ElementId,
    url: String,
    child: AnyElement,
    options: Options,
    route: Option<Route>,
    result: Option<ResultHandler>,
    disabled: bool,
}
impl Link {
    pub fn new(id: impl Into<ElementId>, url: impl Into<String>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            url: url.into(),
            child: child.into_any_element(),
            options: Options::default(),
            route: None,
            result: None,
            disabled: false,
        }
    }
    pub fn options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_route(mut self, route: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.route = Some(Box::new(route));
        self
    }
    pub fn on_result(mut self, f: impl Fn(anyhow::Result<bool>, &mut App) + 'static) -> Self {
        self.result = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Link {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let local = matches!(
            Url::parse(&self.url),
            Err(url::ParseError::RelativeUrlWithoutBase)
        );
        let allowed = if local {
            self.route.is_some()
                && !self.url.is_empty()
                && !self.url.starts_with("//")
                && !self.url.contains('\\')
                && !self.url.chars().any(char::is_control)
        } else {
            self.options.validate(&self.url).is_ok()
        };
        let link = div().id(self.id).child(self.child);
        if self.disabled || !allowed {
            return link.role(maui::Role::Link).aria_disabled(true);
        }
        link.link_url(self.url.clone())
            .focusable()
            .cursor_pointer()
            .on_click(move |event, window, cx| {
                if let Some(route) = self.route.as_ref().filter(|_| local) {
                    route(&self.url, window, cx);
                    return;
                }
                let service = cx.service::<UrlLauncher>();
                let result = self.result.clone();
                let mut options = self.options.clone();
                let modifiers = event.modifiers();
                if modifiers.control || modifiers.platform {
                    options.window = "_blank".into();
                }
                let url = self.url.clone();
                cx.spawn(async move |cx| {
                    let value = match service {
                        Some(service) => service.launch(url, options).await,
                        None => Err(anyhow::anyhow!("URL launcher unavailable")),
                    };
                    if let Some(f) = result {
                        cx.update(|cx| f(value, cx));
                    }
                })
                .detach();
            })
    }
}
