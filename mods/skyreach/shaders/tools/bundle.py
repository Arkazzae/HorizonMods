"""Build the two asset lists in the staging directory."""
import sys
from pathlib import Path
from variants import PACK, pack_files, rays_files

def write(folder, files):
    for name, data in files.items():
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    (folder / 'files.txt').write_text(''.join(f'{name}\n' for name in files))

assets = Path(sys.argv[1])
write(assets / 'shaderpack', {name: (PACK / name).read_bytes() for name in pack_files()})
write(assets / 'shaderpack_rays', {name: text.encode() for name, text in rays_files().items()})
