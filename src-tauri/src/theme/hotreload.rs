use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc;
use tauri::Emitter;

pub fn watch_css(app: tauri::AppHandle, css_path: PathBuf) {
    std::thread::spawn(move || {
        let dir = css_path;
        let (tx, rx) = mpsc::channel();
        let mut watcher: RecommendedWatcher =
            Watcher::new(tx, notify::Config::default()).expect("Failed to create Watcher");

        watcher
            .watch(&dir, RecursiveMode::NonRecursive)
            .expect("Failed to watch css file");

        loop {
            match rx.recv() {
                Ok(Ok(event)) => {
                    // Only react if CSS file is involved
                    if !event
                        .paths
                        .iter()
                        .any(|p| p.extension().map(|ext| ext == "css").unwrap_or(false))
                    {
                        continue;
                    }

                    // Filter by meaningful event kinds
                    match event.kind {
                        EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_) => {
                            println!("CSS Updated");
                            let _ = app.emit("user-css-updated", ());
                        }
                        _ => {
                            // ignore other events
                        }
                    }
                }
                Ok(Err(e)) => eprintln!("Watch error: {:?}", e),
                Err(e) => {
                    eprintln!("Channel error: {}", e);
                    break;
                }
            }
        }
    });
}
