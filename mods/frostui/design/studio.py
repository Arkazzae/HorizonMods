#!/usr/bin/env python3
"""Local Frost UI editor and isolated Minecraft Java 26.3 title preview (Linux)."""
import argparse
import contextlib
import json
import mimetypes
import os
from pathlib import Path
import re
import secrets
import shutil
import signal
import subprocess as sp
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs

DESIGN = Path(__file__).resolve().parent
PROJECT = DESIGN.parents[2]
WEB = PROJECT / "web"
PRISM = Path.home() / ".local/share/PrismLauncher"
GAME = "26.3"
WIDTH, HEIGHT = 1440, 810
IDLE = 30 * 60
# How long a request for the next frame waits before it returns 204.
POLL = 10
API = "/api/v1"
# Raw RGBA. Bytes in one frame and the largest number of frames.
MEDIA = {f"image{i}": (256 * 256 * 4, 1) for i in range(4)} | {"video": (320 * 180 * 4, 72)}
STATIC = ("index.html", "style.css", "font.css", "range.png", "api.js", "defaults.js", "media.js",
          "pack.js", "minecraft.js", "snow.js", "studio.js", "glyphs.js", "stage.js", "editor.js")


def classpath():
    """Only the vanilla client and libraries named by Prism's local manifests."""
    jars = []
    for name in ("net.minecraft/26.3", "org.lwjgl3/3.4.3"):
        metadata = json.loads((PRISM / "meta" / (name + ".json")).read_bytes())
        for lib in metadata["libraries"]:
            if "rules" in lib and not any(
                rule["action"] == "allow" and rule.get("os", {}).get("name", "linux") == "linux"
                for rule in lib["rules"]
            ):
                continue
            group, artifact, version, *classifier = lib["name"].split(":")
            file = "-".join([artifact, version, *classifier]) + ".jar"
            jars.append(PRISM / "libraries" / group.replace(".", "/") / artifact / version / file)
    jars.append(PRISM / "libraries/com/mojang/minecraft/26.3/minecraft-26.3-client.jar")
    for path in [*jars, PRISM / "assets/indexes/34.json"]:
        if not path.is_file():
            raise SystemExit(f"Missing PrismLauncher 26.3 file: {path}")
    return os.pathsep.join(map(str, jars))


@contextlib.contextmanager
def child(args, **options):
    with sp.Popen(args, stdin=sp.DEVNULL, start_new_session=True, **options) as proc:
        try:
            yield proc
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except sp.TimeoutExpired:
                proc.kill()


def game_args(root, display, cp, java):
    # Deny network access in the kernel. Expose just this X socket, vanilla
    # dependencies and a disposable game folder, never any Prism profiles.
    socket = f"/tmp/.X11-unix/X{display}"
    return [
        "bwrap", "--unshare-net", "--unshare-pid", "--die-with-parent",
        "--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc",
        "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib",
        "--symlink", "usr/lib64", "/lib64", "--proc", "/proc", "--dev", "/dev",
        "--tmpfs", "/tmp", "--ro-bind", socket, socket,
        "--ro-bind", PRISM / "assets", PRISM / "assets",
        "--ro-bind", PRISM / "libraries", PRISM / "libraries",
        "--bind", root, root, "--chdir", root,
        "--", java, "-Xmx1500m", "-XX:ActiveProcessorCount=6", f"-Duser.home={root}",
        "--enable-native-access=ALL-UNNAMED", "-cp", f"{root}:{cp}", "FrostPreview",
        "--username", "FrostPreview", "--accessToken", "0", "--version", "26.3",
        "--gameDir", root, "--assetsDir", PRISM / "assets", "--assetIndex", "34",
        "--versionType", "release", "--width", "1440", "--height", "810",
    ]


