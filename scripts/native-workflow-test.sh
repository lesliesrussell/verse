#!/bin/sh
# Build an isolated native app. Its library path is embedded so desktop relaunches
# cannot silently fall back to the user's real library.
set -eu
cd "$(dirname "$0")/.."
verse_test_root=$(mktemp -d /tmp/verse-workflow.XXXXXX)
VERSE_TEST_LIBRARY="$verse_test_root/library.json" cargo build --offline --features workflow-test
mkdir -p "$verse_test_root/VerseWorkflowTest.app/Contents/MacOS"
cp target/debug/verse "$verse_test_root/VerseWorkflowTest.app/Contents/MacOS/VerseWorkflowTest"
python3 - "$verse_test_root" "$@" <<'PY'
from pathlib import Path
import json, plistlib, sys
root=Path(sys.argv[1])
(root/'library.json').write_text(json.dumps({'drafts':[{'title':'Native verification','kind':'SONG','body':'[Verse 1]\n🎵 River, carry me home.\nSilver rain, a sky of stone.'}]}))
if '--first-run' in sys.argv[2:]:
    (root/'library.json').rename(root/'library.fixture.json')
(root/'Imported poem.md').write_text('# A small new home\n\nCafé windows glow.\nThe river turns to snow.\n')
suffix=root.name.rsplit('.',1)[-1].lower()
executable='VerseWorkflow-'+suffix
(root/'VerseWorkflowTest.app/Contents/MacOS/VerseWorkflowTest').rename(root/'VerseWorkflowTest.app/Contents/MacOS'/executable)
plist={'CFBundleName':'Verse Workflow '+suffix,'CFBundleDisplayName':'Verse Workflow '+suffix,'CFBundleIdentifier':'studio.verse.workflow-test.'+suffix,'CFBundleExecutable':executable,'CFBundlePackageType':'APPL','CFBundleShortVersionString':'0.1.0','NSHighResolutionCapable':True}
(root/'VerseWorkflowTest.app/Contents/Info.plist').write_bytes(plistlib.dumps(plist))
print('Test app:',root/'VerseWorkflowTest.app')
print('Disposable library and transfer fixtures:',root)
PY
