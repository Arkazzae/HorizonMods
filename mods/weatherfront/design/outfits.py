"""Embed Wardrobe's body layers in Weatherfront without loading Wardrobe in the game."""
import csv
import json
from pathlib import Path
from runpy import run_path

ROOT = Path(__file__).resolve().parents[1]
WARDROBE = ROOT.parent / 'wardrobe' / 'design'
catalog = run_path(str(WARDROBE / 'build.py'))
with (WARDROBE / 'garments.csv').open(encoding='utf8', newline='') as source:
    pieces = list(csv.DictReader(source))

# The separate hat and the optional cosmetic belt do not contribute to this tooltip.
body = catalog['BODY']
assert body == ('scarf', 'sweater', 'pants', 'boots', 'mittens')
lines = ['// Generated from Wardrobe by design/outfits.py.',
         'const OUTFITS: &[(&str, [&str; 5])] = &[']
for outfit in catalog['outfits'](pieces):
    layers = outfit['layers'][:len(body)]
    lines.append(f'    ("wardrobe:{outfit["id"]}", {json.dumps(layers)}),')
lines.append('];\n')
(ROOT / 'mod/src/server/outfits.rs').write_text('\n'.join(lines), encoding='utf8')
