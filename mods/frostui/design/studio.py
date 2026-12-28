#!/usr/bin/env python3
"""Local Frost UI editor and isolated Minecraft Java 26.3 title preview (Linux)."""
import argparse
import contextlib
import json
import mimetypes
import os
from pathlib import Path
import secrets
import shutil
import signal
import subprocess as sp
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

DESIGN = Path(__file__).resolve().parent
PROJECT = DESIGN.parents[2]
WEB = PROJECT / "web"
PRISM = Path.home() / ".local/share/PrismLauncher"
SIZE = "1440x810"
IDLE = 30 * 60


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


def grab(stream, server):
    # Read lossless PNG chunks from the private display, one complete frame at a time.
    ready = server.layout.with_name("layout.json.ready")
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
            server.frame = bytes(frame)
            # Back-pressure pauses PNG encoding while the editor is out of sight.
            while time.monotonic() - server.last > 6:
                time.sleep(0.2)


class Request(BaseHTTPRequestHandler):
    timeout = 4

    def log_message(self, *_):
        pass

    def allowed(self, write=False):
        origin = self.headers.get("Origin")
        # Opening the editor link from a separate website is fine. Only
        # the same-origin editor can read frames or submit layout changes.
        if (not write and self.path == "/" and self.headers.get("Sec-Fetch-Mode") == "navigate"
                and self.headers.get("Host") == self.server.authority):
            return True
        if (self.headers.get("Host") != self.server.authority
                or self.headers.get("Sec-Fetch-Site", "none") not in {"none", "same-origin"}
                or ((write or origin is not None) and origin != "http://" + self.server.authority)):
            self.send_error(403)
            return False
        return True

    def reply(self, status, content=b"", mime="text/plain"):
        self.server.last = time.monotonic()
        if self.server.idle.exists():
            self.server.idle.unlink(missing_ok=True)
        self.send_response(status)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(content)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Cross-Origin-Resource-Policy", "same-origin")
        self.send_header("Content-Security-Policy", "frame-ancestors 'none'; base-uri 'none'; connect-src 'self'")
        self.end_headers()
        with contextlib.suppress(BrokenPipeError, ConnectionResetError):
            self.wfile.write(content)

    def do_GET(self):
        if not self.allowed():
            return
        path = self.path.partition("?")[0]
        if path == "/frame.png":
            frame = self.server.frame
            return self.reply(200 if frame else 503, frame, "image/png")
        file = self.server.static.get(path)
        if not file:
            return self.send_error(404)
        data = file.read_bytes()
        if file.name == "index.html":
            data = data.replace(b"<script ", b"<script>window.frostStudio=true</script>\n<script ", 1)
        self.reply(200, data, mimetypes.guess_type(file.name)[0])

    def do_POST(self):
        if not self.allowed(write=True):
            return
        layout = self.path == "/layout"
        if not layout and self.path not in {"/image0", "/image1", "/image2", "/image3", "/video"}:
            return self.send_error(404)
        kind = "application/json" if layout else "application/octet-stream"
        if self.headers.get_content_type() != kind or "Transfer-Encoding" in self.headers:
            return self.send_error(415)
        size = self.headers.get("Content-Length", "")
        if not size.isascii() or not size.isdigit() or len(size) > 8:
            return self.send_error(413)
        size = int(size)
        if layout:
            valid = 1 <= size <= 65536
        elif self.path == "/video":
            frame = 320 * 180 * 4
            valid = frame <= size <= 72 * frame and size % frame == 0
        else:
            valid = size == 256 * 256 * 4
        if not valid:
            return self.send_error(413)
        target = self.server.layout if layout else self.server.layout.with_name(self.path[1:])
        with self.server.lock:
            body = self.rfile.read(size)
            try:
                if len(body) != size or (layout and not isinstance(json.loads(body.decode("utf8")), dict)):
                    raise ValueError()
            except (ValueError, RecursionError):
                return self.send_error(400)
            with tempfile.NamedTemporaryFile(dir=target.parent, delete=False) as tmp:
                tmp.write(body)
            os.replace(tmp.name, target)
        self.reply(204)


def serve(port, layout, game, capture):
    with ThreadingHTTPServer(("127.0.0.1", port), Request) as server:
        server.authority = "127.0.0.1:" + str(server.server_port)
        files = [WEB / f for f in ("index.html", "style.css", "range.png", "editor.js",
                                     "studio.js", "pack.js", "alpine.js", "snow.js", "media.js", "defaults.js")]
        server.static = {"/" + f.relative_to(WEB).as_posix(): f for f in files
                         if f.is_file() and f.resolve().is_relative_to(WEB)}
        server.static["/"] = server.static["/index.html"]
        server.layout, server.lock, server.frame = layout, threading.Lock(), b""
        server.last = time.monotonic()
        server.idle = layout.with_suffix(".idle")
        worker = threading.Thread(target=grab, args=(capture.stdout, server), daemon=True)
        worker.start()
        server.timeout = 0.5
        print(f"http://{server.authority}/", flush=True)
        while time.monotonic() - server.last < IDLE:
            if not worker.is_alive() or game.poll() is not None:
                raise RuntimeError("Minecraft preview stopped")
            server.handle_request()
            if time.monotonic() - server.last > 6 and not server.idle.exists():
                server.idle.touch()


def run(root, port):
    cp = classpath()
    sp.run(["node", DESIGN / "theme.mjs", "--web"], check=True)
    xvfb = shutil.which("Xvfb") or PROJECT / "target/frost/usr/bin/Xvfb"
    jdk = Path("/usr/lib/jvm/java-25-openjdk/bin")
    if not jdk.is_dir():
        jdk = Path(shutil.which("javac") or "/usr/bin/javac").resolve().parent
    layout = root / "layout.json"
    layout.write_text("{}")
    shutil.copyfile(WEB / "range.png", root / "range.png")
    (root / "options.txt").write_text("lang:en_us\nguiScale:3\nsoundCategory_master:0.0\n"
                                      "maxFps:30\nonboardAccessibility:false\nshowAutosaveIndicator:false\n")
    display = 200 + secrets.randbelow(30000)
    auth = root / "Xauthority"
    auth.touch(mode=0o600)
    env = dict(PATH="/usr/bin:/bin", LANG="C.UTF-8", HOME=str(root), DISPLAY=f":{display}",
               XAUTHORITY=str(auth), FROST_LAYOUT=str(layout), ALSOFT_DRIVERS="null",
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
                            "-framerate", "12", "-video_size", SIZE, "-window_id", wid,
                            "-draw_mouse", "0", "-i", env["DISPLAY"], "-an", "-threads", "2",
                            "-c:v", "png", "-compression_level", "1", "-pix_fmt", "rgb24",
                            "-fps_mode", "passthrough", "-f", "image2pipe", "pipe:1"], env=env, stdout=sp.PIPE) as capture:
                    serve(port, layout, game, capture)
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
