"""Import the source subset for the SDK compiler, which has no custom include path."""
from pathlib import Path
import subprocess
import sys
import re

dest = Path(__file__).resolve().parents[1] / "store"
(dest / "vendor").mkdir(exist_ok=True)
tls, qr = map(Path, sys.argv[1:])
for root, revision in [(tls, "82e69999f91126589a28b70dd75b69fbcabe2711"),
                       (qr, "720f62bddb7226106071d4728c292cb1df519ceb")]:
    if subprocess.check_output(["git", "-C", root, "rev-parse", "HEAD"], text=True).strip() != revision:
        sys.exit("Unexpected dependency revision")
    subprocess.run(["git", "-C", root, "diff", "--quiet", "HEAD"], check=True)

def copy(file, target):
    text = file.read_text()
    if file.suffix in (".h", ".c") and tls in file.parents:
        text = re.sub(r'(#\s*include\s+)<((?:mbedtls|psa)/[^>]+)>', r'\1"\2"', text)
        prefix = "../" if target.parent.name == "psa" else ""
        text = re.sub(r'(#\s*include\s+")mbedtls/', r'\1' + prefix, text)
        if prefix:
            text = re.sub(r'(#\s*include\s+")psa/', r'\1', text)
        text = "/* Local change: flattened SDK include paths. */\n" + text
    target.write_text("\n".join(line.rstrip() for line in text.splitlines()).rstrip() + "\n")

sources = """aes asn1parse asn1write bignum bignum_core bignum_mod bignum_mod_raw block_cipher
cipher cipher_wrap constant_time ctr_drbg ecdh ecdsa ecp ecp_curves entropy entropy_poll gcm
md oid pk pk_ecc pk_wrap pkparse pkwrite platform_util sha256 ssl_ciphersuites ssl_msg
ssl_tls ssl_tls12_server x509 x509_create x509_crt x509write x509write_crt""".split()
files = [tls / "library" / (name + ".c") for name in sources]
# Follow quoted header dependencies from the original trees.
seen = {"mbedtls_config.h"}
while files:
    src = files.pop()
    if src.name in seen:
        continue
    seen.add(src.name)
    copy(src, dest / "vendor" / src.name)
    for header in re.findall(r'^\s*#\s*include\s+"([^"]+)"', src.read_text(), re.M):
        for base in [tls / "library", tls / "include"]:
            if (base / header).is_file() and not header.startswith("psa/"):
                files.append(base / header)
                break
(dest / "vendor/psa").mkdir(exist_ok=True)
for src in (tls / "include/psa").glob("*.h"):
    copy(src, dest / "vendor/psa" / src.name)
copy(qr / "c/qrcodegen.c", dest / "vendor/qrcodegen_impl.h")
copy(qr / "c/qrcodegen.h", dest / "vendor/qrcodegen.h")
copy(tls / "LICENSE", dest / "LICENSE-MbedTLS")
(dest / "LICENSE-QR").write_text((qr / "c/qrcodegen.h").read_text().split("*/")[0].replace(" * \n"," *\n").replace("/* \n","/*\n").rstrip() + "\n */\n")
