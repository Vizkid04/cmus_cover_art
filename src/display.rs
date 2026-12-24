mod util;
use util::{show_image, read_metadata, CACHE_DIR, METADATA_PATH};
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::channel;

fn clear_screen() {
    let _ = Command::new("clear").status();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    clear_screen();

    let initial_meta = read_metadata();
    let mut last_track_id = format!("{}{}", initial_meta.file, initial_meta.status);
    if !initial_meta.cover.is_empty() {
        show_image(&initial_meta.cover);
    }

    let (tx, rx) = channel();
    let mut watcher = RecommendedWatcher::new(
        move |res| { let _ = tx.send(res); },
        Config::default()
    )?;

    watcher.watch(Path::new(CACHE_DIR), RecursiveMode::NonRecursive)?;

    for event in rx.into_iter().flatten() {
        if event.paths.iter().any(|p| p == Path::new(METADATA_PATH))
            && matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_))
        {
            let current_meta = read_metadata();
            if current_meta.cover.is_empty() {
                continue;
            }

            let current_track_id = format!("{}{}", current_meta.file, current_meta.status);

            if current_track_id != last_track_id {
                last_track_id = current_track_id;
                clear_screen();
                show_image(&current_meta.cover);
            }
        }
    }
    Ok(())
}
