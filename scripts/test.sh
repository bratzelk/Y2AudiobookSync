#!/bin/sh
# Run only inside a disposable Debian container. The short-lived test CA stays there.
set -eu
test -f /.dockerenv || { echo "Use the Docker command in README.md"; exit 1; }
cd "$(mktemp -d)"
# A successful scan alone cannot prove that the intended checks are active.
cat > mistakes.c <<'EOF'
int choose(int ready) {
    if (ready)
        return 1;
    else
        return 1;
}
int bytes(void) { return sizeof(sizeof(int)); }
EOF
if clang-tidy-14 --config-file=/repo/.clang-tidy mistakes.c -- -std=gnu11 > diagnostics 2>&1; then
    echo "clang-tidy accepted the broken fixture"
    exit 1
fi
for rule in bugprone-branch-clone bugprone-sizeof-expression; do
    grep -Fq "[$rule,-warnings-as-errors]" diagnostics || { cat diagnostics; exit 1; }
done

mkdir app
cp -R /repo/store/*.[ch] /repo/store/manifest.json /repo/store/screenshots.txt /repo/store/LICENSE* \
    /repo/store/icon.png /repo/store/vendor /repo/store/assets app/
gcc -std=gnu11 -I/sdk/c -Iapp -ffunction-sections -fdata-sections -Wl,--gc-sections \
  /repo/tests/address.c app/server.c -o address
./address
python3 /sdk/y2app check app
python3 /sdk/y2app sim app --shots pictures
test -s pictures/1-home.png
python3 /sdk/y2app pack app
python3 -m zipfile -e app/build/*.zip installed
cmp app/icon.png installed/Apps/audiobook-sync/icon.png
set -- app/build/*.tar.gz
test "$(wc -c < "$1")" -le 8388608
gcc -std=gnu11 -I/sdk/c -Iapp -g -O1 -fsanitize=address,undefined -fno-sanitize-recover=undefined \
  -ffunction-sections -fdata-sections -Wl,--gc-sections -pthread /repo/tests/phone.c \
  app/pair.c app/form.c app/vendor/*.c -o phone
(cd app && timeout 40 python3 /repo/tests/phone.py ../phone)
openssl req -x509 -newkey rsa:2048 -nodes -keyout key.pem -out cert.pem -days 1 \
  -subj "/CN=abs-test-$(openssl rand -hex 8)" -addext subjectAltName=IP:127.0.0.1 2>/dev/null
cp cert.pem "/etc/ssl/certs/$(openssl x509 -hash -noout -in cert.pem).0"
python3 /repo/scripts/test-store.py app/build/sim/app
if [ -d /out ]; then
    cp app/build/*.zip app/build/*.tar.gz /out/
    mkdir -p /out/pictures
    cp pictures/*.png /out/pictures/
fi
