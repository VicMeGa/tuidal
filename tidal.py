#!/usr/bin/env python3
"""
tidal.py — Subproceso intermediario entre Rust y Tidal via tidalapi.

Modos:
  python3 tidal.py --daemon                       (modo persistente JSON-RPC)
  python3 tidal.py auth start|poll
  python3 tidal.py search "Daft Punk"
  python3 tidal.py stream 12345 [quality]
  python3 tidal.py cover 12345
  python3 tidal.py playlists
  python3 tidal.py playlist_tracks <uuid>
  python3 tidal.py mixes
  python3 tidal.py mix_tracks <id>
  python3 tidal.py fav_tracks
  python3 tidal.py fav_albums
  python3 tidal.py lyrics <id>
  python3 tidal.py album_tracks <id>
"""

import base64
import functools
import http.server
import json
import os
import sys
import threading
from pathlib import Path
from tidalapi.user import ItemOrder, AlbumOrder, OrderDirection
import tidalapi

SESSION_FILE = Path.home() / ".config" / "tidal-tui" / "tidalapi_session.json"

QUALITY_MAP = {
    "HI_RES_LOSSLESS": tidalapi.Quality.hi_res_lossless,
    "LOSSLESS":        tidalapi.Quality.high_lossless,
    "HIGH":            tidalapi.Quality.low_320k,
}

FALLBACK_CHAIN = {
    "HI_RES_LOSSLESS": ["HI_RES_LOSSLESS", "LOSSLESS", "HIGH"],
    "LOSSLESS":        ["LOSSLESS", "HIGH"],
    "HIGH":            ["HIGH"],
}

# Ranking de la calidad real que reporta playbackinfo, para decidir si un
# eslabón cumple el nivel pedido antes de parar la cadena.
QUALITY_RANK = {
    "LOW": 0,
    "HIGH": 1,
    "LOSSLESS": 2,
    "HI_RES": 3,
    "HI_RES_LOSSLESS": 4,
}

# El MPD/DASH de HiRes se sirve por HTTP local: mpv bloquea `https` al abrir
# archivos locales (whitelist), pero no al abrir una URL de red.
MPD_DIR = Path("/tmp") / f"tuidal-dash-{os.getpid()}"
MPD_FILE = "manifest.mpd"
_mpd_server = None


def out(data):
    print(json.dumps(data, ensure_ascii=False))
    sys.stdout.flush()


def make_session(quality=None) -> tidalapi.Session:
    config = tidalapi.Config(quality=quality) if quality else tidalapi.Config()
    return tidalapi.Session(config)


def load_session(session: tidalapi.Session) -> bool:
    try:
        session.load_session_from_file(SESSION_FILE)
        return session.check_login()
    except Exception:
        return False


def save_session(session: tidalapi.Session):
    SESSION_FILE.parent.mkdir(parents=True, exist_ok=True)
    session.save_session_to_file(SESSION_FILE)


# ─── Handlers reusables (retornan dict/list, usados por CLI y daemon) ─────────


def _track_dict(t: tidalapi.Track) -> dict:
    return {
        "id":            t.id,
        "title":         t.name,
        "duration":      t.duration,
        "track_number":  getattr(t, "track_num", None),
        "artists":       [{"id": a.id, "name": a.name} for a in t.artists],
        "album":         {"id": t.album.id, "title": t.album.name},
        "audio_quality": str(getattr(t, "audio_quality", "") or ""),
        "explicit":      getattr(t, "explicit", False),
    }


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
        "coverUrl":       a.image(320) if hasattr(a, 'image') else None,
    }


def _artist_dict(a) -> dict:
    return {
        "id":   a.id,
        "name": a.name,
    }


def _playlist_image(p):
    try:
        return p.image(480)
    except Exception:
        return None


def _playlist_square_image(p):
    try:
        return p.image(480, wide_fallback=False)
    except Exception:
        return None


