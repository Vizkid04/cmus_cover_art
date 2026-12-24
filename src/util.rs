#![allow(dead_code)]

use std::fs;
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
    let tmp_path = format!("{}.tmp", METADATA_PATH);
    if fs::write(&tmp_path, content).is_ok() {
        let _ = fs::rename(&tmp_path, METADATA_PATH);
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

pub fn extract_cover(input: &str, output: &str) -> bool {
    Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-i", input, "-map", "0:v:0", "-frames:v", "1", output])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn show_image(path: &str) {
    let target = if Path::new(path).exists() { path } else { FALLBACK_IMAGE };
    let mut magick = Command::new("magick")
        .args([target, "-resize", "800x800!", "png:-"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute magick");

    if let Some(stdout) = magick.stdout.take() {
        let _ = Command::new("kitten")
            .args(["icat", "--place=65x60@3x1", "--stdin=yes"])
            .stdin(stdout)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status();
    }
    let _ = magick.wait();
}
