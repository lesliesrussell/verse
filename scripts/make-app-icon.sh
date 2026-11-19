#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
swift -module-cache-path /tmp/verse-swift-cache scripts/make-app-icon.swift target/Verse.iconset
# ICNS is a length-prefixed container of PNG representations. Packing it directly
# also works in environments where iconutil cannot access its image service.
python3 - <<'PY'
from pathlib import Path
import struct
sizes = [('icp4','16x16'), ('icp5','32x32'), ('icp6','32x32@2x'),
         ('ic07','128x128'), ('ic08','256x256'), ('ic09','512x512'),
         ('ic10','512x512@2x'), ('ic11','16x16@2x'), ('ic12','32x32@2x'),
         ('ic13','128x128@2x'), ('ic14','256x256@2x')]
chunks = []
for kind, name in sizes:
    png = Path(f'target/Verse.iconset/icon_{name}.png').read_bytes()
    chunks.append(kind.encode() + struct.pack('>I', len(png) + 8) + png)
body = b''.join(chunks)
Path('assets/Verse.icns').write_bytes(b'icns' + struct.pack('>I', len(body)+8) + body)
Path('assets/Verse-icon.png').write_bytes(Path('target/Verse.iconset/icon_512x512@2x.png').read_bytes())
PY
