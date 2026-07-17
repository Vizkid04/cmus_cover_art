mod util;
use util::{extract_cover, write_metadata, CACHE_DIR, COVER_PATH, FALLBACK_IMAGE, TrackInfo};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let _ = fs::create_dir_all(CACHE_DIR);
    let args: Vec<String> = env::args().collect();
    let mut info = TrackInfo::default();
    
    for chunk in args[1..].chunks_exact(2) {
        match chunk[0].as_str() {
            "status"   => info.status = chunk[1].clone(),
            "file"     => info.file = chunk[1].clone(),
            "title"    => info.title = chunk[1].clone(),
            "artist"   => info.artist = chunk[1].clone(),
            "album"    => info.album = chunk[1].clone(),
            "duration" => info.duration = chunk[1].clone(),
            _ => {}
        }
    }

    if info.status == "playing" && !info.file.is_empty() {
        let _ = Command::new("/home/vizkid/Documents/Projects/music-brain/target/release/update_queue")
            .arg(&info.file)
            .status();
    }

    let mut cover_resolved = false;
    if !info.file.is_empty() {
        if extract_cover(&info.file) {
            cover_resolved = true;
        } else if let Some(file_dir) = Path::new(&info.file).parent() {
            let cover_jpg = file_dir.join("cover.jpg");
            let folder_jpg = file_dir.join("folder.jpg");

            if cover_jpg.exists() {
                let _ = fs::copy(cover_jpg, COVER_PATH);
                cover_resolved = true;
            } else if folder_jpg.exists() {
                let _ = fs::copy(folder_jpg, COVER_PATH);
                cover_resolved = true;
            }
        }
    }

    if !cover_resolved {
        let _ = fs::copy(FALLBACK_IMAGE, COVER_PATH);
    }

    write_metadata(&info);
}
