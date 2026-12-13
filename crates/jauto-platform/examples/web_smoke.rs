#[cfg(target_arch = "wasm32")]
mod browser {
    use jauto_platform::{
        web::{BeforeUnloadGuard, WebPlatform},
        *,
    };
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;
    thread_local! {
        static GUARD:RefCell<Option<BeforeUnloadGuard>>=const { RefCell::new(None) };
    }
    fn error(e: PlatformError) -> JsValue {
        js_sys::Error::new(&format!("{:?}: {}", e.kind, e.message)).into()
    }
    fn json(value: impl serde::Serialize) -> std::result::Result<JsValue, JsValue> {
        js_sys::JSON::parse(
            &serde_json::to_string(&value).map_err(|e| JsValue::from_str(&e.to_string()))?,
        )
    }
    #[wasm_bindgen]
    pub async fn open_jff() -> std::result::Result<JsValue, JsValue> {
        json(
            jauto_platform::open_automaton(&WebPlatform)
                .await
                .map_err(error)?,
        )
    }
    #[wasm_bindgen]
    pub async fn save_jff(name: &str, content: &str) -> std::result::Result<JsValue, JsValue> {
        json(
            WebPlatform
                .save_jff(name, content, None)
                .await
                .map_err(error)?,
        )
    }
    #[wasm_bindgen]
    pub async fn export_png(bytes: &[u8]) -> std::result::Result<bool, JsValue> {
        WebPlatform
            .export_png(bytes, "diagram")
            .await
            .map_err(error)
    }
    #[wasm_bindgen]
    pub fn save_draft(raw: &str) -> std::result::Result<(), JsValue> {
        let draft = serde_json::from_str(raw).map_err(|e| JsValue::from_str(&e.to_string()))?;
        WebPlatform.save_recovery_draft(&draft).map_err(error)
    }
    #[wasm_bindgen]
    pub fn load_draft() -> std::result::Result<JsValue, JsValue> {
        json(WebPlatform.load_recovery_draft().map_err(error)?)
    }
    #[wasm_bindgen]
    pub fn clear_draft() -> std::result::Result<(), JsValue> {
        WebPlatform.clear_recovery_draft().map_err(error)
    }
    #[wasm_bindgen]
    pub async fn confirm() -> std::result::Result<bool, JsValue> {
        WebPlatform
            .confirm_dialog("Discard unsaved changes?")
            .await
            .map_err(error)
    }
    #[wasm_bindgen]
    pub async fn show_error() -> std::result::Result<(), JsValue> {
        WebPlatform
            .show_error_dialog("Could not save file")
            .await
            .map_err(error)
    }
    #[wasm_bindgen]
    pub fn set_dirty(dirty: bool) -> std::result::Result<(), JsValue> {
        GUARD.with_borrow_mut(|slot| {
            if slot.is_none() {
                *slot = Some(BeforeUnloadGuard::new().map_err(error)?);
            }
            if let Some(guard) = slot {
                guard.set_dirty(dirty).map_err(error)?;
            }
            Ok(())
        })
    }
    #[wasm_bindgen]
    pub fn drop_guard() {
        GUARD.with_borrow_mut(|slot| {
            slot.take();
        });
    }
}