def _playlist_dict(p) -> dict:
    return {
        "uuid":             str(p.id),
        "title":            p.name,
        "numberOfTracks":   p.num_tracks,
        "duration":         p.duration or 0,
        "type":             str(getattr(p, 'type', 'USER')),
        "publicPlaylist":   getattr(p, 'public', False),
        "image":            _playlist_image(p),
        "squareImage":      _playlist_square_image(p),
    }


def handle_search(session, query, limit=10, offset=0):
    models = [tidalapi.Track, tidalapi.Album, tidalapi.Artist, tidalapi.Playlist]
    results = session.search(query, models, limit=limit, offset=offset)

    def _safe(key, converter):
        try:
            return [converter(x) for x in (results.get(key, []) or [])]
        except Exception:
            return []

    return {
        "tracks":    _safe("tracks", _track_dict),
        "albums":    _safe("albums", _album_dict),
        "artists":   _safe("artists", _artist_dict),
        "playlists": _safe("playlists", _playlist_dict),
    }


def _silent_server():
    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass

    return http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0),
        functools.partial(QuietHandler, directory=str(MPD_DIR)),
    )


def _mpd_url(manifest_b64):
    """Escribe el MPD (base64 -> XML) y devuelve su URL HTTP local."""
    global _mpd_server
    MPD_DIR.mkdir(exist_ok=True)
    (MPD_DIR / MPD_FILE).write_text(base64.b64decode(manifest_b64).decode("utf-8"))
    if _mpd_server is None:
        _mpd_server = _silent_server()
        threading.Thread(target=_mpd_server.serve_forever, daemon=True).start()
    port = _mpd_server.server_address[1]
    return f"http://127.0.0.1:{port}/{MPD_FILE}"


def _cleanup_mpd():
    try:
        (MPD_DIR / MPD_FILE).unlink(missing_ok=True)
        MPD_DIR.rmdir()
    except OSError:
        pass


def handle_stream(session, track_id, quality=None):
    q_str = quality or "LOSSLESS"
    chain = FALLBACK_CHAIN.get(q_str, ["LOSSLESS", "HIGH"])
    last_error = ""
    for q in chain:
        tmp_session = make_session(quality=QUALITY_MAP[q])
        if not load_session(tmp_session):
            raise Exception("No autenticado")
        try:
            track = tmp_session.track(track_id)
        except Exception as e:
            last_error = str(e)
            continue

        # 1) playbackinfo (manifest): única vía que entrega HiRes real.
        #    - BTS -> URL directa del audio
        #    - MPD -> archivo DASH local para mpv
        try:
            st = track.get_stream()
            sm = st.get_stream_manifest()
            url = None
            if sm.is_encrypted:
                last_error = "manifest cifrado"
            elif sm.is_bts and sm.urls:
                url = sm.urls[0]
            elif sm.is_mpd:
                url = _mpd_url(sm.manifest)
            real_quality = getattr(st, "audio_quality", None) or q
            meets = (
                QUALITY_RANK.get(real_quality, 0) >= QUALITY_RANK.get(q, 0)
                or q == chain[-1]
            )
            if url and meets:
                is_flac = "flac" in str(sm.get_codecs() or "").lower()
                return {
                    "url":         url,
                    "codec":       "flac" if is_flac else "aac",
                    "bit_depth":   st.bit_depth or (24 if q == "HI_RES_LOSSLESS" else 16),
                    "sample_rate": st.sample_rate or (96000 if q == "HI_RES_LOSSLESS" else 44100),
                    "mime_type":   "audio/flac" if is_flac else "audio/aac",
                    "quality":     real_quality,
                }
            if url:
                # playbackinfo sano pero por debajo del nivel pedido: probar
                # el siguiente eslabón (no caer al endpoint legacy del tier).
                continue
        except Exception as e:
            last_error = str(e)

        # 2) Fallback legacy (urlpostpaywall): no entrega HiRes ni metadatos
        #    reales -> se etiqueta con los valores del nivel pedido.
        try:
            url = track.get_url()
            if url:
                is_flac = q in ("HI_RES_LOSSLESS", "LOSSLESS")
                return {
                    "url":         url,
                    "codec":       "flac" if is_flac else "aac",
                    "bit_depth":   24 if q == "HI_RES_LOSSLESS" else 16,
                    "sample_rate": 96000 if q == "HI_RES_LOSSLESS" else 44100,
                    "mime_type":   "audio/flac" if is_flac else "audio/aac",
                    "quality":     q,
                }
        except Exception as e:
            last_error = str(e)

    raise Exception(f"No se pudo obtener stream en ninguna calidad: {last_error}")


