use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::process::Command;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;
use tokio::task::AbortHandle;

use crate::app::AppEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerBackend {
    None,
    Mpv,
    Ffplay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    Eof,
    Error,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PlayerState {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone)]
pub struct TrackInfo {
    pub title:       String,
    pub artist:      String,
    pub album:       String,
    pub duration:    u64,
    pub bit_depth:   Option<u32>,
    pub sample_rate: u32,
    pub codec:       String,
    pub quality:     Option<String>,
}

pub struct Player {
    kill_tx:     Option<oneshot::Sender<()>>,
    ipc_task:    Option<AbortHandle>,
    socket_path: Option<PathBuf>,
    pub backend: PlayerBackend,
    pub state:   PlayerState,
    pub current: Option<TrackInfo>,
    pub volume:  u8,
    pub elapsed: Duration,
    last_tick:   Option<Instant>,
}

fn make_socket_path(generation: u64) -> PathBuf {
    let pid = std::process::id();
    let filename = format!("tuidal-mpv-{pid}-{generation}.sock");
    let candidate = dirs::runtime_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(&filename);
    if candidate.as_os_str().len() <= 100 {
        return candidate;
    }

    let short_dir = PathBuf::from(format!("/tmp/tuidal-{pid}"));
    if std::fs::create_dir_all(&short_dir).is_ok() {
        let _ = std::fs::set_permissions(&short_dir, std::fs::Permissions::from_mode(0o700));
        return short_dir.join(filename);
    }
    PathBuf::from(format!("/tmp/{filename}"))
}

impl Player {
    pub fn new() -> Self {
        Self {
            kill_tx:     None,
            ipc_task:    None,
            socket_path: None,
            backend:     PlayerBackend::None,
            state:       PlayerState::Stopped,
            current:     None,
            volume:      85,
            elapsed:     Duration::ZERO,
            last_tick:   None,
        }
    }

