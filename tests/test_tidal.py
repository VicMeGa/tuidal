import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

REPO_ROOT = Path(__file__).resolve().parent.parent
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

import tidal  # noqa: E402
from tidalapi.mix import MixType  # noqa: E402


class TestTidalBridge(unittest.TestCase):
    def test_track_thumbnails_are_optional(self):
        track = MagicMock()
        track.album.image.return_value = "https://img.example/320.jpg"
        self.assertEqual(tidal._track_dict(track)["album"]["cover_url"], "https://img.example/320.jpg")
        track.album.image.assert_called_once_with(320)
        track.album.image.side_effect = ValueError("unavailable")
        self.assertIsNone(tidal._track_dict(track)["album"]["cover_url"])
        self.assertIsNone(tidal._album_dict(track.album)["coverUrl"])

    def _capture_out(self, fn, *args, **kwargs):
        buf = io.StringIO()
        with patch("sys.stdout", buf):
            fn(*args, **kwargs)
        return json.loads(buf.getvalue().strip())

    def test_load_session_skips_check_login_and_resaves_if_refreshed(self):
        with tempfile.TemporaryDirectory() as tmp:
            sess_file = Path(tmp) / "tidalapi_session.json"
            sess_file.write_text(json.dumps({"access_token": {"data": "old_tok"}}))

            session = MagicMock()
            session.access_token = "old_tok"

            def fake_load(path):
                session.access_token = "new_tok"
                return True

            session.load_session_from_file.side_effect = fake_load

            with patch.object(tidal, "SESSION_FILE", sess_file):
                ok = tidal.load_session(session)

            self.assertTrue(ok)
            session.check_login.assert_not_called()
            session.save_session_to_file.assert_called_once_with(sess_file)

    def test_maybe_resave_session_only_on_change(self):
        session = MagicMock()
        session.access_token = "tok1"
        with patch.object(tidal, "save_session") as save_mock:
            tidal._maybe_resave_session(session, "tok1")
            save_mock.assert_not_called()

            session.access_token = "tok2"
            tidal._maybe_resave_session(session, "tok1")
            save_mock.assert_called_once_with(session)

    def test_cmd_stream_bts_flac_with_cover_and_single_session(self):
        session = MagicMock()
        session.access_token = "tok"
        track = MagicMock()
        track.album.image.return_value = "https://img.example/640.jpg"
        manifest = MagicMock()
        manifest.get_urls.return_value = ["https://stream.example/track.flac"]
        manifest.get_codecs.return_value = "FLAC"
        stream = MagicMock()
        stream.is_bts = True
        stream.audio_quality = "LOSSLESS"
        stream.bit_depth = 16
        stream.sample_rate = 44100
        stream.get_stream_manifest.return_value = manifest
        track.get_stream.return_value = stream
        session.track.return_value = track

        with patch.object(tidal, "make_session", return_value=session) as mk, \
             patch.object(tidal, "load_session", return_value=True):
            res = self._capture_out(tidal.cmd_stream, 42, "LOSSLESS")

        mk.assert_called_once()
        self.assertEqual(res["url"], "https://stream.example/track.flac")
        self.assertEqual(res["codec"], "flac")
        self.assertEqual(res["bit_depth"], 16)
        self.assertEqual(res["sample_rate"], 44100)
        self.assertEqual(res["quality"], "LOSSLESS")
        self.assertEqual(res["cover_url"], "https://img.example/640.jpg")

    def test_cmd_stream_non_bts_uses_get_url_and_reports_downgrade(self):
        session = MagicMock()
        session.access_token = "tok"
        track = MagicMock()
        track.album.image.return_value = None
        track.get_url.return_value = "https://stream.example/direct.flac"
        stream = MagicMock()
        stream.is_bts = False
        stream.audio_quality = "LOSSLESS"
        stream.bit_depth = 16
        stream.sample_rate = 44100
        track.get_stream.return_value = stream
        session.track.return_value = track

        with patch.object(tidal, "make_session", return_value=session), \
             patch.object(tidal, "load_session", return_value=True):
            res = self._capture_out(tidal.cmd_stream, 99, "HI_RES_LOSSLESS")

        track.get_url.assert_called_once()
        self.assertEqual(res["url"], "https://stream.example/direct.flac")
        self.assertEqual(res["quality"], "LOSSLESS")
        self.assertEqual(res["bit_depth"], 16)

    def test_cmd_stream_aac_clears_default_bit_depth(self):
        session = MagicMock()
        session.access_token = "tok"
        track = MagicMock()
        track.album.image.side_effect = RuntimeError("no image")
        manifest = MagicMock()
        manifest.get_urls.return_value = ["https://stream.example/aac.m4a"]
        manifest.get_codecs.return_value = "MP4A"
        stream = MagicMock()
        stream.is_bts = True
        stream.audio_quality = "HIGH"
        stream.bit_depth = 16  # tidalapi Stream.parse default
        stream.sample_rate = 44100
        stream.get_stream_manifest.return_value = manifest
        track.get_stream.return_value = stream
        session.track.return_value = track

        with patch.object(tidal, "make_session", return_value=session), \
             patch.object(tidal, "load_session", return_value=True):
            res = self._capture_out(tidal.cmd_stream, 7, "HIGH")

        self.assertEqual(res["codec"], "aac")
        self.assertIsNone(res["bit_depth"])
        self.assertIsNone(res["cover_url"])
        self.assertEqual(res["quality"], "HIGH")

    def test_cmd_new_releases_prefers_mix_type_enum(self):
        session = MagicMock()
        session.access_token = "tok"
        mix_daily = MagicMock()
        mix_daily.title = "Mezcla diaria 1"
        mix_daily.mix_type = MixType.daily

        mix_new = MagicMock()
        mix_new.title = "Noutăți muzicale"  # localized non-English title
        mix_new.mix_type = MixType.new_release
        mix_new.items.return_value = []

        session.mixes.return_value = [mix_daily, mix_new]

        with patch.object(tidal, "make_session", return_value=session), \
             patch.object(tidal, "load_session", return_value=True):
            res = self._capture_out(tidal.cmd_new_releases)

        self.assertEqual(res, [])
        mix_new.items.assert_called_once()
        mix_daily.items.assert_not_called()

    def test_cmd_auth_cancel_removes_poll_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            poll = Path(tmp) / "oauth_pending.json"
            poll.write_text('{"done": false}')
            with patch.object(tidal, "POLL_FILE", poll):
                res = self._capture_out(tidal.cmd_auth_cancel)
            self.assertEqual(res, {"cancelled": True})
            self.assertFalse(poll.exists())


if __name__ == "__main__":
    unittest.main()
