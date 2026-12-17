use axum::{
    extract::{Path, Query, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc::UnboundedSender;

use crate::app::{ApiCommand, ApiStatus, ApiTrack, AppEvent};
use crate::tidal::{FavAlbum, Playlist, Mix, Quality, TidalClient, Track};

pub const PORT: u16 = 7837;

#[derive(Clone)]
struct ApiState {
    tx:            UnboundedSender<AppEvent>,
    status:        Arc<RwLock<ApiStatus>>,
    tidal_script:  String,
    tidal_quality: Arc<RwLock<Quality>>,
    tidal_python:  String,
}

impl ApiState {
    fn tidal(&self) -> TidalClient {
        let quality = *self.tidal_quality.read().unwrap();
        TidalClient::with_path_and_quality(
            self.tidal_script.clone(),
            quality,
            self.tidal_python.clone(),
        )
    }
}

fn log(msg: &str) {
    crate::log::log_debug("api", msg);
}

async fn reject_browser_cross_origin(req: Request, next: Next) -> Response {
    let host_ok = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| h == "127.0.0.1:7837" || h == "localhost:7837");
    if !host_ok {
        return StatusCode::FORBIDDEN.into_response();
    }

    if req.headers().contains_key(header::ORIGIN) {
        return StatusCode::FORBIDDEN.into_response();
    }

    if let Some(sfs) = req.headers().get("sec-fetch-site").and_then(|v| v.to_str().ok())
        && sfs != "none"
    {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(req).await
}

fn build_router(state: ApiState) -> Router {
    Router::new()
        .route("/status",                  get(handle_status))
        .route("/play-pause",              post(handle_play_pause))
        .route("/next",                    post(handle_next))
        .route("/previous",                post(handle_previous))
        .route("/volume-up",               post(handle_volume_up))
        .route("/volume-down",             post(handle_volume_down))
        .route("/volume",                  post(handle_volume_set))
        .route("/seek-forward",            post(handle_seek_forward))
        .route("/seek-backward",           post(handle_seek_backward))
        .route("/shuffle",                 post(handle_shuffle))
        .route("/repeat",                  post(handle_repeat))
        .route("/play-track",              post(handle_play_track))
        .route("/radio",                   post(handle_radio))
        .route("/just-play",               post(handle_just_play))
        .route("/queue",                   get(handle_queue))
        .route("/search",                  get(handle_search))
        .route("/library",                 get(handle_library))
        .route("/library/favorites",       get(handle_library_favorites))
        .route("/library/favorite-albums", get(handle_library_fav_albums))
        .route("/library/new-releases",    get(handle_library_new_releases))
        .route("/library/playlist/{uuid}", get(handle_library_playlist))
        .route("/library/mix/{id}",        get(handle_library_mix))
        .route("/library/album/{id}",      get(handle_library_album))
        .layer(middleware::from_fn(reject_browser_cross_origin))
        .with_state(state)
}

pub async fn start_server(
    tx:            UnboundedSender<AppEvent>,
    status:        Arc<RwLock<ApiStatus>>,
    tidal_script:  String,
    tidal_quality: Arc<RwLock<Quality>>,
    tidal_python:  String,
) {
    log("start_server: task started");
    let state = ApiState { tx, status, tidal_script, tidal_quality, tidal_python };
    let router = build_router(state);
    log("start_server: router built");

    log(&format!("start_server: binding 127.0.0.1:{PORT}"));
    let listener = match tokio::net::TcpListener::bind(("127.0.0.1", PORT)).await {
        Ok(l)  => { log(&format!("start_server: bound OK on port {PORT}")); l }
        Err(e) => { log(&format!("start_server: bind FAILED: {e}")); return; }
    };
    log("start_server: calling axum::serve");
    if let Err(e) = axum::serve(listener, router).await {
        log(&format!("start_server: serve error: {e}"));
    }
}

// ── Status ────────────────────────────────────────────────────────────────────

async fn handle_status(State(s): State<ApiState>) -> Json<ApiStatus> {
    Json(s.status.read().unwrap().clone())
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn send_cmd(s: &ApiState, cmd: ApiCommand) -> StatusCode {
    match s.tx.send(AppEvent::ApiCmd(cmd)) {
        Ok(_)  => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

// ── Playback controls ─────────────────────────────────────────────────────────

async fn handle_play_pause(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::PlayPause)
}
async fn handle_next(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::Next)
}
async fn handle_previous(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::Prev)
}
async fn handle_volume_up(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::VolumeUp)
}
async fn handle_volume_down(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::VolumeDown)
}

