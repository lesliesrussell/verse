#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --offline --features assistant-experiment
bundle='target/Verse Assistant Test.app/Contents'
mkdir -p "$bundle/MacOS" "$bundle/Resources"
cp target/debug/verse "$bundle/MacOS/VerseAssistantTest"
cp assets/Verse.icns assets/CMUDICT-LICENSE assets/CC-BY-SA-4.0.txt assets/ENGLISH-FREQUENCY-NOTICE.txt assets/english-frequency.txt assets/fonts/OFL-CourierPrime.txt "$bundle/Resources/"
cat > "$bundle/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Verse Assistant Test</string>
<key>CFBundleDisplayName</key><string>Verse Assistant Test</string>
<key>CFBundleIdentifier</key><string>studio.verse.assistant-test</string>
<key>CFBundleExecutable</key><string>VerseAssistantTest</string>
<key>CFBundleIconFile</key><string>Verse.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --deep --sign - 'target/Verse Assistant Test.app'
printf 'Built target/Verse Assistant Test.app\n'
