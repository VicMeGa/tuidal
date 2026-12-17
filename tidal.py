#!/usr/bin/env python3
"""
tidal.py — Subproceso intermediario entre Rust y Tidal via tidalapi.

Uso:
  python3 tidal.py auth start
  python3 tidal.py auth poll
  python3 tidal.py search "Daft Punk"
  python3 tidal.py stream 12345
  python3 tidal.py stream 12345 HI_RES_LOSSLESS
"""

import json
import os
import sys
import threading
from pathlib import Path
from tidalapi.mix import MixType
from tidalapi.user import ItemOrder, AlbumOrder, OrderDirection
import tidalapi

SESSION_FILE = Path.home() / ".config" / "tidal-tui" / "tidalapi_session.json"
POLL_FILE    = Path.home() / ".config" / "tidal-tui" / "oauth_pending.json"

def out(data):
    # Use ensure_ascii=True (default) so that non-ASCII characters are escaped as \uXXXX.
    # This is much safer for IPC as it avoids encoding mismatches.
    print(json.dumps(data))
    sys.stdout.flush()

def err(msg: str):
    print(msg, file=sys.stderr)
    out({"error": msg})

def make_session(quality=None) -> tidalapi.Session:
    config = tidalapi.Config(quality=quality) if quality else tidalapi.Config()
    return tidalapi.Session(config)

def _chmod_private(path: Path):
    try:
        os.chmod(path, 0o600)
    except OSError:
        pass

def _read_saved_access_token():
    try:
        data = json.loads(SESSION_FILE.read_text())
        tok = data.get("access_token")
        if isinstance(tok, dict):
            return tok.get("data")
        return tok
    except Exception:
        return None

def load_session(session: tidalapi.Session) -> bool:
    if not SESSION_FILE.exists():
        return False
    _chmod_private(SESSION_FILE)
    prev_saved = _read_saved_access_token()
    try:
        ok = bool(session.load_session_from_file(SESSION_FILE))
    except Exception:
        return False
    if ok and prev_saved and getattr(session, "access_token", None) not in (None, prev_saved):
        save_session(session)
    return ok

def _maybe_resave_session(session: tidalapi.Session, prev_token):
    cur_token = getattr(session, "access_token", None)
    if cur_token and prev_token is not None and cur_token != prev_token:
        save_session(session)

def save_session(session: tidalapi.Session):
    SESSION_FILE.parent.mkdir(parents=True, exist_ok=True)
    session.save_session_to_file(SESSION_FILE)
    _chmod_private(SESSION_FILE)

# ─── Comandos ─────────────────────────────────────────────────────────────────

def cmd_auth_start():
    session = make_session()
    POLL_FILE.parent.mkdir(parents=True, exist_ok=True)

    # login_oauth() → (LinkLogin, Future)
    link_login, future = session.login_oauth()

    url  = str(link_login.verification_uri_complete)
    code = str(link_login.user_code)

    # Marcar como pendiente
    POLL_FILE.write_text(json.dumps({"done": False}))
    _chmod_private(POLL_FILE)

    # Imprimir URL para que Rust la muestre
    out({"url": url, "code": code})

    # Esperar en hilo a que el usuario autorice
    def wait_auth():
        try:
            future.result()  # bloquea hasta autorización
            save_session(session)
            POLL_FILE.write_text(json.dumps({"done": True}))
            _chmod_private(POLL_FILE)
        except Exception as e:
            POLL_FILE.write_text(json.dumps({"done": False, "error": str(e)}))
            _chmod_private(POLL_FILE)

    t = threading.Thread(target=wait_auth, daemon=False)
    t.start()
    t.join()  # el proceso espera hasta que el usuario autorice

def cmd_auth_cancel():
    POLL_FILE.unlink(missing_ok=True)
    out({"cancelled": True})

def cmd_auth_poll():
    session = make_session()

    if load_session(session):
        out({"authenticated": True})
        return

    if not POLL_FILE.exists():
        out({"authenticated": False, "pending": False})
        return

    try:
        state = json.loads(POLL_FILE.read_text())
        if state.get("done"):
            POLL_FILE.unlink(missing_ok=True)
            out({"authenticated": True})
        else:
            out({"authenticated": False, "pending": True, "error": state.get("error", "")})
    except Exception as e:
        out({"authenticated": False, "error": str(e)})