def handle_cover(session, track_id):
    track = session.track(track_id)
    url = track.album.image(320)
    return {"url": url, "title": track.name, "artist": track.artist.name, "album": track.album.name}


def handle_lyrics(session, track_id):
    track = session.track(track_id)
    lyrics = track.lyrics()
    return {"trackId": track_id, "lyrics": lyrics.text, "subtitles": lyrics.subtitles}


def handle_playlists(session):
    playlists = session.user.playlists()
    return [_playlist_dict(p) for p in playlists]


def handle_playlist_tracks(session, uuid):
    playlist = session.playlist(uuid)
    tracks = playlist.tracks()
    return [_track_dict(t) for t in tracks]


def handle_mixes(session):
    mixes = session.mixes()
    result = []
    for m in mixes:
        result.append({
            "id":       str(m.id),
            "title":    m.title,
            "subTitle": getattr(m, 'sub_title', None),
        })
    return result


def handle_mix_tracks(session, mix_id):
    mix = session.mix(mix_id)
    items = mix.items()
    tracks = [t for t in items if isinstance(t, tidalapi.Track)]
    return [_track_dict(t) for t in tracks]


def handle_favorite_tracks(session):
    favorites = tidalapi.Favorites(session, session.user.id)
    tracks = favorites.tracks(
        limit=500,
        order=ItemOrder.Date,
        order_direction=OrderDirection.Descending,
    )
    return [_track_dict(t) for t in tracks]


def handle_favorite_albums(session):
    favorites = tidalapi.Favorites(session, session.user.id)
    albums = favorites.albums(
        limit=400,
        order=AlbumOrder.DateAdded,
        order_direction=OrderDirection.Descending,
    )
    return [_album_dict(a) for a in albums]


def handle_album_tracks(session, album_id):
    album = session.album(album_id)
    tracks = album.tracks()
    return [_track_dict(t) for t in tracks]


# ─── Daemon mode (JSON-RPC persistente sobre stdin/stdout) ──────────────────


HANDLERS = {
    "search":         handle_search,
    "stream":         handle_stream,
    "cover":          handle_cover,
    "lyrics":         handle_lyrics,
    "playlists":      handle_playlists,
    "playlist_tracks": handle_playlist_tracks,
    "mixes":          handle_mixes,
    "mix_tracks":     handle_mix_tracks,
    "fav_tracks":     handle_favorite_tracks,
    "fav_albums":     handle_favorite_albums,
    "album_tracks":   handle_album_tracks,
}


def run_daemon():
    quality = "LOSSLESS"
    session = make_session()
    load_session(session)
    auth_in_progress = False
    _cleanup_mpd()  # limpiar manifiesto stale de un crash previo

    # shortcut: una petición a la vez; una llamada lenta (p. ej. stream con
    # fallback de calidad) retrasa las demás. Hilos + lock de sesión si duele.
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue

        try:
            req = json.loads(line)
        except json.JSONDecodeError:
            continue

        req_id = req.get("id", 0)
        method = req.get("method")
        params = req.get("params", {})

        if method == "shutdown":
            out({"id": req_id, "result": {"ok": True}})
            _cleanup_mpd()
            break

        try:
            if method == "auth_start":
                link_login, future = session.login_oauth()
                url = str(link_login.verification_uri_complete)
                code = str(link_login.user_code)

                def wait_and_save():
                    try:
                        future.result()
                        save_session(session)
                    except Exception:
                        pass

                t = threading.Thread(target=wait_and_save, daemon=True)
                t.start()
                out({"id": req_id, "result": {"url": url, "code": code, "device_code": "pending"}})

            elif method == "auth_poll":
                authed = session.check_login()
                out({"id": req_id, "result": {"authenticated": authed}})

            elif method == "set_quality":
                quality = params["quality"]
                out({"id": req_id, "result": {"ok": True}})

            elif method in HANDLERS:
                if not session.check_login():
                    out({"id": req_id, "error": "No autenticado"})
                    continue
                handler = HANDLERS[method]
                if method == "stream" and "quality" not in params:
                    params["quality"] = quality
                result = handler(session, **params)
                out({"id": req_id, "result": result})

            else:
                out({"id": req_id, "error": f"Metodo desconocido: {method}"})

        except Exception as e:
            out({"id": req_id, "error": str(e)})


