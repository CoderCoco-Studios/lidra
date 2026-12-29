set -e
T=/opt/android/build-tools/36.0.0; P=/opt/android/platforms/android-36/android.jar; rm -rf out; mkdir -p out/aar out/flat out/gen out/cls out/dex
for a in lib/*.aar; do n=$(basename $a .aar); mkdir out/aar/$n; unzip -q $a -d out/aar/$n; done
for a in out/aar/*; do [ -d $a/res ] && [ "$(ls -A $a/res)" ] && echo $a; done | xargs -P4 -I{} sh -c "$T/aapt2 compile --dir {}/res -o out/flat/\$(basename {}).zip"
$T/aapt2 compile --dir app/res -o out/app.zip
X=$(for a in out/aar/*; do [ -f $a/R.txt ] && [ -s $a/R.txt ] && grep -oE 'package="[^"]*"' $a/AndroidManifest.xml | head -1 | cut -d'"' -f2; done | sort -u | paste -sd:)
$T/aapt2 link -I $P --manifest app/AndroidManifest.xml --java out/gen --extra-packages $X --auto-add-overlay -o out/base.apk $(for z in out/flat/*.zip; do echo -R $z; done) -R out/app.zip
CP=$P:$(ls out/aar/*/classes.jar lib/*.jar | paste -sd:)
javac -nowarn -source 17 -target 17 -cp $CP -d out/cls $(find app/java out/gen -name '*.java') 2>&1 | grep -v "^warning\|^Note\|^[0-9]* warn" || true
(cd out/cls && jar cf ../app.jar .)
java -cp $T/lib/d8.jar com.android.tools.r8.D8 --release --min-api 29 --lib $P --output out/dex out/app.jar $(ls out/aar/*/classes.jar lib/*.jar)
cp out/base.apk out/all.apk; (cd out/dex && zip -q ../all.apk *.dex); (cd app && zip -q -0 -r ../out/all.apk lib)
$T/zipalign -P 16 -f 4 out/all.apk out/todo.apk
[ -f key.jks ] || keytool -genkeypair -keystore key.jks -storepass android -keypass android -alias a -keyalg RSA -validity 9999 -dname CN=Lidra 2>/dev/null
$T/apksigner sign --ks key.jks --ks-pass pass:android out/todo.apk; ls -la out/todo.apk out/dex