def window(game, env):
    for _ in range(300):
        if game.poll() is not None:
            break
        found = sp.run(["xdotool", "search", "--onlyvisible", "--class", "com.mojang.minecraft"],
                       env=env, capture_output=True, text=True)
        if found.returncode == 0 and found.stdout.strip():
            wid = found.stdout.splitlines()[-1]
            sp.run(["xdotool", "windowmove", wid, "0", "0", "windowsize", wid, "1440", "810",
                    "windowfocus", wid, "mousemove", "0", "0"], env=env, check=True)
            return wid
        time.sleep(0.2)
    raise RuntimeError("The Minecraft preview window did not open")


class Problem(Exception):
    """A refused request, sent as {"error": {"code", "message", "path"}}."""

    def __init__(self, status, code, message, path=None):
        super().__init__(message)
        self.status = status
        self.body = {"code": code, "message": message} | ({"path": path} if path else {})


def invalid(path, message):
    return Problem(422, "invalid-scene", f"{path} {message}", path)


def color(value, path):
    """Convert #RRGGBB or #AARRGGBB to the signed ARGB integer Java expects."""
    if not isinstance(value, str) or not re.fullmatch(r"#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8})", value):
        raise invalid(path, "must be #RRGGBB or #AARRGGBB")
    argb = int(value[1:].rjust(8, "f"), 16)
    return argb - (1 << 32) if argb >> 31 else argb


def number(value, path, low, high, kind=int):
    if isinstance(value, bool) or not isinstance(value, (int, float) if kind is float else int):
        raise invalid(path, "must be a number" if kind is float else "must be an integer")
    if not low <= value <= high:
        raise invalid(path, f"must be between {low} and {high}, not {value}")
    return value


def fields(source, defaults, path):
    """Apply defaults, and refuse unknown keys and values of another type."""
    if not isinstance(source, dict):
        raise invalid(path or "scene", "must be an object")
    prefix = path + "." if path else ""
    for key, value in source.items():
        if key not in defaults:
            raise invalid(prefix + key, "is not a known field")
        kind = type(defaults[key])
        if kind in (bool, str, list) and not isinstance(value, kind):
            raise invalid(prefix + key, f"must be a {dict(bool='boolean', str='string', list='list')[kind.__name__]}")
    return defaults | source


def scene(document, media):
    """Check a scene and return what FrostPreview.java reads."""
    result = fields(document, dict(panorama=True, landscape=False, video=False,
                                   background="#000000", items=[]), "")
    result["background"] = color(result["background"], "background")
    if result["video"] and "video" not in media:
        raise invalid("video", "needs PUT /api/v1/media/video first")
    if len(result["items"]) > 32:
        raise invalid("items", "can hold up to 32 entries")
    items = []
    for index, source in enumerate(result["items"]):
        path = f"items[{index}]"
        item = fields(source, dict(id="", label="", x=0, y=0, w=0, h=0, size=1, art=0, text="#ffffff",
                                   color="#00000000", button=False, hover=False, logo=False,
                                   splash=False, random=False, motion=False), path)
        if not 1 <= len(item["id"]) <= 40:
            raise invalid(path + ".id", "must have 1 to 40 characters")
        if len(item["label"]) > 256:
            raise invalid(path + ".label", "must have up to 256 characters")
        number(item["w"], path + ".w", 8, 480)
        number(item["h"], path + ".h", 8, 270)
        number(item["x"], path + ".x", 0, 480 - item["w"])
        number(item["y"], path + ".y", 0, 270 - item["h"])
        number(item["size"], path + ".size", 0.5, 4, float)
        number(item["art"], path + ".art", 0, 4)
        if item["art"] and f"image{item['art'] - 1}" not in media:
            raise invalid(path + ".art", f"needs PUT /api/v1/media/image{item['art'] - 1} first")
        for key in ("text", "color"):
            item[key] = color(item[key], f"{path}.{key}")
        items.append(item)
    return result | {"items": items}


