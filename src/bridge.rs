//! Dispatch on the owning MAUI application. Native implementations receive
//! one JSON object. No OS handle or Rust reference crosses the asynchronous call.
use anyhow::Result;
use maui_plugin::Services;
use serde_json::Value;
#[derive(Clone)]
pub(crate) struct Bridge {
    #[cfg(any(target_os = "android", target_env = "ohos", target_os = "wasi"))]
    adapter: maui_plugin::host::Adapter,
}
impl Bridge {
    pub fn new(_services: &Services) -> Result<Self, &'static str> {
        Ok(Self {
            #[cfg(any(target_os = "android", target_env = "ohos", target_os = "wasi"))]
            adapter: _services.adapter()?,
        })
    }
    pub async fn call(&self, request: Value) -> Result<Value> {
        cfg_select! {
            any(target_os="android",target_env="ohos",target_os="wasi")=>{
                Ok(self.adapter.call("invoke",vec![request]).await?)
            }
            target_vendor="apple"=>{
                use maui_plugin::host::swift;
                unsafe extern "C" {
                    fn maui_url_launcher_invoke(id:u64,json:*const std::ffi::c_char,callback:swift::Completion);
                }
                // SAFETY: the linked Swift entry copies its input and uses C strings during completion only.
                Ok(unsafe { swift::invoke(maui_url_launcher_invoke,request) }.await?)
            }
            all(target_arch="wasm32",target_os="unknown")=>{
                use wasm_bindgen::prelude::*;
                #[wasm_bindgen(module="/platforms/web/index.js")]
                extern "C" {
                    #[wasm_bindgen(catch)]
                    async fn invoke(request:&str)->Result<JsValue,JsValue>;
                }
                let reply=invoke(&request.to_string()).await.map_err(|error|anyhow::anyhow!("{}",js_sys::JsString::from(error).as_string().unwrap_or_else(||"browser request failed".into())))?;
                Ok(serde_json::from_str(&reply.as_string().ok_or_else(||anyhow::anyhow!("invalid browser response"))?)?)
            }
            _=>{crate::desktop::invoke(request).await}
        }
    }
}
