//! Opening and saving files on the desktop (system file dialogs) and in the browser
//! (file picker and downloads).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// A drawing (.aac.json) or plain text (.txt) to open as the drawing.
    OpenDrawing,
    /// Plain text to paste in as a floating block.
    ImportAscii,
    /// A component library (.json).
    Library,
}

pub struct Loaded {
    pub purpose: Purpose,
    pub name: String,
    pub text: String,
}

pub struct Filter {
    pub label: &'static str,
    pub ext: &'static [&'static str],
}

pub const DRAWING: Filter = Filter { label: "ASCII Circuit", ext: &["json", "aac"] };
pub const TEXT: Filter = Filter { label: "Text", ext: &["txt", "asc"] };
pub const SVG: Filter = Filter { label: "SVG", ext: &["svg"] };
pub const LIBRARY: Filter = Filter { label: "Library", ext: &["json"] };

fn filters_for(purpose: Purpose) -> Vec<&'static Filter> {
    match purpose {
        Purpose::OpenDrawing => vec![&DRAWING, &TEXT],
        Purpose::ImportAscii => vec![&TEXT],
        Purpose::Library => vec![&LIBRARY],
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;
    use std::path::PathBuf;

    #[derive(Default)]
    pub struct FileIo {
        pub current: Option<PathBuf>,
    }

    impl FileIo {
        pub fn open(&mut self, purpose: Purpose, _ctx: &egui::Context) -> Option<Result<Loaded, String>> {
            let mut dialog = rfd::FileDialog::new();
            for f in filters_for(purpose) {
                dialog = dialog.add_filter(f.label, f.ext);
            }
            dialog = dialog.add_filter("*", &["*"]);
            let path = dialog.pick_file()?;
            let result = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .map(|bytes| Loaded {
                    purpose,
                    name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    text: String::from_utf8_lossy(&bytes).to_string(),
                });
            if purpose == Purpose::OpenDrawing && result.is_ok() {
                let is_drawing = path.extension().map(|e| e == "json" || e == "aac").unwrap_or(false);
                self.current = if is_drawing { Some(path) } else { None };
            }
            Some(result)
        }

        pub fn poll(&mut self) -> Vec<Result<Loaded, String>> {
            Vec::new()
        }

        /// Saves with a dialog; returns the file name, or None if cancelled.
        pub fn save_as(&mut self, suggested: &str, filter: &Filter, content: &str, remember: bool) -> Result<Option<String>, String> {
            let mut dialog = rfd::FileDialog::new().set_file_name(suggested).add_filter(filter.label, filter.ext);
            if let Some(dir) = self.current.as_ref().and_then(|p| p.parent()) {
                dialog = dialog.set_directory(dir);
            }
            let Some(path) = dialog.save_file() else { return Ok(None) };
            std::fs::write(&path, content).map_err(|e| e.to_string())?;
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if remember {
                self.current = Some(path);
            }
            Ok(Some(name))
        }

        /// Saves to the file last opened or saved, or asks where.
        pub fn save(&mut self, suggested: &str, filter: &Filter, content: &str) -> Result<Option<String>, String> {
            if let Some(path) = self.current.clone() {
                std::fs::write(&path, content).map_err(|e| e.to_string())?;
                return Ok(Some(path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
            }
            self.save_as(suggested, filter, content, true)
        }

        pub fn forget(&mut self) {
            self.current = None;
        }

        pub fn current_name(&self) -> Option<String> {
            self.current.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string())
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::JsCast;

    #[derive(Default)]
    pub struct FileIo {
        inbox: Rc<RefCell<Vec<Result<Loaded, String>>>>,
    }

    impl FileIo {
        pub fn open(&mut self, purpose: Purpose, ctx: &egui::Context) -> Option<Result<Loaded, String>> {
            let mut dialog = rfd::AsyncFileDialog::new();
            for f in filters_for(purpose) {
                dialog = dialog.add_filter(f.label, f.ext);
            }
            let inbox = self.inbox.clone();
            let ctx = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(handle) = dialog.pick_file().await {
                    let bytes = handle.read().await;
                    inbox.borrow_mut().push(Ok(Loaded {
                        purpose,
                        name: handle.file_name(),
                        text: String::from_utf8_lossy(&bytes).to_string(),
                    }));
                    ctx.request_repaint();
                }
            });
            None
        }

        pub fn poll(&mut self) -> Vec<Result<Loaded, String>> {
            std::mem::take(&mut *self.inbox.borrow_mut())
        }

        pub fn save_as(&mut self, suggested: &str, _filter: &Filter, content: &str, _remember: bool) -> Result<Option<String>, String> {
            download(suggested, content).map(|_| Some(suggested.to_string()))
        }

        pub fn save(&mut self, suggested: &str, filter: &Filter, content: &str) -> Result<Option<String>, String> {
            self.save_as(suggested, filter, content, true)
        }

        pub fn forget(&mut self) {}

        pub fn current_name(&self) -> Option<String> {
            None
        }
    }

    fn download(name: &str, content: &str) -> Result<(), String> {
        let err = |e: wasm_bindgen::JsValue| format!("{e:?}");
        let window = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let parts = js_sys::Array::new();
        parts.push(&wasm_bindgen::JsValue::from_str(content));
        let props = web_sys::BlobPropertyBag::new();
        props.set_type("text/plain;charset=utf-8");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &props).map_err(err)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(err)?;
        let a: web_sys::HtmlAnchorElement = document.create_element("a").map_err(err)?.dyn_into().map_err(|_| "anchor")?;
        a.set_href(&url);
        a.set_download(name);
        a.click();
        let _ = web_sys::Url::revoke_object_url(&url);
        Ok(())
    }
}

pub use imp::FileIo;

/// The HTML version of a drawing for the clipboard: a monospaced block, so rich-text
/// programs (Word, Outlook, Teams, mail) keep every column in place.
pub fn html_block(text: &str) -> String {
    let escaped = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\u{a0}', "&nbsp;");
    format!(
        "<pre style=\"font-family:Consolas,'Courier New',Menlo,'DejaVu Sans Mono',monospace;font-size:10pt;line-height:1.15;margin:0;white-space:pre\">{escaped}</pre>"
    )
}

/// Copies a drawing. `plain` is what plain-text programs get; `drawing` (without any ```
/// wrapping) goes into the monospaced HTML block on the desktop.
#[cfg(not(target_arch = "wasm32"))]
pub fn copy_text_block(ctx: &egui::Context, plain: &str, drawing: &str) {
    use std::sync::{Mutex, OnceLock};
    // Kept alive for the whole run: on Linux the clipboard content lives as long as this does.
    static CLIPBOARD: OnceLock<Mutex<Option<arboard::Clipboard>>> = OnceLock::new();
    let plain = if cfg!(windows) { plain.replace('\n', "\r\n") } else { plain.to_string() };
    let cell = CLIPBOARD.get_or_init(|| Mutex::new(arboard::Clipboard::new().ok()));
    let done = match cell.lock() {
        Ok(mut guard) => match guard.as_mut() {
            Some(cb) => cb.set_html(html_block(drawing), Some(plain.clone())).is_ok(),
            None => false,
        },
        Err(_) => false,
    };
    if !done {
        ctx.copy_text(plain);
    }
}

#[cfg(target_arch = "wasm32")]
pub fn copy_text_block(ctx: &egui::Context, plain: &str, _drawing: &str) {
    ctx.copy_text(plain.to_string());
}