def cmd_search(query: str, limit: int = 20):
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return

    prev_token = getattr(session, "access_token", None)
    try:
        results = session.search(query, [tidalapi.Track], limit=limit)
        _maybe_resave_session(session, prev_token)
        tracks  = results.get("tracks", []) or []
        out([_track_dict(t) for t in tracks[:limit]])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def _normalize_codec(raw_codec, served_quality: str) -> str:
    s = str(raw_codec or "").lower()
    if "mp4a" in s or "aac" in s:
        return "aac"
    if "flac" in s:
        return "flac"
    return "flac" if served_quality in ("HI_RES_LOSSLESS", "LOSSLESS") else "aac"

def cmd_stream(track_id: int, quality_str: str = "LOSSLESS"):
    quality_map = {
        "HI_RES_LOSSLESS": tidalapi.Quality.hi_res_lossless,
        "LOSSLESS":        tidalapi.Quality.high_lossless,
        "HIGH":            tidalapi.Quality.low_320k,
    }

    fallback_chain = {
        "HI_RES_LOSSLESS": ["HI_RES_LOSSLESS", "LOSSLESS", "HIGH"],
        "LOSSLESS":        ["LOSSLESS", "HIGH"],
        "HIGH":            ["HIGH"],
    }

    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)

    try:
        track = session.track(track_id)
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))
        return

    try:
        cover_url = track.album.image(640)
    except Exception:
        cover_url = None

    last_error = ""
    for q_str in fallback_chain.get(quality_str, ["LOSSLESS", "HIGH"]):
        session.audio_quality = quality_map[q_str]
        try:
            stream = track.get_stream()
            served_quality = str(getattr(stream, "audio_quality", None) or q_str)
            if getattr(stream, "is_bts", False):
                manifest = stream.get_stream_manifest()
                urls = manifest.get_urls()
                play_url = urls[0]
                raw_codec = manifest.get_codecs()
            else:
                play_url = track.get_url()
                raw_codec = "flac" if served_quality in ("HI_RES_LOSSLESS", "LOSSLESS") else "aac"

            codec = _normalize_codec(raw_codec, served_quality)
            bit_depth = None if codec == "aac" else getattr(stream, "bit_depth", None)
            sample_rate = getattr(stream, "sample_rate", None) or 44100
            _maybe_resave_session(session, prev_token)
            out({
                "url":         play_url,
                "codec":       codec,
                "bit_depth":   bit_depth,
                "sample_rate": sample_rate,
                "mime_type":   "audio/flac" if codec == "flac" else "audio/aac",
                "quality":     served_quality,
                "cover_url":   cover_url,
            })
            return
        except Exception as e:
            last_error = str(e)
            continue

    _maybe_resave_session(session, prev_token)
    err(f"No se pudo obtener stream en ninguna calidad: {last_error}")

# ─── Helpers ──────────────────────────────────────────────────────────────────

def _thumbnail(album):
    try:
        return album.image(320)
    except Exception:
        # Missing artwork should not prevent browsing the rest of a collection.
        return None


def _track_dict(t: tidalapi.Track) -> dict:
    return {
        "id":            t.id,
        "title":         t.name,
        "duration":      t.duration,
        "track_number":  getattr(t, "track_num", None),
        "artists":       [{"id": a.id, "name": a.name} for a in t.artists],
        "album":         {"id": t.album.id, "title": t.album.name, "cover_url": _thumbnail(t.album)},
        "audio_quality": str(getattr(t, "audio_quality", "") or ""),
        "explicit":      getattr(t, "explicit", False),
    }

# ─── Charge album cover ───────────────────────────────────────────────────────
def cmd_cover(track_id: int):
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        track = session.track(track_id)
        url   = track.album.image(640)
        _maybe_resave_session(session, prev_token)
        out({"url": url, "title": track.name, "artist": track.artist.name, "album": track.album.name})
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))
        
