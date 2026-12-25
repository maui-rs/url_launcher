use anyhow::{Result, ensure};
use serde_json::{Value, json};
#[cfg(not(windows))]
fn open(url: &str, can: bool) -> Result<bool> {
    use std::process::{Command, Stdio};
    if can {
        let scheme = url::Url::parse(url)?.scheme().to_owned();
        let out = Command::new("xdg-mime")
            .args(["query", "default", &format!("x-scheme-handler/{scheme}")])
            .output()?;
        return Ok(out.status.success() && !out.stdout.is_empty());
    }
    let mut child = Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(true)
}
#[cfg(windows)]
fn open(url: &str, can: bool) -> Result<bool> {
    use windows_sys::Win32::UI::Shell::*;
    let w: Vec<u16> = url.encode_utf16().chain([0]).collect();
    // SAFETY: inputs are terminated UTF-16 buffers valid for these synchronous calls.
    unsafe {
        if can {
            let schema: Vec<u16> = url::Url::parse(url)?
                .scheme()
                .encode_utf16()
                .chain([0])
                .collect();
            let mut len = 0;
            AssocQueryStringW(
                ASSOCF_IS_PROTOCOL,
                ASSOCSTR_EXECUTABLE,
                schema.as_ptr(),
                std::ptr::null(),
                std::ptr::null_mut(),
                &mut len,
            );
            return Ok(len > 0);
        }
        Ok(ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        ) as isize
            > 32)
    }
}
pub async fn invoke(r: Value) -> Result<Value> {
    let supported = matches!(r["mode"].as_str(), Some("default" | "external"));
    Ok(json!(match r["op"].as_str() {
        Some("supports") => supported,
        Some("close" | "canClose") => false,
        _ => {
            ensure!(supported, "mode unavailable on desktop");
            open(r["url"].as_str().unwrap_or_default(), r["op"] == "can")?
        }
    }))
}
