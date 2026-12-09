"""Converts the PNG screenshots of screenshots.js to WebP for the repository.

Usage: python3 -I screenshots_webp.py [quality]
Reads ../build/shots/<device>/ and writes ../screenshots/<device>/ (WebP and
manifest.json); WebP files that are no longer in the manifest are removed.

The star map is a canvas that moves a little between runs, so pixels are not
compared. Each shot carries a hash over the page's DOM (without canvas) and
CSS; an existing WebP is kept when the hash in the stored manifest is the
same. A rerun then only rewrites the views whose interface changed, and the
history stays small. A change drawn only on the map canvas is not detected:
delete the WebP to force it.
"""
import json, os, sys
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '..', 'build', 'shots')
DST = os.path.join(HERE, '..', 'screenshots')
Q = int(sys.argv[1]) if len(sys.argv) > 1 else 80

for dev in sorted(os.listdir(SRC)):
    src, dst = os.path.join(SRC, dev), os.path.join(DST, dev)
    man = os.path.join(src, 'manifest.json')
    if not os.path.exists(man):
        continue
    os.makedirs(dst, exist_ok=True)
    old_man = os.path.join(dst, 'manifest.json')
    old = {}
    if os.path.exists(old_man):
        old = {s['file']: s.get('hash') for s in json.load(open(old_man))['shots']}
    m = json.load(open(man))
    m['webpQuality'] = Q
    keep, written = set(), 0
    for s in m['shots']:
        out = os.path.join(dst, s['file'])
        if not (os.path.exists(out) and old.get(s['file']) == s.get('hash')):
            Image.open(os.path.join(src, s['file'][:-5] + '.png')).convert('RGB').save(
                out, 'WEBP', quality=Q, method=6)
            written += 1
        keep.add(s['file'])
    for f in os.listdir(dst):
        if f.endswith('.webp') and f not in keep:
            os.remove(os.path.join(dst, f))
    json.dump(m, open(old_man, 'w'), ensure_ascii=False, indent=1)
    print(dev, len(keep), 'WebP,', written, 'written')
