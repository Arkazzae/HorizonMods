"""The pack comes in two versions: the plain one, `pack/`, and one with ray tracing, for players who set "Ray Tracing: On".
Both have a second form for experimental lava, see `lava_files`.

The one with ray tracing can't be the only one: its manifest alone would make the game keep a copy of the world on every graphics card
that can trace rays, about 450 MB. It is the first with the files of `rays/` and the lines of `rays/changes.toml`.
"""
import re
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
PACK = HERE / "pack"
RAYS = HERE / "rays"
MANIFEST = "horizon-shaders.toml"


def with_constants(shader):
    """Add the constants of the pack that an excerpt uses but doesn't hold."""
    constant = re.compile(r"^const (\w+).*;$", re.M)
    known = {found[1]: found[0] for folder in (PACK, RAYS) for file in folder.rglob("*.wgsl") for found in constant.finditer(file.read_text())}
    have = {found[1] for found in re.finditer(r"^\s*(?:const|override|let|var<[^>]+>) (\w+)", shader, re.M)}
    while missing := (known.keys() & set(re.findall(r"\w+", shader))) - have:
        shader = "\n".join([*(known[name] for name in sorted(missing)), shader])
        have |= missing
    return shader


def pack_files():
    return sorted(p.relative_to(PACK).as_posix() for p in PACK.rglob("*") if p.is_file())


def rays_files():
    """What differs, name and content."""
    text = (PACK / MANIFEST).read_text()
    added = (('"lamp_relief", ', '"lamp_relief", "lamp_shadows", '), ('"water_quality", ', '"water_quality", "traced_mirrors", '))
    shadows = ('files = ["climate_layout.wgsl", "post/shadow_sample.wgsl"]\nreads = ["climate", "steady_previous", "cloud_away"]',
               'files = ["climate_layout.wgsl", "local_lamps.wgsl", "post/shadow_sample.wgsl"]\nreads = ["climate", "steady_previous", "cloud_away", "local_light"]')
    for old, new in (*added, shadows, ("\n[budget]\n", None)):
        assert text.count(old) == 1, f"{MANIFEST}: {old!r} must be there once"
        text = text.replace(old, new) if new else text
    changes = (RAYS / "changes.toml").read_text().split("\n\n", 1)[1]
    table, option = changes.split("\n\n", 1)
    text = text.replace("\n[budget]\n", f"\n{table}\n\n[budget]\n").rstrip("\n") + f"\n\n{option}"
    files = {p.relative_to(RAYS).as_posix(): p.read_text() for p in sorted(RAYS.rglob("*.wgsl"))}
    # The halo and surface stages share only the occlusion query. Keep
    # the halo integrator out of the material stage's expression budget.
    occlusion = files.pop("lamp_occlusion.wgsl")
    for name in ("lamp_rays.wgsl", "post/lamp_beam.wgsl"):
        files[name] = occlusion + "\n" + files[name]
    assert all((PACK / name).is_file() for name in files), "a file of rays/ has no plain version in pack/"
    return {MANIFEST: text, **files}



def lava_files(manifest):
    """What differs from `manifest` and its pack once experimental lava may cut holes in solid terrain. The game then
    can't find out what is hidden before it shades it, so only those who turn the option on pay for that."""
    files = {MANIFEST: manifest, "trim.wgsl": (PACK / "trim.wgsl").read_text()}
    for name, old, new in ((MANIFEST, '\ncoverage = "engine"\n', '\ncoverage = "pack"\n'),
                           ("trim.wgsl", "fn trim(cut: bool) {}", "fn trim(cut: bool) { if cut { discard; } }")):
        assert files[name].count(old) == 1, f"{name}: {old!r} must be there once"
        files[name] = files[name].replace(old, new)
    return files


def write_lava_pack(folder):
    """Turns the pack in `folder` into the form for experimental lava."""
    for name, text in lava_files((Path(folder) / MANIFEST).read_text()).items():
        (Path(folder) / name).write_text(text)


def write_rays_pack(folder):
    """All of the version with ray tracing, for the game or the checker."""
    folder = Path(folder)
    for name in pack_files():
        (folder / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(PACK / name, folder / name)
    for name, text in rays_files().items():
        (folder / name).write_text(text)