class Preview:
    """State shared by the capture thread and the request handlers."""

    def __init__(self, root):
        self.root = root
        self.layout = root / "layout.json"
        self.idle = root / "layout.idle"
        self.state = "starting"
        self.frame, self.number = b"", 0
        self.changed = threading.Condition()
        self.writing = threading.Lock()
        self.last, self.waiting = time.monotonic(), 0

    def touch(self):
        self.last = time.monotonic()
        self.idle.unlink(missing_ok=True)

    def active(self):
        return self.waiting > 0 or time.monotonic() - self.last < 6

    def publish(self, frame):
        with self.changed:
            if frame != self.frame:
                self.frame, self.state = frame, "ready"
                self.number += 1
                self.changed.notify_all()

    def next_frame(self, after):
        """The current frame, or None when `after` is still current after a while."""
        with self.changed:
            self.waiting += 1
            try:
                fresh = self.changed.wait_for(lambda: self.frame and self.number != after, POLL)
                return (self.frame, self.number) if fresh else None
            finally:
                self.waiting -= 1
                self.last = time.monotonic()

    def media(self):
        return [name for name in MEDIA if (self.root / name).is_file()]

    def store(self, name, body):
        # Java polls these files, so it must never see half of one.
        with tempfile.NamedTemporaryFile(dir=self.root, delete=False) as tmp:
            tmp.write(body)
        os.replace(tmp.name, self.root / name)

    def status(self):
        return {"api": 1, "state": self.state, "game": GAME, "frame": self.number,
                "width": WIDTH, "height": HEIGHT, "media": self.media()}


def grab(stream, preview):
    # Read lossless PNG chunks from the private display, one complete frame at a time.
    ready = preview.layout.with_name("layout.json.ready")
    while stream.read(8) == b"\x89PNG\r\n\x1a\n":
        frame = bytearray(b"\x89PNG\r\n\x1a\n")
        while True:
            header = stream.read(8)
            size = int.from_bytes(header[:4], "big") + 4
            if len(header) != 8 or len(frame) + size > 8 * 1024 * 1024:
                return
            frame.extend(header)
            frame.extend(stream.read(size))
            if header[4:] == b"IEND":
                break
        if ready.is_file():
            preview.publish(bytes(frame))
            # Back-pressure pauses PNG encoding while the editor is out of sight.
            while not preview.active():
                time.sleep(0.2)


