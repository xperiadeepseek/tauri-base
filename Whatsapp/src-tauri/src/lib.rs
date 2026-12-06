use tauri::{webview::DownloadEvent, WebviewWindowBuilder};

const BLOCK_EDGE_UI_SCRIPT: &str = r#"
(() => {
  if (window.__edgeUiBlocked) return;
  window.__edgeUiBlocked = true;

  const blockedCtrl = new Set(["f", "g", "h", "j", "p", "r", "u"]);
  const blockedCtrlShift = new Set(["c", "i", "j", "r", "s"]);
  const blockedFn = new Set(["F3", "F5", "F7", "F12"]);

  window.addEventListener(
    "keydown",
    (e) => {
      const key = e.key.toLowerCase();

      if ((e.ctrlKey || e.metaKey) && !e.shiftKey && blockedCtrl.has(key)) {
        e.preventDefault();
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.shiftKey && blockedCtrlShift.has(key)) {
        e.preventDefault();
        return;
      }

      if (blockedFn.has(e.key)) {
        e.preventDefault();
        return;
      }

      if (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
        e.preventDefault();
      }
    },
    true
  );

  window.addEventListener("contextmenu", (e) => e.preventDefault(), true);
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let win_config = app
                .config()
                .app
                .windows
                .first()
                .expect("missing window config in tauri.conf.json")
                .clone();

            WebviewWindowBuilder::from_config(app.handle(), &win_config)?
                .initialization_script(BLOCK_EDGE_UI_SCRIPT)
                .on_download(|_webview, event| match event {
                    DownloadEvent::Requested { url, destination } => {
                        println!("Saving {url} -> {}", destination.display());
                        // `true` saves the file silently (suppresses Edge Downloads pane)
                        true
                    }
                    DownloadEvent::Finished { path, success, .. } => {
                        println!("Download finished (success={success}): {path:?}");
                        true
                    }
                    _ => true,
                })
                .build()?;

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}