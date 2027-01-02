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
void nested(int x) {
    if (x) { if (x > 1) { if (x > 2) { if (x > 3) {
        if (x > 4) { if (x > 5) { if (x > 6) { return; } } }
    } } } }
}
EOF
{
    printf 'void oversized(void) {\n'
    awk 'BEGIN { for (i=0; i<81; i++) print "    (void)0;" }'
    echo '}'
} >> mistakes.c
if clang-tidy-14 --config-file=/repo/.clang-tidy mistakes.c -- -std=gnu11 > diagnostics 2>&1; then
    echo "clang-tidy accepted the broken fixture"
    exit 1
fi
for rule in bugprone-branch-clone bugprone-sizeof-expression readability-function-cognitive-complexity readability-function-size; do
    grep -Fq "[$rule,-warnings-as-errors]" diagnostics || { cat diagnostics; exit 1; }
done

grep -Fq 'nesting level 5 starts here' diagnostics || { cat diagnostics; exit 1; }
grep -Fq "function 'oversized' exceeds" diagnostics || { cat diagnostics; exit 1; }
(cd /repo && python3 tests/structure.py)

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
  app/pair.c app/form.c app/vendor/*.c -x c app/vendor/qrcodegen_impl.h -o phone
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
