# Builds the signed APK for phones (arm64) and the emulator (x86_64). Works without Windows Developer Mode.
# KOTLIN_ONLY=1 reuses the last web and Rust build.
# usage: tools/build-apk.sh [versionName versionCode]
cd "$(dirname "$0")/.."; source tools/env.sh
[ -n "$1" ] && sed -i "s/^version = \".*\"/version = \"$1\"/" Cargo.toml && node -e "const f='src-tauri/tauri.conf.json',fs=require('fs'),c=JSON.parse(fs.readFileSync(f));c.version=process.argv[1];c.bundle.android.versionCode=+process.argv[2];fs.writeFileSync(f,JSON.stringify(c,null,2)+'\n')" "$1" "$2"
G=src-tauri/gen/android; J=$G/app/src/main/jniLibs; rm -rf "$G/app/build/outputs/apk"
if [ -z "$KOTLIN_ONLY" ]; then
npm run build > test-out/web.log 2>&1 || { tail -30 test-out/web.log; exit 1; }
for p in "aarch64 arm64-v8a aarch64-linux-android" "x86_64 x86_64 x86_64-linux-android"; do set -- $p
  rm -f target/$3/release/libourdays_lib.so; mkdir -p $J/$2
  npx tauri android build --apk --target $1 --ci --config '{"build":{"beforeBuildCommand":""}}' > test-out/rust-$1.log 2>&1
  [ -f target/$3/release/libourdays_lib.so ] || { grep -E '^(error|warning: unused)' -A8 test-out/rust-$1.log | head -60; tail -5 test-out/rust-$1.log; exit 1; }
  rm -f $J/$2/libourdays_lib.so; cp target/$3/release/libourdays_lib.so $J/$2/
done
fi
rm -rf $J/armeabi-v7a $J/x86
(cd $G && ./gradlew.bat :app:assembleUniversalRelease -x rustBuildUniversalRelease -PabiList=arm64-v8a,x86_64 -ParchList=arm64,x86_64 -PtargetList=aarch64,x86_64 --console=plain > ../../../test-out/gradle.log 2>&1) || { grep -E '^(e:|w: .*error|FAILURE|\* What|> )|error:' -A3 test-out/gradle.log | head -60; exit 1; }
A=$(find $G/app/build/outputs/apk -name '*.apk' | head -1); cp "$A" test-out/app.apk; ls -la test-out/app.apk
"$(cygpath -u "$ANDROID_HOME")/build-tools/36.0.0/apksigner.bat" verify --print-certs test-out/app.apk | head -3
