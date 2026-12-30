# Creates the signing key once. Never prints the password.
set -e; cd "$(dirname "$0")/.."; source tools/env.sh
[ -f .secrets/ourdays.jks ] && { echo "key already exists"; exit 0; }
PW=$(node -e "process.stdout.write(require('crypto').randomBytes(24).toString('base64url'))")
printf 'storeFile=ourdays.jks\nstorePassword=%s\nkeyAlias=ourdays\n' "$PW" > .secrets/keystore.properties
export PW; "$(cygpath -u "$JAVA_HOME")/bin/keytool.exe" -genkeypair -keystore .secrets/ourdays.jks -storetype PKCS12 -storepass:env PW -alias ourdays -keyalg RSA -keysize 4096 -validity 12000 -dname "CN=Our Days" 2>/dev/null
printf 'Back up this whole folder somewhere safe.\nWithout ourdays.jks and keystore.properties, updates cannot install over the app on your phones.\n' > .secrets/README.txt
echo "key created"
