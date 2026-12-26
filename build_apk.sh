#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SDK_DIR="/opt/android-sdk"
BUILD_TOOLS="${SDK_DIR}/build-tools/35.0.0"
PLATFORM_JAR="${SDK_DIR}/platforms/android-35/android.jar"
NDK_DIR="${SDK_DIR}/ndk/27.1.12297006"
OUT_DIR="${PROJECT_DIR}/android/build"
FINAL_APK="${1:-/home/antigravity/Quake-Rust-v3.3.1.apk}"
KEYSTORE="${OUT_DIR}/debug.keystore"

# Inject public Firebase client config at build time (never echoes API key).
if [ -f "${PROJECT_DIR}/firebase-applet-config.json" ]; then
  export QUAKE_FIREBASE_API_KEY="${QUAKE_FIREBASE_API_KEY:-$(python3 -c "import json; print(json.load(open('${PROJECT_DIR}/firebase-applet-config.json')).get('apiKey',''))")}"
  export QUAKE_FIREBASE_PROJECT_ID="${QUAKE_FIREBASE_PROJECT_ID:-$(python3 -c "import json; print(json.load(open('${PROJECT_DIR}/firebase-applet-config.json')).get('projectId',''))")}"
  export QUAKE_FIRESTORE_DB_ID="${QUAKE_FIRESTORE_DB_ID:-$(python3 -c "import json; print(json.load(open('${PROJECT_DIR}/firebase-applet-config.json')).get('firestoreDatabaseId','quake-rust-db'))")}"
  echo "==> Firebase Auth config loaded for project ${QUAKE_FIREBASE_PROJECT_ID} (DB: ${QUAKE_FIRESTORE_DB_ID})"
fi

echo "==> [1/6] Building Rust native libraries (arm64-v8a + armeabi-v7a)..."
cd "${PROJECT_DIR}"
cargo build --release --lib --target aarch64-linux-android
cargo build --release --lib --target armv7-linux-androideabi

ARM64_SO="${PROJECT_DIR}/target/aarch64-linux-android/release/libquake_rust.so"
ARMV7_SO="${PROJECT_DIR}/target/armv7-linux-androideabi/release/libquake_rust.so"

echo "==> [2/6] Staging .so libs & checking dynamic deps..."
rm -rf "${OUT_DIR}/pkg" "${OUT_DIR}/res_compiled"
mkdir -p "${OUT_DIR}/pkg/lib/arm64-v8a" "${OUT_DIR}/pkg/lib/armeabi-v7a" "${OUT_DIR}/res_compiled"
cp "${ARM64_SO}" "${OUT_DIR}/pkg/lib/arm64-v8a/libquake_rust.so"
cp "${ARMV7_SO}" "${OUT_DIR}/pkg/lib/armeabi-v7a/libquake_rust.so"

READELF="${NDK_DIR}/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
echo "    arm64-v8a NEEDED libs:"
"${READELF}" -d "${ARM64_SO}" | grep NEEDED || true
echo "    arm64-v8a size: $(stat -c%s "${ARM64_SO}") bytes"
echo "    armv7a    size: $(stat -c%s "${ARMV7_SO}") bytes"

echo "==> [3/6] Compiling & linking resources with aapt2..."
"${BUILD_TOOLS}/aapt2" compile --dir "${PROJECT_DIR}/android/res" -o "${OUT_DIR}/res_compiled/resources.zip"
"${BUILD_TOOLS}/aapt2" link \
  -o "${OUT_DIR}/unaligned.apk" \
  -I "${PLATFORM_JAR}" \
  --manifest "${PROJECT_DIR}/android/AndroidManifest.xml" \
  --min-sdk-version 24 \
  --target-sdk-version 35 \
  --version-code 3 \
  --version-name "3.3.1" \
  --auto-add-overlay \
  "${OUT_DIR}/res_compiled/resources.zip"

echo "==> [4/6] Packing uncompressed native .so libraries into APK..."
# Store lib/**/*.so uncompressed (-0) so extractNativeLibs="false" works cleanly.
python3 - <<PY
import zipfile, os
unaligned = "${OUT_DIR}/unaligned.apk"
pkg_dir = "${OUT_DIR}/pkg"
with zipfile.ZipFile(unaligned, "a") as zf:
    for root, _, files in os.walk(pkg_dir):
        for name in sorted(files):
            full = os.path.join(root, name)
            arc = os.path.relpath(full, pkg_dir)
            zi = zipfile.ZipInfo(arc)
            zi.compress_type = zipfile.ZIP_STORED
            with open(full, "rb") as f:
                zf.writestr(zi, f.read())
PY

echo "==> [5/6] Page-aligning with zipalign (16 KB compatible)..."
"${BUILD_TOOLS}/zipalign" -P 16 -f 4 "${OUT_DIR}/unaligned.apk" "${OUT_DIR}/aligned.apk"

echo "==> [6/6] Signing & verifying APK..."
if [ ! -f "${KEYSTORE}" ]; then
  keytool -genkeypair -v \
    -keystore "${KEYSTORE}" \
    -storepass android \
    -alias androiddebugkey \
    -keypass android \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -dname "CN=Quake Rust,O=Quake,C=US" >/dev/null 2>&1
fi

"${BUILD_TOOLS}/apksigner" sign \
  --ks "${KEYSTORE}" \
  --ks-pass pass:android \
  --ks-key-alias androiddebugkey \
  --key-pass pass:android \
  --v1-signing-enabled true \
  --v2-signing-enabled true \
  --v3-signing-enabled true \
  --out "${FINAL_APK}" \
  "${OUT_DIR}/aligned.apk"

"${BUILD_TOOLS}/apksigner" verify --verbose "${FINAL_APK}"
"${BUILD_TOOLS}/aapt2" dump badging "${FINAL_APK}" | head -n 15 || true

echo "==> DONE: ${FINAL_APK} ($(stat -c%s "${FINAL_APK}") bytes)"
