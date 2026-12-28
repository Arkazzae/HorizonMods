#!/usr/bin/env python3
"""Check the Studio HTTP API without starting Minecraft."""
import http.client
import io
import json
from pathlib import Path
import struct
import tempfile
import threading
import time
import unittest

import studio

IMAGE = bytes(256 * 256 * 4)


def png(fill):
    chunk = lambda name, data: struct.pack(">I", len(data)) + name + data + bytes(4)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IDAT", fill) + chunk(b"IEND", b"")


class Api(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.preview = studio.Preview(self.root)
        serving = studio.serve(0, self.preview)
        self.server = serving.__enter__()
        self.addCleanup(serving.__exit__, None, None, None)

    def call(self, method, path, body=None, **headers):
        connection = http.client.HTTPConnection("127.0.0.1", self.server.server_port, timeout=15)
        self.addCleanup(connection.close)
        if isinstance(body, (dict, list)):
            body, headers = json.dumps(body), {"Content-Type": "application/json"} | headers
        elif isinstance(body, bytes):
            headers = {"Content-Type": "application/octet-stream"} | headers
        connection.request(method, path, body, {k.replace("_", "-"): v for k, v in headers.items()})
        response = connection.getresponse()
        data = response.read()
        if response.headers.get_content_type() == "application/json" and data:
            data = json.loads(data)
        return response.status, data, response.headers

    def refused(self, status, code, *args, **headers):
        actual, data, _ = self.call(*args, **headers)
        self.assertEqual((actual, data["error"]["code"]), (status, code))
        return data["error"].get("path")

    def test_status_follows_the_game(self):
        status, data, _ = self.call("GET", "/api/v1/status")
        self.assertEqual((status, data["state"], data["frame"], data["media"]), (200, "starting", 0, []))
        self.preview.publish(b"one")
        self.call("PUT", "/api/v1/media/image2", IMAGE)
        data = self.call("GET", "/api/v1/status")[1]
        self.assertEqual((data["state"], data["frame"], data["media"]), ("ready", 1, ["image2"]))

    def test_a_frame_request_waits_for_the_next_different_frame(self):
        self.preview.publish(b"one")
        self.preview.publish(b"one")
        status, data, headers = self.call("GET", "/api/v1/frame")
        self.assertEqual((status, data, headers["ETag"]), (200, b"one", '"1"'))
        timer = threading.Timer(0.3, self.preview.publish, [b"two"])
        start = time.monotonic()
        timer.start()
        status, data, headers = self.call("GET", "/api/v1/frame?after=1")
        self.assertEqual((data, headers["ETag"]), (b"two", '"2"'))
        self.assertGreater(time.monotonic() - start, 0.25)
        self.addCleanup(setattr, studio, "POLL", studio.POLL)
        studio.POLL = 0.05
        self.assertEqual(self.call("GET", "/api/v1/frame?after=2")[0], 204)
        # A client that remembers a previous session still gets a frame.
        self.assertEqual(self.call("GET", "/api/v1/frame?after=900")[1], b"two")
        self.refused(400, "after", "GET", "/api/v1/frame?after=-1")

    def test_a_short_scene_gets_defaults_and_java_colours(self):
        item = {"id": "hello", "label": "Zażółć", "x": 10, "y": 20, "w": 100, "h": 20, "color": "#80102030"}
        self.assertEqual(self.call("PUT", "/api/v1/scene", {"items": [item]})[0], 204)
        stored = json.loads((self.root / "layout.json").read_text())
        self.assertEqual((stored["panorama"], stored["background"]), (True, -16777216))
        entry = stored["items"][0]
        self.assertEqual((entry["label"], entry["size"], entry["text"]), ("Zażółć", 1, -1))
        self.assertEqual(entry["color"], 0x80102030 - (1 << 32))

    def test_a_bad_scene_names_the_field_and_keeps_the_last_one(self):
        good = {"id": "a", "x": 0, "y": 0, "w": 100, "h": 20}
        self.call("PUT", "/api/v1/scene", {"items": [good]})
        before = (self.root / "layout.json").read_bytes()
        for path, document in [
            ("items[1].x", {"items": [good, good | {"x": 381}]}),
            ("items[0].size", {"items": [good | {"size": 5}]}),
            ("items[0].w", {"items": [good | {"w": True}]}),
            ("items[0].text", {"items": [good | {"text": "red"}]}),
            ("items[0].button", {"items": [good | {"button": 1}]}),
            ("items[0].colour", {"items": [good | {"colour": "#ffffff"}]}),
            ("items[0].art", {"items": [good | {"art": 1}]}),
            ("items[0]", {"items": ["a"]}),
            ("items", {"items": [good] * 33}),
            ("video", {"video": True}),
            ("scene", []),
        ]:
            with self.subTest(path):
                self.assertEqual(self.refused(422, "invalid-scene", "PUT", "/api/v1/scene", document), path)
        self.refused(400, "not-json", "PUT", "/api/v1/scene", "{", Content_Type="application/json")
        self.assertEqual((self.root / "layout.json").read_bytes(), before)

    def test_media_is_checked_stored_and_removed(self):
        frame = bytes(320 * 180 * 4)
        self.assertEqual(self.call("PUT", "/api/v1/media/video", frame * 2)[0], 204)
        self.assertEqual((self.root / "video").stat().st_size, len(frame) * 2)
        self.refused(422, "size", "PUT", "/api/v1/media/video", frame[:-1])
        self.refused(422, "size", "PUT", "/api/v1/media/image0", b"")
        self.refused(413, "too-large", "PUT", "/api/v1/media/image0", IMAGE + b"x")
        self.refused(415, "content-type", "PUT", "/api/v1/media/image0", IMAGE, Content_Type="image/png")
        self.refused(404, "not-found", "PUT", "/api/v1/media/image4", IMAGE)
        self.refused(404, "not-found", "PUT", "/api/v1/media/../layout.json", IMAGE)
        self.assertEqual(self.call("DELETE", "/api/v1/media/video")[0], 204)
        self.assertEqual(self.call("DELETE", "/api/v1/media/video")[0], 204)
        self.assertEqual(self.call("GET", "/api/v1/status")[1]["media"], [])

    def test_methods_and_static_files(self):
        status, _, headers = self.call("POST", "/api/v1/scene", {})
        self.assertEqual((status, headers["Allow"]), (405, "PUT"))
        self.assertEqual(self.call("DELETE", "/api/v1/frame")[2]["Allow"], "GET")
        status, page, headers = self.call("GET", "/")
        self.assertEqual((status, headers.get_content_type()), (200, "text/html"))
        self.assertIn(b"<!doctype html>", page)
        self.refused(404, "not-found", "GET", "/../README.md")
        self.refused(404, "not-found", "GET", "/api.test.cjs")

    def test_only_the_editor_and_local_scripts_are_trusted(self):
        local = "http://127.0.0.1:" + str(self.server.server_port)
        self.assertEqual(self.call("PUT", "/api/v1/scene", {}, Origin=local)[0], 204)
        self.assertEqual(self.call("PUT", "/api/v1/scene", {}, Sec_Fetch_Site="same-origin")[0], 204)
        for headers in [
            dict(Origin="https://example.com"),
            dict(Origin="null"),
            dict(Host="rebound.example:18634"),
            dict(Sec_Fetch_Site="cross-site"),
            dict(Sec_Fetch_Site="same-site"),
        ]:
            with self.subTest(headers):
                self.refused(403, "forbidden", "PUT", "/api/v1/scene", {}, **headers)
                self.refused(403, "forbidden", "GET", "/api/v1/frame", **headers)
        link = dict(Sec_Fetch_Site="cross-site", Sec_Fetch_Mode="navigate")
        self.assertEqual(self.call("GET", "/", **link)[0], 200)
        self.refused(403, "forbidden", "GET", "/api/v1/status", **link)

    def test_capture_keeps_complete_frames_after_the_game_is_ready(self):
        stream = io.BytesIO(png(b"a") + png(b"a") + png(b"b") + png(b"c")[:-6])
        studio.grab(stream, self.preview)
        self.assertEqual(self.preview.number, 0)
        (self.root / "layout.json.ready").touch()
        stream.seek(0)
        studio.grab(stream, self.preview)
        self.assertEqual((self.preview.number, self.preview.frame), (2, png(b"b")))


if __name__ == "__main__":
    unittest.main()
