mod util;
use util::{read_metadata, METADATA_PATH, CACHE_DIR, TrackInfo};
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::RwLock;
use zbus::{interface, connection, zvariant::{ObjectPath, Value}};
use notify::{Watcher, RecommendedWatcher, Config, RecursiveMode, EventKind};

struct MprisRoot;

#[interface(name = "org.mpris.MediaPlayer2")]
impl MprisRoot {
    #[zbus(property)] fn can_quit(&self) -> bool { false }
    #[zbus(property)] fn can_raise(&self) -> bool { false }
    #[zbus(property)] fn has_track_list(&self) -> bool { false }
    #[zbus(property)] fn identity(&self) -> String { "cmus-rust".to_string() }
    #[zbus(property)] fn supported_uri_schemes(&self) -> Vec<String> { vec!["file".to_string()] }
    #[zbus(property)] fn supported_mime_types(&self) -> Vec<String> { vec![] }
}

struct MprisPlayer {
    state: Arc<RwLock<TrackInfo>>,
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl MprisPlayer {
    #[zbus(property)]
    async fn playback_status(&self) -> String {
        let s = self.state.read().await;
        match s.status.as_str() {
            "playing" => "Playing".to_string(),
            "paused" => "Paused".to_string(),
            _ => "Stopped".to_string(),
        }
    }

    #[zbus(property)]
    async fn metadata(&self) -> HashMap<String, Value<'static>> {
        let s = self.state.read().await;
        let mut m = HashMap::new();
        
        let track_hash = {
            let mut hasher = DefaultHasher::new();
            s.file.hash(&mut hasher);
            hasher.finish()
        };
        let path_str = format!("/org/cmus/track/{:x}", track_hash);
        if let Ok(obj_path) = ObjectPath::try_from(path_str) {
            m.insert("mpris:trackid".to_string(), Value::from(obj_path));
        }
        
        if !s.title.is_empty() { m.insert("xesam:title".to_string(), Value::from(s.title.clone())); }
        if !s.artist.is_empty() { m.insert("xesam:artist".to_string(), Value::from(vec![s.artist.clone()])); }
        if !s.album.is_empty() { m.insert("xesam:album".to_string(), Value::from(s.album.clone())); }
        if !s.file.is_empty() { m.insert("xesam:url".to_string(), Value::from(format!("file://{}", s.file))); }
        
        if !s.duration.is_empty() {
            if let Ok(secs) = s.duration.parse::<i64>() {
                m.insert("mpris:length".to_string(), Value::from(secs * 1_000_000));
            }
        }
        
        if Path::new(&s.cover).exists() {
            m.insert("mpris:artUrl".to_string(), Value::from(format!("file://{}", s.cover)));
        }
        m
    }

    #[zbus(property)]
    async fn position(&self) -> i64 {
        if let Ok(output) = Command::new("cmus-remote").arg("-Q").output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if let Some((key, val)) = line.split_once(' ') {
                    if key == "position" {
                        if let Ok(pos_secs) = val.trim().parse::<i64>() {
                            return pos_secs * 1_000_000;
                        }
                    }
                }
            }
        }
        0
    }

    #[zbus(property)] fn can_control(&self) -> bool { true }
    #[zbus(property)] fn can_go_next(&self) -> bool { true }
    #[zbus(property)] fn can_go_previous(&self) -> bool { true }
    #[zbus(property)] fn can_play(&self) -> bool { true }
    #[zbus(property)] fn can_pause(&self) -> bool { true }

    async fn next(&self) { let _ = Command::new("cmus-remote").arg("-n").status(); }
    async fn previous(&self) { let _ = Command::new("cmus-remote").arg("-r").status(); }
    async fn play_pause(&self) { let _ = Command::new("cmus-remote").arg("-u").status(); }
    async fn play(&self) { let _ = Command::new("cmus-remote").arg("-p").status(); }
    async fn pause(&self) { let _ = Command::new("cmus-remote").arg("-u").status(); }
    async fn stop(&self) { let _ = Command::new("cmus-remote").arg("-s").status(); }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(RwLock::new(read_metadata()));
    let player = MprisPlayer { state: state.clone() };

    let conn = connection::Builder::session()?
        .name("org.mpris.MediaPlayer2.cmus")?
        .serve_at("/org/mpris/MediaPlayer2", MprisRoot)?
        .serve_at("/org/mpris/MediaPlayer2", player)?
        .build()
        .await?;

    let (tx, mut rx) = tokio::sync::mpsc::channel(10);
    let mut watcher = RecommendedWatcher::new(move |res| { let _ = tx.blocking_send(res); }, Config::default())?;
    watcher.watch(Path::new(CACHE_DIR), RecursiveMode::NonRecursive)?;

    let object_server = conn.object_server();
    while let Some(Ok(event)) = rx.recv().await {
        if event.paths.iter().any(|p| p == Path::new(METADATA_PATH))
            && matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_))
        {
            let new_meta = read_metadata();
            {
                let mut s = state.write().await;
                *s = new_meta;
            }
            
            let interface_ref = object_server.interface::<_, MprisPlayer>("/org/mpris/MediaPlayer2").await?;
            let iface = interface_ref.get().await;
            iface.playback_status_changed(interface_ref.signal_emitter()).await?;
            iface.metadata_changed(interface_ref.signal_emitter()).await?;
        }
    }
    Ok(())
}systemctl --user restart cmus-mpris.service
