#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --offline
mkdir -p target/Verse.app/Contents/MacOS
cp target/debug/verse target/Verse.app/Contents/MacOS/Verse
mkdir -p target/Verse.app/Contents/Resources
cp assets/Verse.icns target/Verse.app/Contents/Resources/Verse.icns
cp assets/CMUDICT-LICENSE target/Verse.app/Contents/Resources/CMUDICT-LICENSE
cp assets/CC-BY-SA-4.0.txt target/Verse.app/Contents/Resources/CC-BY-SA-4.0.txt
cp assets/ENGLISH-FREQUENCY-NOTICE.txt target/Verse.app/Contents/Resources/ENGLISH-FREQUENCY-NOTICE.txt
cp assets/english-frequency.txt target/Verse.app/Contents/Resources/english-frequency.txt
cp assets/fonts/OFL-CourierPrime.txt target/Verse.app/Contents/Resources/OFL-CourierPrime.txt
cat > target/Verse.app/Contents/Info.plist <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Verse</string>
<key>CFBundleDisplayName</key><string>Verse</string>
<key>CFBundleIdentifier</key><string>studio.verse.desktop</string>
<key>CFBundleIconFile</key><string>Verse.icns</string>
<key>CFBundleExecutable</key><string>Verse</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
printf 'Built target/Verse.app\n'
