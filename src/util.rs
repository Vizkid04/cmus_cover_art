#![allow(dead_code)]

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const CACHE_DIR: &str = "/home/vizkid/.config/cmus/cmus_cover_art/target/release/.cover";
pub const COVER_0: &str = "/home/vizkid/.config/cmus/cmus_cover_art/target/release/.cover/cover_0.png";
pub const COVER_1: &str = "/home/vizkid/.config/cmus/cmus_cover_art/target/release/.cover/cover_1.png";
pub const METADATA_PATH: &str = "/home/vizkid/.config/cmus/cmus_cover_art/target/release/.cover/metadata.txt";
pub const FALLBACK_IMAGE: &str = "/home/vizkid/.config/cmus/cmus_cover_art/Violet_Evergarden.jpg";

#[derive(Debug, Clone, Default)]
pub struct TrackInfo {
    pub status: String,
    pub file: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: String,
    pub cover: String,
}

pub fn write_metadata(info: &TrackInfo) {
    let content = format!(
        "status={}\nfile={}\ntitle={}\nartist={}\nalbum={}\nduration={}\ncover={}\n",
        info.status, info.file, info.title, info.artist, info.album, info.duration, info.cover
    );
    let tmp_path = format!("{}.{}.tmp", METADATA_PATH, std::process::id());
    if fs::write(&tmp_path, content).is_ok() {
        if fs::rename(&tmp_path, METADATA_PATH).is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
    }
}

pub fn read_metadata() -> TrackInfo {
    let mut info = TrackInfo::default();
    if let Ok(content) = fs::read_to_string(METADATA_PATH) {
        for line in content.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "status"   => info.status = value.to_string(),
                    "file"     => info.file = value.to_string(),
                    "title"    => info.title = value.to_string(),
                    "artist"   => info.artist = value.to_string(),
                    "album"    => info.album = value.to_string(),
                    "duration" => info.duration = value.to_string(),
                    "cover"    => info.cover = value.to_string(),
                    _ => {}
                }
            }
        }
    }
    info
}

pub fn copy_atomic(src: &Path, dst: &str) -> bool {
    let tmp = format!("{}.{}.tmp", dst, std::process::id());
    if fs::copy(src, &tmp).is_ok() && fs::rename(&tmp, dst).is_ok() {
        true
    } else {
        let _ = fs::remove_file(&tmp);
        false
    }
}

pub fn extract_cover(input: &str, output: &str) -> bool {
    let tmp_output = format!("{}.{}.tmp.png", output, std::process::id());
    let ok = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-i", input, "-map", "0:v:0", "-frames:v", "1", &tmp_output])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if ok && fs::rename(&tmp_output, output).is_ok() {
        true
    } else {
        let _ = fs::remove_file(&tmp_output);
        false
    }
}

pub fn show_image(path: &str) {
    let target = if Path::new(path).exists() && fs::metadata(path).map(|m| m.len() > 0).unwrap_or(false) {
        path
    } else {
        FALLBACK_IMAGE
    };

    // Render completely into memory first so kitten icat never gets an empty/EOF stream
    let output = match Command::new("magick")
        .args([target, "-resize", "800x800!", "png:-"])
        .output()
    {
        Ok(out) if out.status.success() && !out.stdout.is_empty() => out.stdout,
        _ => {
            if target != FALLBACK_IMAGE {
                match Command::new("magick")
                    .args([FALLBACK_IMAGE, "-resize", "800x800!", "png:-"])
                    .output()
                {
                    Ok(out) if out.status.success() && !out.stdout.is_empty() => out.stdout,
                    _ => return,
                }
            } else {
                return;
            }
        }
    };

    if let Ok(mut icat) = Command::new("kitten")
        .args(["icat", "--place=65x60@3x1", "--stdin=yes"])
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        if let Some(mut stdin) = icat.stdin.take() {
            let _ = stdin.write_all(&output);
        }
        let _ = icat.wait();
    }
}
