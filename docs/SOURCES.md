# Source and dependency notes

The maintained [C application](../store/) uses the public Y2Linux SDK. The SDK supplies the
display, input, HTTP client, image decoding, private data and music storage functions.
The phone form in `store/assets/setup.txt` comes from this project's earlier phone setup page.

## Bundled source

- [Mbed TLS 3.6.8](https://github.com/Mbed-TLS/mbedtls/tree/82e69999f91126589a28b70dd75b69fbcabe2711)
  provides the local pairing server with TLS 1.2, an ephemeral P-256 identity, certificate
  generation and SHA-256. Distributed under the Apache 2.0 option in
  [LICENSE-MbedTLS](../store/LICENSE-MbedTLS). The 3.6 branch reaches the end of its
  announced support window on 28 March 2027. Review upstream security releases and plan
  the migration before then.
- [Nayuki QR Code generator 1.8.0](https://github.com/nayuki/QR-Code-generator/tree/720f62bddb7226106071d4728c292cb1df519ceb/c)
  encodes the local HTTPS address. [MIT licence](../store/LICENSE-QR).
  SDKs that supply `qrcodegen.h` link their own encoder. For older SDKs, `store/qr.c`
  includes the unchanged encoder source imported as `vendor/qrcodegen_impl.h` so the
  recursive SDK build never compiles it twice. The standalone phone test links the
  bundled copy because it runs outside the SDK build.

The SDK compiles all C sources without custom include paths. [The importer](../scripts/vendor.py)
copies selected Mbed TLS translation units and headers, adjusts include paths and normalises
trailing whitespace. The project-owned [configuration](../store/vendor/mbedtls_config.h)
selects the TLS server features. The SDK packages both dependency notices with the app.

To reproduce the source, check out the exact commits linked above in clean directories and run
`python3 scripts/vendor.py /path/to/mbedtls /path/to/QR-Code-generator` from this repository.
Run `python3 scripts/check-source.py` to compare with the reviewed hashes. For upgrades, review
the release notes, licence, changed source list and local configuration before changing pins or
hashes. Re-run the Docker checks and device pairing test. Hash verification detects changed files
and does not check for newly published vulnerabilities.

## Development tools

Debian Bookworm's clang-tidy-14 matches the Clang major version used for formatting
and static analysis. It runs only during development and CI. The SDK and vendored
headers use the existing system include paths. No lint tooling ships in the app.