class Request(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    timeout = 4

    def log_message(self, *_):
        pass

    def trusted(self):
        """Refuse other websites and DNS names that point at this computer.

        Browsers label their requests. Local scripts send neither header.
        """
        origin = self.headers.get("Origin")
        if self.headers.get("Host") != self.server.authority:
            return False
        if origin is not None and origin != "http://" + self.server.authority:
            return False
        if self.headers.get("Sec-Fetch-Site", "none") in {"none", "same-origin"}:
            return True
        # Following a link to the editor from another website is fine.
        return self.command == "GET" and self.path == "/" and self.headers.get("Sec-Fetch-Mode") == "navigate"

    def reply(self, status, content=b"", mime="application/json", headers=()):
        if not isinstance(content, bytes):
            content = json.dumps(content).encode()
        self.server.preview.touch()
        with contextlib.suppress(BrokenPipeError, ConnectionResetError):
            self.send_response(status)
            if status != 204:
                self.send_header("Content-Type", mime)
                self.send_header("Content-Length", str(len(content)))
            for name, value in headers:
                self.send_header(name, value)
            self.send_header("Cache-Control", "no-store")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Cross-Origin-Resource-Policy", "same-origin")
            self.send_header("Content-Security-Policy",
                             "frame-ancestors 'none'; base-uri 'none'; "
                             "connect-src 'self' https://piston-data.mojang.com")
            self.end_headers()
            self.wfile.write(content)

    def body(self, mime, limit):
        if self.headers.get_content_type() != mime:
            raise Problem(415, "content-type", f"Send {mime}")
        size = self.headers.get("Content-Length", "")
        if "Transfer-Encoding" in self.headers or not size.isascii() or not size.isdigit():
            raise Problem(411, "length", "Send a Content-Length")
        if len(size) > 9 or int(size) > limit:
            raise Problem(413, "too-large", f"Send up to {limit} bytes")
        data = self.rfile.read(int(size))
        self.consumed = True
        if len(data) != int(size):
            raise Problem(400, "length", "The body is shorter than its Content-Length")
        return data

    def handle_api(self):
        self.consumed = self.headers.get("Content-Length", "0") == "0" and "Transfer-Encoding" not in self.headers
        try:
            if not self.trusted():
                raise Problem(403, "forbidden", "Use the address printed by tools/frostui studio")
            self.route()
        except Problem as problem:
            # An unread body would be parsed as the next request.
            headers = [] if self.consumed else [("Connection", "close")]
            if problem.status == 405:
                headers.append(("Allow", problem.allow))
            self.reply(problem.status, {"error": problem.body}, headers=headers)

    do_GET = do_PUT = do_DELETE = do_POST = handle_api

    def route(self):
        path, _, query = self.path.partition("?")
        if file := self.server.static.get(path):
            routes = {"GET": lambda: self.reply(200, file.read_bytes(), mimetypes.guess_type(file.name)[0])}
        elif path == API + "/status":
            routes = {"GET": lambda: self.reply(200, self.server.preview.status())}
        elif path == API + "/frame":
            routes = {"GET": lambda: self.get_frame(query)}
        elif path == API + "/scene":
            routes = {"PUT": self.put_scene}
        elif (name := path.removeprefix(API + "/media/")) in MEDIA:
            routes = {"PUT": lambda: self.put_media(name), "DELETE": lambda: self.delete_media(name)}
        else:
            raise Problem(404, "not-found", "There is no such address")
        if self.command not in routes:
            problem = Problem(405, "method", "Use " + " or ".join(routes))
            problem.allow = ", ".join(routes)
            raise problem
        routes[self.command]()

    def get_frame(self, query):
        after = parse_qs(query).get("after", ["0"])[-1]
        if not after.isascii() or not after.isdigit() or len(after) > 15:
            raise Problem(400, "after", "after must be a frame number")
        found = self.server.preview.next_frame(int(after))
        if not found:
            return self.reply(204)
        frame, number = found
        self.reply(200, frame, "image/png", [("ETag", f'"{number}"')])

    def put_scene(self):
        try:
            document = json.loads(self.body("application/json", 65536).decode())
        except (ValueError, RecursionError):
            raise Problem(400, "not-json", "The body is not JSON") from None
        preview = self.server.preview
        with preview.writing:
            preview.store("layout.json", json.dumps(scene(document, preview.media())).encode())
        self.reply(204)

    def put_media(self, name):
        unit, count = MEDIA[name]
        data = self.body("application/octet-stream", unit * count)
        if not data or len(data) % unit:
            raise Problem(422, "size", f"{name} takes 1 to {count} RGBA frames of {unit} bytes")
        with self.server.preview.writing:
            self.server.preview.store(name, data)
        self.reply(204)

    def delete_media(self, name):
        with self.server.preview.writing:
            (self.server.preview.root / name).unlink(missing_ok=True)
        self.reply(204)


@contextlib.contextmanager
def serve(port, preview):
    with ThreadingHTTPServer(("127.0.0.1", port), Request) as server:
        server.daemon_threads = True
        server.authority = "127.0.0.1:" + str(server.server_port)
        server.preview = preview
        server.static = {"/" + name: WEB / name for name in STATIC if (WEB / name).is_file()}
        server.static["/"] = WEB / "index.html"
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            yield server
        finally:
            server.shutdown()


def watch(preview, game, capture):
    worker = threading.Thread(target=grab, args=(capture.stdout, preview), daemon=True)
    worker.start()
    while time.monotonic() - preview.last < IDLE:
        if not worker.is_alive() or game.poll() is not None:
            raise RuntimeError("Minecraft preview stopped")
        if not preview.active():
            preview.idle.touch()
        time.sleep(0.5)


def run(root, port):
    cp = classpath()
    preview = Preview(root)
    # Requests may arrive long before Java reads this file.
    preview.layout.write_text("{}")
    with serve(port, preview) as server:
        # The editor opens at once and shows its offline preview meanwhile.
        print(f"http://{server.authority}/", flush=True)
        play(root, cp, preview)


def play(root, cp, preview):
    xvfb = shutil.which("Xvfb") or PROJECT / "target/frost/usr/bin/Xvfb"
    jdk = Path("/usr/lib/jvm/java-25-openjdk/bin")
    if not jdk.is_dir():
        jdk = Path(shutil.which("javac") or "/usr/bin/javac").resolve().parent
    shutil.copyfile(WEB / "range.png", root / "range.png")
    (root / "options.txt").write_text("lang:en_us\nguiScale:3\nsoundCategory_master:0.0\n"
                                      "maxFps:30\nonboardAccessibility:false\nshowAutosaveIndicator:false\n")
    display = 200 + secrets.randbelow(30000)
    auth = root / "Xauthority"
    auth.touch(mode=0o600)
    env = dict(PATH="/usr/bin:/bin", LANG="C.UTF-8", HOME=str(root), DISPLAY=f":{display}",
               XAUTHORITY=str(auth), FROST_LAYOUT=str(preview.layout), ALSOFT_DRIVERS="null",
               LP_NUM_THREADS="6", SDL_VIDEO_DRIVER="x11", LIBGL_ALWAYS_SOFTWARE="1")
    sp.run([jdk / "javac", "-proc:none", "--release", "25", "-cp", cp, "-d", root,
            DESIGN / "FrostPreview.java"], check=True, env=env)
    sp.run(["xauth", "-q"], input=f"add :{display} . {secrets.token_hex(16)}\n",
           env=env, text=True, check=True)
    with child([xvfb, f":{display}", "-screen", "0", "1600x900x24", "-auth", auth,
                "-nolisten", "tcp", "-noreset"], env=env) as x:
        for _ in range(100):
            if x.poll() is not None:
                raise RuntimeError("Xvfb failed to open an isolated display")
            if sp.run(["xdotool", "getdisplaygeometry"], env=env, capture_output=True).returncode == 0:
                break
            time.sleep(0.05)
        else:
            raise RuntimeError("Xvfb failed to start")
        with (root / "preview.log").open("w") as log, child(
                game_args(root, display, cp, jdk / "java"), cwd=root, env=env,
                stdout=log, stderr=sp.STDOUT) as game:
            try:
                wid = window(game, env)
                with child(["ffmpeg", "-hide_banner", "-loglevel", "error", "-f", "x11grab",
                            "-framerate", "12", "-video_size", f"{WIDTH}x{HEIGHT}", "-window_id", wid,
                            "-draw_mouse", "0", "-i", env["DISPLAY"], "-an", "-threads", "2",
                            "-c:v", "png", "-compression_level", "1", "-pix_fmt", "rgb24",
                            "-fps_mode", "passthrough", "-f", "image2pipe", "pipe:1"], env=env, stdout=sp.PIPE) as capture:
                    watch(preview, game, capture)
            except RuntimeError:
                print((root / "preview.log").read_text(errors="replace")[-2000:])
                raise


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=18634, help="Local port (default 18634, use 0 for automatic)")
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    try:
        with tempfile.TemporaryDirectory(prefix="frost-studio-") as temp:
            run(Path(temp), parser.parse_args().port)
    except KeyboardInterrupt:
        pass
    except (OSError, OverflowError, RuntimeError, sp.CalledProcessError) as err:
        raise SystemExit(str(err))
