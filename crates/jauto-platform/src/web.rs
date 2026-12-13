use crate::*;
use futures_channel::oneshot;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{BeforeUnloadEvent, Event, HtmlAnchorElement, HtmlInputElement, Url};

#[derive(Debug, Clone, Copy, Default)]
pub struct WebPlatform;
fn js_error(kind: PlatformErrorKind, context: &str, error: JsValue) -> PlatformError {
    let message = error
        .as_string()
        .or_else(|| {
            js_sys::Reflect::get(&error, &JsValue::from_str("message"))
                .ok()
                .and_then(|v| v.as_string())
        })
        .unwrap_or_else(|| format!("{error:?}"));
    PlatformError::new(kind, format!("{context}: {message}"))
}
fn window() -> Result<web_sys::Window> {
    web_sys::window().ok_or_else(|| {
        PlatformError::new(
            PlatformErrorKind::Unavailable,
            "Browser window is unavailable",
        )
    })
}
fn document() -> Result<web_sys::Document> {
    window()?.document().ok_or_else(|| {
        PlatformError::new(
            PlatformErrorKind::Unavailable,
            "Browser document is unavailable",
        )
    })
}
fn storage() -> Result<web_sys::Storage> {
    window()?
        .local_storage()
        .map_err(|e| {
            js_error(
                PlatformErrorKind::Storage,
                "Could not access recovery storage",
                e,
            )
        })?
        .ok_or_else(|| {
            PlatformError::new(
                PlatformErrorKind::Storage,
                "Recovery storage is unavailable",
            )
        })
}
struct Picker {
    input: HtmlInputElement,
    change: Closure<dyn FnMut(Event)>,
    cancel: Closure<dyn FnMut(Event)>,
}
impl Drop for Picker {
    fn drop(&mut self) {
        let _ = self
            .input
            .remove_event_listener_with_callback("change", self.change.as_ref().unchecked_ref());
        let _ = self
            .input
            .remove_event_listener_with_callback("cancel", self.cancel.as_ref().unchecked_ref());
        self.input.remove();
    }
}
async fn pick_file() -> Result<Option<web_sys::File>> {
    let doc = document()?;
    let input: HtmlInputElement = doc
        .create_element("input")
        .map_err(|e| {
            js_error(
                PlatformErrorKind::Browser,
                "Could not create file picker",
                e,
            )
        })?
        .dyn_into()
        .map_err(|e| js_error(PlatformErrorKind::Browser, "Invalid file picker", e.into()))?;
    input.set_type("file");
    input.set_accept(".jff");
    input.set_hidden(true);
    let (tx, rx) = oneshot::channel();
    let sender = Rc::new(RefCell::new(Some(tx)));
    let selected = input.clone();
    let change_sender = sender.clone();
    let change = Closure::wrap(Box::new(move |_: Event| {
        if let Some(sender) = change_sender.borrow_mut().take() {
            let _ = sender.send(selected.files().and_then(|f| f.get(0)));
        }
    }) as Box<dyn FnMut(Event)>);
    let cancel = Closure::wrap(Box::new(move |_: Event| {
        if let Some(sender) = sender.borrow_mut().take() {
            let _ = sender.send(None);
        }
    }) as Box<dyn FnMut(Event)>);
    let picker = Picker {
        input,
        change,
        cancel,
    };
    picker
        .input
        .add_event_listener_with_callback("change", picker.change.as_ref().unchecked_ref())
        .map_err(|e| {
            js_error(
                PlatformErrorKind::Browser,
                "Could not listen for file selection",
                e,
            )
        })?;
    picker
        .input
        .add_event_listener_with_callback("cancel", picker.cancel.as_ref().unchecked_ref())
        .map_err(|e| {
            js_error(
                PlatformErrorKind::Browser,
                "Could not listen for picker cancellation",
                e,
            )
        })?;
    doc.body()
        .ok_or_else(|| {
            PlatformError::new(
                PlatformErrorKind::Unavailable,
                "Browser body is unavailable",
            )
        })?
        .append_child(&picker.input)
        .map_err(|e| {
            js_error(
                PlatformErrorKind::Browser,
                "Could not attach file picker",
                e,
            )
        })?;
    picker.input.click();
    let file = rx.await.map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::Browser,
            "File picker closed before returning a result",
        )
    })?;
    drop(picker);
    Ok(file)
}
fn download(bytes: &[u8], name: &str, mime: &str) -> Result<()> {
    let array = js_sys::Array::new();
    array.push(&js_sys::Uint8Array::from(bytes));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&array, &options)
        .map_err(|e| js_error(PlatformErrorKind::Browser, "Could not create download", e))?;
    let url = Url::create_object_url_with_blob(&blob).map_err(|e| {
        js_error(
            PlatformErrorKind::Browser,
            "Could not create download URL",
            e,
        )
    })?;
    let result = (|| {
        let anchor: HtmlAnchorElement = document()?
            .create_element("a")
            .map_err(|e| {
                js_error(
                    PlatformErrorKind::Browser,
                    "Could not create download link",
                    e,
                )
            })?
            .dyn_into()
            .map_err(|e| {
                js_error(
                    PlatformErrorKind::Browser,
                    "Invalid download link",
                    e.into(),
                )
            })?;
        anchor.set_href(&url);
        anchor.set_download(name);
        anchor.set_hidden(true);
        document()?
            .body()
            .ok_or_else(|| {
                PlatformError::new(
                    PlatformErrorKind::Unavailable,
                    "Browser body is unavailable",
                )
            })?
            .append_child(&anchor)
            .map_err(|e| {
                js_error(
                    PlatformErrorKind::Browser,
                    "Could not attach download link",
                    e,
                )
            })?;
        anchor.click();
        anchor.remove();
        Ok(())
    })();
    if result.is_err() {
        let _ = Url::revoke_object_url(&url);
    } else {
        // Allow navigation/download consumers to resolve the Blob before revocation.
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(1000).await;
            let _ = Url::revoke_object_url(&url);
        });
    }
    result
}
impl PlatformServices for WebPlatform {
    async fn open_jff(&self) -> Result<Option<OpenedFile>> {
        let Some(file) = pick_file().await? else {
            return Ok(None);
        };
        if file.size() > MAX_IMPORT_UNITS as f64 * 4.0 {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidData,
                "Document exceeds the 5 MB import limit",
            ));
        }
        let content = wasm_bindgen_futures::JsFuture::from(file.text())
            .await
            .map_err(|e| {
                js_error(
                    PlatformErrorKind::Browser,
                    "Could not read selected file",
                    e,
                )
            })?
            .as_string()
            .ok_or_else(|| {
                PlatformError::new(PlatformErrorKind::Browser, "File read did not return text")
            })?;
        check_import(&content)?;
        Ok(Some(OpenedFile {
            name: file.name(),
            content,
            path: None,
        }))
    }
    async fn save_jff(
        &self,
        default_name: &str,
        content: &str,
        _current_path: Option<&str>,
    ) -> Result<Option<SavedFile>> {
        let name = suggested_name(default_name, "jff");
        download(content.as_bytes(), &name, "application/xml;charset=utf-8")?;
        Ok(Some(SavedFile { name, path: None }))
    }
    async fn export_png(&self, bytes: &[u8], default_name: &str) -> Result<bool> {
        download(bytes, &suggested_name(default_name, "png"), "image/png")?;
        Ok(true)
    }
    async fn confirm_dialog(&self, message: &str) -> Result<bool> {
        window()?
            .confirm_with_message(message)
            .map_err(|e| js_error(PlatformErrorKind::Browser, "Could not show confirmation", e))
    }
    async fn show_error_dialog(&self, message: &str) -> Result<()> {
        window()?
            .alert_with_message(message)
            .map_err(|e| js_error(PlatformErrorKind::Browser, "Could not show error", e))
    }
    fn save_recovery_draft(&self, draft: &RecoveryDraft) -> Result<()> {
        storage()?
            .set_item(RECOVERY_KEY, &encode_draft(draft)?)
            .map_err(|e| {
                js_error(
                    PlatformErrorKind::Storage,
                    "Could not save recovery draft",
                    e,
                )
            })
    }
    fn load_recovery_draft(&self) -> Result<Option<RecoveryDraft>> {
        storage()?
            .get_item(RECOVERY_KEY)
            .map_err(|e| {
                js_error(
                    PlatformErrorKind::Storage,
                    "Could not load recovery draft",
                    e,
                )
            })?
            .map(|raw| decode_draft(&raw))
            .transpose()
    }
    fn clear_recovery_draft(&self) -> Result<()> {
        storage()?.remove_item(RECOVERY_KEY).map_err(|e| {
            js_error(
                PlatformErrorKind::Storage,
                "Could not remove recovery draft",
                e,
            )
        })
    }
}
/// Keep this guard alive for the window lifetime; update it after save, edit or restore.
pub struct BeforeUnloadGuard {
    window: web_sys::Window,
    callback: Closure<dyn FnMut(BeforeUnloadEvent)>,
    active: bool,
}
impl BeforeUnloadGuard {
    pub fn new() -> Result<Self> {
        Ok(Self {
            window: window()?,
            callback: Closure::wrap(Box::new(|event: BeforeUnloadEvent| {
                event.prevent_default();
                event.set_return_value("");
            }) as Box<dyn FnMut(BeforeUnloadEvent)>),
            active: false,
        })
    }
    pub fn set_dirty(&mut self, dirty: bool) -> Result<()> {
        if self.active == dirty {
            return Ok(());
        }
        if dirty {
            self.window.add_event_listener_with_callback(
                "beforeunload",
                self.callback.as_ref().unchecked_ref(),
            )
        } else {
            self.window.remove_event_listener_with_callback(
                "beforeunload",
                self.callback.as_ref().unchecked_ref(),
            )
        }
        .map_err(|e| {
            js_error(
                PlatformErrorKind::Browser,
                "Could not update close protection",
                e,
            )
        })?;
        self.active = dirty;
        Ok(())
    }
}
impl Drop for BeforeUnloadGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = self.window.remove_event_listener_with_callback(
                "beforeunload",
                self.callback.as_ref().unchecked_ref(),
            );
        }
    }
}