# ─── Comandos CLI (legacy) ──────────────────────────────────────────────────


def cli_auth_start():
    session = make_session()
    link_login, future = session.login_oauth()
    url = str(link_login.verification_uri_complete)
    code = str(link_login.user_code)
    out({"url": url, "code": code})
    try:
        future.result()
        save_session(session)
        out({"authenticated": True})
    except Exception as e:
        out({"authenticated": False, "error": str(e)})


def cli_auth_poll():
    session = make_session()
    authed = load_session(session)
    out({"authenticated": authed})


def cli_search(query, limit=20):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_search(session, query, limit))
    except Exception as e:
        out({"error": str(e)})


def cli_stream(track_id, quality="LOSSLESS"):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_stream(session, track_id, quality))
    except Exception as e:
        out({"error": str(e)})


def cli_cover(track_id):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_cover(session, track_id))
    except Exception as e:
        out({"error": str(e)})


def cli_playlists():
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_playlists(session))
    except Exception as e:
        out({"error": str(e)})


def cli_playlist_tracks(uuid):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_playlist_tracks(session, uuid))
    except Exception as e:
        out({"error": str(e)})


def cli_mixes():
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_mixes(session))
    except Exception as e:
        out({"error": str(e)})


def cli_mix_tracks(mix_id):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_mix_tracks(session, mix_id))
    except Exception as e:
        out({"error": str(e)})


def cli_favorite_tracks():
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_favorite_tracks(session))
    except Exception as e:
        out({"error": str(e)})


def cli_favorite_albums():
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_favorite_albums(session))
    except Exception as e:
        out({"error": str(e)})


def cli_lyrics(track_id):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_lyrics(session, track_id))
    except Exception as e:
        out({"error": str(e)})


def cli_album_tracks(album_id):
    session = make_session()
    if not load_session(session):
        out({"error": "No autenticado"})
        return
    try:
        out(handle_album_tracks(session, album_id))
    except Exception as e:
        out({"error": str(e)})


# ─── Entry point ────────────────────────────────────────────────────────────

if __name__ == "__main__":
    if "--daemon" in sys.argv:
        run_daemon()
        sys.exit(0)

    args = sys.argv[1:]

    if not args:
        out({"error": "Uso: tidal.py <auth start|auth poll|search ...>"})
        sys.exit(1)

    match args:
        case ["auth", "start"]:
            cli_auth_start()
        case ["auth", "poll"]:
            cli_auth_poll()
        case ["search", query]:
            cli_search(query)
        case ["search", query, limit]:
            cli_search(query, int(limit))
        case ["stream", track_id]:
            cli_stream(int(track_id))
        case ["stream", track_id, quality]:
            cli_stream(int(track_id), quality)
        case ["cover", track_id]:
            cli_cover(int(track_id))
        case ["playlists"]:
            cli_playlists()
        case ["playlist_tracks", uuid]:
            cli_playlist_tracks(uuid)
        case ["mixes"]:
            cli_mixes()
        case ["mix_tracks", mix_id]:
            cli_mix_tracks(mix_id)
        case ["fav_tracks"]:
            cli_favorite_tracks()
        case ["fav_albums"]:
            cli_favorite_albums()
        case ["lyrics", track_id]:
            cli_lyrics(int(track_id))
        case ["album_tracks", album_id]:
            cli_album_tracks(int(album_id))
        case _:
            out({"error": f"Comando desconocido: {args}"})
            sys.exit(1)