#[derive(Deserialize)]
struct VolumeQuery { level: u8 }

async fn handle_volume_set(State(s): State<ApiState>, Query(q): Query<VolumeQuery>) -> StatusCode {
    send_cmd(&s, ApiCommand::VolumeSet(q.level))
}
async fn handle_seek_forward(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::SeekForward)
}
async fn handle_seek_backward(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::SeekBackward)
}
async fn handle_shuffle(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::ToggleShuffle)
}
async fn handle_repeat(State(s): State<ApiState>) -> StatusCode {
    send_cmd(&s, ApiCommand::CycleRepeat)
}

// ── Play track ────────────────────────────────────────────────────────────────

async fn handle_play_track(
    State(s): State<ApiState>,
    Json(track): Json<ApiTrack>,
) -> StatusCode {
    send_cmd(&s, ApiCommand::PlayTrack(track))
}

#[derive(Deserialize)]
struct RadioQuery { track_id: Option<u64> }

async fn handle_radio(State(s): State<ApiState>, Query(q): Query<RadioQuery>) -> StatusCode {
    send_cmd(&s, ApiCommand::StartRadio(q.track_id))
}

#[derive(Deserialize)]
struct JustPlayQuery { q: String }

async fn handle_just_play(
    State(s): State<ApiState>,
    Query(p): Query<JustPlayQuery>,
) -> StatusCode {
    match s.tidal().search(&p.q, 1).await {
        Ok(tracks) if !tracks.is_empty() => {
            let t = &tracks[0];
            let api_track = ApiTrack {
                id:       t.id,
                title:    t.title.clone(),
                artist:   t.artist_names(),
                album:    t.album.title.clone(),
                duration: t.duration,
                cover_url: t.album.cover_url.clone(),
                audio_quality: t.audio_quality.clone(),
            };
            send_cmd(&s, ApiCommand::PlayTrack(api_track))
        }
        _ => StatusCode::NOT_FOUND,
    }
}

// ── Queue ─────────────────────────────────────────────────────────────────────

async fn handle_queue(State(s): State<ApiState>) -> Json<serde_json::Value> {
    let st = s.status.read().unwrap();
    Json(serde_json::json!({
        "tracks":        st.queue,
        "current_index": st.queue_index,
    }))
}

// ── Search ────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct SearchQuery {
    q:                  String,
    #[serde(default = "default_limit")]
    limit:              usize,
}
fn default_limit() -> usize { 20 }

async fn handle_search(
    State(s): State<ApiState>,
    Query(p): Query<SearchQuery>,
) -> Result<Json<Vec<Track>>, StatusCode> {
    s.tidal().search(&p.q, p.limit).await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

// ── Library ───────────────────────────────────────────────────────────────────

async fn handle_library(
    State(s): State<ApiState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let client    = s.tidal();
    let playlists = client.get_user_playlists().await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mixes     = client.get_user_mixes().await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(serde_json::json!({ "playlists": playlists, "mixes": mixes })))
}