def cmd_playlists():
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        playlists = session.user.playlists()
        result = []
        for p in playlists:
            result.append({
                "uuid":             str(p.id),
                "title":            p.name,
                "numberOfTracks":   p.num_tracks,
                "duration":         p.duration or 0,
                "type":             str(getattr(p, 'type', 'USER')),
                "publicPlaylist":   getattr(p, 'public', False),
            })
        _maybe_resave_session(session, prev_token)
        out(result)
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_playlist_tracks(uuid: str):
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        playlist = session.playlist(uuid)
        tracks   = playlist.tracks()
        _maybe_resave_session(session, prev_token)
        out([_track_dict(t) for t in tracks])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_mixes():
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        mixes  = session.mixes()
        result = []
        for m in mixes:
            result.append({
                "id":       str(m.id),
                "title":    m.title,
                "subTitle": getattr(m, 'sub_title', None),
            })
        _maybe_resave_session(session, prev_token)
        out(result)
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_mix_tracks(mix_id: str):
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        mix    = session.mix(mix_id)
        items  = mix.items()
        # mix.items() devuelve objetos Track directamente
        tracks = [t for t in items if isinstance(t, tidalapi.Track)]
        _maybe_resave_session(session, prev_token)
        out([_track_dict(t) for t in tracks])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_new_releases():
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        mixes = session.mixes()
        target_mix = next(
            (m for m in mixes if getattr(m, "mix_type", None) == MixType.new_release),
            None,
        )
        if not target_mix:
            for m in mixes:
                title = (getattr(m, "title", None) or "").lower()
                if "new" in title and "release" in title:
                    target_mix = m
                    break
        if not target_mix and mixes:
            target_mix = next(iter(mixes), None)
            
        if not target_mix:
            _maybe_resave_session(session, prev_token)
            out([])
            return
            
        items = target_mix.items()
        tracks = [t for t in items if isinstance(t, tidalapi.Track)]
        _maybe_resave_session(session, prev_token)
        out([_track_dict(t) for t in tracks])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

# ─── modelos álbum para colección ──────────────────────────────────

def _album_dict(a) -> dict:
    artists = []
    if hasattr(a, 'artists') and a.artists:
        artists = [{"id": art.id, "name": art.name} for art in a.artists]
    elif hasattr(a, 'artist') and a.artist:
        artists = [{"id": a.artist.id, "name": a.artist.name}]
    return {
        "id":             a.id,
        "title":          a.name,
        "numberOfTracks": getattr(a, 'num_tracks', 0) or 0,
        "duration":       getattr(a, 'duration', 0) or 0,
        "artists":        artists,
        "coverUrl":       _thumbnail(a),
    }

def cmd_favorite_tracks():
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        favorites = tidalapi.Favorites(session, session.user.id)
        tracks    = favorites.tracks(
            limit=500,
            order=ItemOrder.Date,
            order_direction=OrderDirection.Descending,
        )
        _maybe_resave_session(session, prev_token)
        out([_track_dict(t) for t in tracks])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_favorite_albums():
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        favorites = tidalapi.Favorites(session, session.user.id)
        albums    = favorites.albums(
            limit=400,
            order=AlbumOrder.DateAdded,
            order_direction=OrderDirection.Descending,
        )
        _maybe_resave_session(session, prev_token)
        out([_album_dict(a) for a in albums])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_album_tracks(album_id: int):
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        album  = session.album(album_id)
        tracks = album.tracks()
        _maybe_resave_session(session, prev_token)
        out([_track_dict(t) for t in tracks])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

def cmd_track_radio(track_id: int):
    session = make_session()
    if not load_session(session):
        err("No autenticado")
        return
    prev_token = getattr(session, "access_token", None)
    try:
        track = session.track(track_id)
        tracks = track.get_track_radio()
        _maybe_resave_session(session, prev_token)
        out([_track_dict(t) for t in tracks])
    except Exception as e:
        _maybe_resave_session(session, prev_token)
        err(str(e))

# ─── Entry point ──────────────────────────────────────────────────────────────

if __name__ == "__main__":
    args = sys.argv[1:]

    if not args:
        err("Uso: tidal.py <auth start|auth poll|auth cancel|search <query>|stream <id> [quality]|radio <id>>")
        sys.exit(1)

    match args:
        case ["auth", "start"]:
            cmd_auth_start()
        case ["auth", "poll"]:
            cmd_auth_poll()
        case ["auth", "cancel"]:
            cmd_auth_cancel()
        case ["search", query]:
            cmd_search(query)
        case ["search", query, limit]:
            cmd_search(query, int(limit))
        case ["stream", track_id]:
            cmd_stream(int(track_id))
        case ["stream", track_id, quality]:
            cmd_stream(int(track_id), quality)
        case ["radio", track_id]:
            cmd_track_radio(int(track_id))
        case ["cover", track_id]:
            cmd_cover(int(track_id))
        case ["playlists"]:
            cmd_playlists()
        case ["playlist_tracks", uuid]:
            cmd_playlist_tracks(uuid)
        case ["mixes"]:
            cmd_mixes()
        case ["mix_tracks", mix_id]:
            cmd_mix_tracks(mix_id)
        case ["new_releases"]:
            cmd_new_releases()
        case ["fav_tracks"]:
            cmd_favorite_tracks()
        case ["fav_albums"]:
            cmd_favorite_albums()
        case ["album_tracks", album_id]:
            cmd_album_tracks(int(album_id))
        case _:
            err(f"Comando desconocido: {args}")
            sys.exit(1)