    pub fn play(
        &mut self,
        url: &str,
        info: TrackInfo,
        generation: u64,
        tx: UnboundedSender<AppEvent>,
    ) {
        self.stop();
        self.current   = Some(info);
        self.elapsed   = Duration::ZERO;
        self.last_tick = Some(Instant::now());

        let sock_path = make_socket_path(generation);
        let _ = std::fs::remove_file(&sock_path);

        let mut mpv_args = vec![
            "--no-video".to_string(),
            "--really-quiet".to_string(),
            "--input-media-keys=no".to_string(),
            format!("--input-ipc-server={}", sock_path.display()),
            format!("--volume={}", self.volume),
        ];
        #[cfg(target_os = "linux")]
        mpv_args.push("--audio-device=alsa/default".to_string());
        mpv_args.push(url.to_string());

        let mpv_child = Command::new("mpv")
            .args(&mpv_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn();

        match mpv_child {
            Ok(mut child) => {
                self.backend     = PlayerBackend::Mpv;
                self.state       = PlayerState::Playing;
                self.socket_path = Some(sock_path.clone());

                let (kill_tx, kill_rx) = oneshot::channel::<()>();
                self.kill_tx = Some(kill_tx);

                let sock_for_sup = sock_path.clone();
                let tx_sup = tx.clone();
                tokio::spawn(async move {
                    let success = tokio::select! {
                        status = child.wait() => status.map(|s| s.success()).unwrap_or(false),
                        _ = kill_rx => {
                            let sock_quit = sock_for_sup.clone();
                            let _ = tokio::time::timeout(Duration::from_millis(50), async move {
                                if let Ok(mut stream) = UnixStream::connect(&sock_quit).await {
                                    let _ = stream.write_all(b"{\"command\":[\"quit\"]}\n").await;
                                }
                            }).await;
                            match tokio::time::timeout(Duration::from_millis(300), child.wait()).await {
                                Ok(res) => res.map(|s| s.success()).unwrap_or(false),
                                Err(_) => {
                                    let _ = child.kill().await;
                                    let _ = child.wait().await;
                                    false
                                }
                            }
                        }
                    };
                    let _ = std::fs::remove_file(&sock_for_sup);
                    let _ = tx_sup.send(AppEvent::PlayerExited { generation, success });
                });

                let reader_handle = tokio::spawn(observe_mpv_ipc(sock_path, generation, tx))
                    .abort_handle();
                self.ipc_task = Some(reader_handle);
            }
            Err(_) => {
                let ffplay_child = Command::new("ffplay")
                    .args(["-nodisp", "-autoexit", "-loglevel", "quiet", url])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .kill_on_drop(true)
                    .spawn();

                match ffplay_child {
                    Ok(mut child) => {
                        self.backend     = PlayerBackend::Ffplay;
                        self.state       = PlayerState::Playing;
                        self.socket_path = None;

                        let (kill_tx, kill_rx) = oneshot::channel::<()>();
                        self.kill_tx = Some(kill_tx);

                        tokio::spawn(async move {
                            let success = tokio::select! {
                                status = child.wait() => status.map(|s| s.success()).unwrap_or(false),
                                _ = kill_rx => {
                                    let _ = child.kill().await;
                                    let _ = child.wait().await;
                                    false
                                }
                            };
                            let _ = tx.send(AppEvent::PlayerExited { generation, success });
                        });
                    }
                    Err(_) => {
                        self.backend   = PlayerBackend::None;
                        self.state     = PlayerState::Stopped;
                        self.last_tick = None;
                        let _ = tx.send(AppEvent::StreamError(
                            "No se pudo iniciar mpv ni ffplay".to_string(),
                        ));
                    }
                }
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(handle) = self.ipc_task.take() {
            handle.abort();
        }
        if let Some(kill_tx) = self.kill_tx.take() {
            let _ = kill_tx.send(());
        }
        self.socket_path = None;
        self.backend     = PlayerBackend::None;
        self.state       = PlayerState::Stopped;
        self.elapsed     = Duration::ZERO;
        self.last_tick   = None;
    }

    pub fn mark_stopped(&mut self) {
        if let Some(handle) = self.ipc_task.take() {
            handle.abort();
        }
        self.kill_tx     = None;
        self.socket_path = None;
        self.backend     = PlayerBackend::None;
        self.state       = PlayerState::Stopped;
        self.last_tick   = None;
    }

    pub fn set_elapsed_from_ipc(&mut self, secs: f64) {
        if secs.is_finite() && secs >= 0.0 {
            self.elapsed = Duration::from_secs_f64(secs);
        }
    }

    pub fn toggle_pause(&mut self) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        match self.state {
            PlayerState::Playing => {
                self.ipc_cmd(r#"{"command":["set_property","pause",true]}"#);
                self.state     = PlayerState::Paused;
                self.last_tick = None;
            }
            PlayerState::Paused => {
                self.ipc_cmd(r#"{"command":["set_property","pause",false]}"#);
                self.state     = PlayerState::Playing;
                self.last_tick = Some(Instant::now());
            }
            PlayerState::Stopped => {}
        }
        true
    }

    pub fn set_volume(&mut self, v: u8) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        self.volume = v.min(100);
        self.ipc_cmd(&format!(
            r#"{{"command":["set_property","volume",{}]}}"#,
            self.volume
        ));
        true
    }

    pub fn volume_up(&mut self) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        self.volume = (self.volume + 5).min(100);
        self.ipc_cmd(&format!(
            r#"{{"command":["set_property","volume",{}]}}"#,
            self.volume
        ));
        true
    }

    pub fn volume_down(&mut self) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        self.volume = self.volume.saturating_sub(5);
        self.ipc_cmd(&format!(
            r#"{{"command":["set_property","volume",{}]}}"#,
            self.volume
        ));
        true
    }

    pub fn seek_forward(&mut self) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        self.ipc_cmd(r#"{"command":["seek",10,"relative"]}"#);
        if let Some(info) = &self.current {
            let max = Duration::from_secs(info.duration);
            self.elapsed = (self.elapsed + Duration::from_secs(10)).min(max);
        }
        true
    }

    pub fn seek_backward(&mut self) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        self.ipc_cmd(r#"{"command":["seek",-10,"relative"]}"#);
        self.elapsed = self.elapsed.saturating_sub(Duration::from_secs(10));
        true
    }

    pub fn seek_to(&mut self, secs: u64) -> bool {
        if self.backend == PlayerBackend::Ffplay {
            return false;
        }
        self.ipc_cmd(&format!(
            r#"{{"command":["seek",{},"absolute"]}}"#,
            secs
        ));
        self.elapsed = Duration::from_secs(secs);
        true
    }

    fn ipc_cmd(&self, json: &str) {
        let Some(sock_path) = self.socket_path.clone() else {
            return;
        };
        let msg = format!("{json}\n");
        tokio::spawn(async move {
            if let Ok(mut stream) = UnixStream::connect(&sock_path).await {
                let _ = stream.write_all(msg.as_bytes()).await;
            }
        });
    }

    pub fn tick(&mut self) {
        if self.backend == PlayerBackend::Ffplay
            && self.state == PlayerState::Playing
            && let Some(last) = self.last_tick
        {
            self.elapsed += last.elapsed();
            self.last_tick = Some(Instant::now());
        }
    }

    pub fn progress(&self) -> f64 {
        if let Some(info) = &self.current
            && info.duration > 0
        {
            return (self.elapsed.as_secs_f64() / info.duration as f64).min(1.0);
        }
        0.0
    }

    pub fn elapsed_str(&self) -> String {
        let s = self.elapsed.as_secs();
        format!("{}:{:02}", s / 60, s % 60)
    }
}

async fn connect_with_retry(sock_path: &Path) -> Option<UnixStream> {
    for _ in 0..20 {
        if let Ok(stream) = UnixStream::connect(sock_path).await {
            return Some(stream);
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    None
}

async fn observe_mpv_ipc(
    sock_path: PathBuf,
    generation: u64,
    tx: UnboundedSender<AppEvent>,
) {
    let Some(stream) = connect_with_retry(&sock_path).await else {
        crate::log::log_debug("mpv-ipc", "Timed out waiting for mpv IPC socket");
        return;
    };

    let (read_half, mut write_half) = stream.into_split();
    if write_half
        .write_all(b"{\"command\":[\"observe_property\",1,\"time-pos\"]}\n")
        .await
        .is_err()
    {
        return;
    }

    let mut lines = BufReader::new(read_half).lines();
    let mut last_emitted: Option<f64> = None;

    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let Some(event) = val.get("event").and_then(|e| e.as_str()) else {
            continue;
        };

        if event == "property-change"
            && val.get("name").and_then(|n| n.as_str()) == Some("time-pos")
            && let Some(secs) = val.get("data").and_then(|d| d.as_f64())
            && last_emitted.is_none_or(|prev| (secs - prev).abs() >= 0.25)
        {
            last_emitted = Some(secs);
            let _ = tx.send(AppEvent::PlayerTimePos { generation, secs });
        } else if event == "end-file" {
            let reason = match val.get("reason").and_then(|r| r.as_str()) {
                Some("eof") => EndReason::Eof,
                Some("error") => EndReason::Error,
                _ => EndReason::Other,
            };
            let _ = tx.send(AppEvent::PlayerEnded { generation, reason });
            break;
        }
    }
}