async fn handle_library_favorites(
    State(s): State<ApiState>,
) -> Result<Json<Vec<Track>>, StatusCode> {
    s.tidal().get_favorite_tracks().await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn handle_library_fav_albums(
    State(s): State<ApiState>,
) -> Result<Json<Vec<FavAlbum>>, StatusCode> {
    s.tidal().get_favorite_albums().await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn handle_library_playlist(
    State(s): State<ApiState>,
    Path(uuid): Path<String>,
) -> Result<Json<Vec<Track>>, StatusCode> {
    s.tidal().get_playlist_tracks(&uuid).await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn handle_library_mix(
    State(s): State<ApiState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<Track>>, StatusCode> {
    s.tidal().get_mix_tracks(&id).await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn handle_library_album(
    State(s): State<ApiState>,
    Path(id): Path<u64>,
) -> Result<Json<Vec<Track>>, StatusCode> {
    s.tidal().get_album_tracks(id).await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn handle_library_new_releases(
    State(s): State<ApiState>,
) -> Result<Json<Vec<Track>>, StatusCode> {
    s.tidal().get_new_releases().await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

// Suppress unused-import warnings for types used only in return positions
const _: fn() = || {
    let _: Playlist;
    let _: Mix;
};

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request as HttpRequest;
    use tokio::sync::mpsc;
    use tower::ServiceExt;

    fn test_router() -> (Router, mpsc::UnboundedReceiver<AppEvent>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let state = ApiState {
            tx,
            status: Arc::new(RwLock::new(ApiStatus::default())),
            tidal_script: "tidal.py".to_string(),
            tidal_quality: Arc::new(RwLock::new(Quality::Lossless)),
            tidal_python: "python3".to_string(),
        };
        (build_router(state), rx)
    }

    #[tokio::test]
    async fn play_track_accepts_legacy_and_enriched_metadata() {
        let (app, mut rx) = test_router();
        let mut track = serde_json::json!({
            "id": 42, "title": "Low Sun", "artist": "Mira Vale", "album": "Afterlight", "duration": 248
        });
        for cover in [None, Some("https://img.example/320.jpg")] {
            if let Some(url) = cover {
                track["cover_url"] = url.into();
                track["audio_quality"] = "LOSSLESS".into();
            }
            let request = HttpRequest::builder()
                .method("POST")
                .uri("/play-track")
                .header(header::HOST, "localhost:7837")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(track.to_string()))
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let AppEvent::ApiCmd(ApiCommand::PlayTrack(received)) = rx.try_recv().unwrap() else {
                panic!("expected PlayTrack");
            };
            assert_eq!(received.cover_url.as_deref(), cover);
            assert_eq!(received.audio_quality.as_deref(), cover.map(|_| "LOSSLESS"));
        }
    }

    #[tokio::test]
    async fn allows_local_host_without_browser_headers() {
        let (app, mut rx) = test_router();
        let resp = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .uri("/status")
                    .header(header::HOST, "127.0.0.1:7837")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let resp2 = app
            .oneshot(
                HttpRequest::builder()
                    .method("POST")
                    .uri("/play-pause")
                    .header(header::HOST, "localhost:7837")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp2.status(), StatusCode::NO_CONTENT);
        assert!(matches!(rx.try_recv(), Ok(AppEvent::ApiCmd(ApiCommand::PlayPause))));
    }

    #[tokio::test]
    async fn rejects_origin_invalid_host_and_sec_fetch_site() {
        let (app, _rx) = test_router();

        let origin_resp = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .method("POST")
                    .uri("/play-pause")
                    .header(header::HOST, "127.0.0.1:7837")
                    .header(header::ORIGIN, "https://evil.example")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(origin_resp.status(), StatusCode::FORBIDDEN);

        let bad_host_resp = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .uri("/status")
                    .header(header::HOST, "evil.example:7837")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_host_resp.status(), StatusCode::FORBIDDEN);

        let cross_site_resp = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .uri("/status")
                    .header(header::HOST, "127.0.0.1:7837")
                    .header("sec-fetch-site", "cross-site")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cross_site_resp.status(), StatusCode::FORBIDDEN);

        let same_origin_resp = app
            .oneshot(
                HttpRequest::builder()
                    .uri("/status")
                    .header(header::HOST, "127.0.0.1:7837")
                    .header("sec-fetch-site", "same-origin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(same_origin_resp.status(), StatusCode::FORBIDDEN);
    }
}
