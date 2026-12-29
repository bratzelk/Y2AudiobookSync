# Y2Audiobookshelf — 0.5 Beta

A native Audiobookshelf client for the Y2 digital audio player running Y2Linux.

Queue several books, keep browsing while they download and listen offline in Reborn.
The interface uses Reborn’s keyboard, cover art and click-wheel controls.

[Download from GitHub Releases](https://github.com/bratzelk/Y2Audiobookshelf/releases) · [Install](#install-on-your-y2) · [Sign in](#sign-in) · [Build from source](#build-and-test)

## Screenshots

| Sign-in options | Phone setup |
| --- | --- |
| ![Choose phone setup, username and password, or an API key](docs/sign-in.png) | ![Player showing the pairing QR code, certificate fingerprint and one-time code](docs/phone.png) |

These are app previews with sample data. **Scan the code on your own player.** The example above will not pair your device.

![Book details, browsing and download queue with sample data](docs/queue.png)

## Install on your Y2

You’ll need [Y2Linux Beta 9.3.80 or later](https://github.com/SchulzCode/Y2Linux/blob/main/docs/APPS.md),
Reborn, Wi-Fi and an Audiobookshelf account on an HTTPS server.

**Only install a build you trust.** This [program interface 2](https://github.com/SchulzCode/Y2Linux/blob/main/docs/developer/PROGRAMS.md)
app runs as root. Saving books to shared storage requires write access. Full access lets the app change any file on the player.

1. **Download the player ZIP.** Open [Releases](https://github.com/bratzelk/Y2Audiobookshelf/releases),
   choose a version and expand **Assets**. Look for `Audiobookshelf-<version>-Y2.zip`,
   for example `Audiobookshelf-0.5.0-beta.3-Y2.zip`. Skip both **Source code** archives.
   If no release is listed, there’s no published installer yet. If a release has just
   appeared, the ZIP may still be building. You can also [build it locally](#build-and-test).
2. **Extract the ZIP** on your computer. Open the extracted **Apps** folder.
3. **Copy the entire audiobookshelf folder** over USB into **Apps** on the player’s
   Internal Storage or SD card. Create **Apps** if needed. Check the layout below
   to avoid nesting two **Apps** folders.
4. **Eject the player** and disconnect USB transfer. On the Y2, choose
   **Home → Apps → Audiobookshelf → Install**. Open Audiobookshelf.

```text
Internal Storage or SD card
└── Apps
    └── audiobookshelf
        ├── manifest.json
        ├── audiobookshelf
        └── licence files
```

**App missing?** Check for `Apps/audiobookshelf/manifest.json` on the player.
If the app returns to Home, use Wi-Fi Share to check Internal Storage for
`Audiobookshelf-error-<number>.txt`. It records the version and failure stage only.
Failures before the executable starts or abrupt termination may leave no report.

## Sign in

Connect the Y2 to Wi-Fi in Settings. Use the full HTTPS server address, including
any reverse proxy prefix, for example `https://books.example.org/audiobookshelf`.

- **Connect with phone** lets you enter either type of credential on your phone. Follow the steps below.
- **Enter username & password** or **Enter API key** opens the [player keyboard](#controls-and-artwork).
  Enter the server address first. Hold Select to submit each field.

### Connect with phone

1. On a trusted private Wi-Fi network, scan the QR code with your phone. Alternatively,
   open the displayed address with **https://** and include the port.
2. The player creates a new self-signed certificate for each setup. Expect a browser
   warning. In the browser's certificate details, compare the full SHA-256 fingerprint
   with all four lines on the player before entering anything. Ignore case and separators.
   If it differs or your browser cannot show the fingerprint, close the tab and use
   manual entry. Never install a certificate or trust profile for this.
3. Choose **Username and password** or **API key**, enter the six-digit pairing code,
   server URL and credentials, then tap **Connect player**. Check the Y2 for the result.
   The code and QR address are temporary. Back or Select cancels. Setup closes after one
   accepted form, five rejected forms, sleep or three minutes. Start again if login fails.

The phone sends the form to the player over HTTPS. The player checks credentials directly
with Audiobookshelf. The browser does not need internet access or any external scripts.
Private IPv4 connectivity between the devices is required. Guest Wi-Fi may block this.

The player's private account file stores the server and either a username and rotating
session tokens or the API key itself. Passwords are never saved by the player. Protect
access to the player and its data. Existing sessions survive upgrades. To try a different
sign-in method, choose **Forget account** first.

## Download and listen offline

1. Choose **Browse Libraries**, open a library and select a book. **Add to Queue** returns to the list.
   Keep browsing or searching and add more books. The app downloads one at a time in the order added.
2. Hold Select while browsing to open **Download Queue**, or choose it on the account or book page.
   Select a waiting book to remove it. Select a failed book to retry at the end of the queue.
   Other downloads continue after a book fails. Open that book from the library to see the error.
3. After downloads finish, press Back from the account screen to exit. With Reborn as your home,
   exiting starts Reborn and scans all new books together. If you use another home, open Reborn
   to start the scan. Open **Audiobooks** when the scan finishes.

Downloads continue with the screen off while Audiobookshelf is running. Back at the account screen
opens the queue while work is pending. Holding Back forces the app to close and clears unfinished
work. Add interrupted books again to restart them. Completed downloads stay on the player.

Books are saved under **Audiobooks** in the internal music directory, even when the app is installed from
an SD card. Playback and listening position stay in Reborn.

## Controls and artwork

Turn the wheel to browse. Select opens a row. Back goes up one page or exits at the account screen.
On Reborn's keyboard, Previous and Next move left and right. Back and Play move up and down.
Select types a key. Hold Select to submit, or choose the on-screen Cancel key to cancel.
Y2Linux reserves holding Back for leaving the app.

The book list and details use Reborn's default appearance. The app loads covers for visible books
and uses Reborn's installed media library to decode them. A missing or unreadable cover leaves the
book available to download.

**Forget account** removes the local credentials and attempts server logout for password
sessions. API keys remain valid on the server until revoked there. Downloads stay on the player.

## Build and test

This repository contains the Reborn source dependencies. A separate Y2Reborn checkout
is unnecessary. See [source and licence notes](docs/SOURCES.md) for provenance.

GitHub Actions runs `scripts/lint.sh` before `scripts/test.sh` on pushes, pull requests,
manual builds and published releases. Lint checks formatting, workspace Clippy,
unused dependencies, RustSec advisories, licences, sources and duplicate Rust/C
blocks (20 lines and 100 tokens). The standalone client also denies Clippy pedantic
warnings and selected restrictions in `Cargo.toml`.

Run both checks from the repository root in a disposable Linux container.
The installer downloads checksum-verified Linux tools. The lint script uses
npx for jscpd and needs network access for the advisory database.

```sh
docker run --rm -v "$PWD:/src:ro" -w /src -e CARGO_TARGET_DIR=/tmp/build \
  rust:1.99.1-trixie sh -ec 'scripts/debian-deps.sh test &&
    scripts/install-lint-tools.sh && scripts/lint.sh && scripts/test.sh'
```

To build the ARMv7 hard-float ZIP on macOS or Linux with Docker, run

```sh
mkdir -p out
docker run --rm -v "$PWD:/src:ro" -v "$PWD/out:/src/out" -w /src \
  -e CARGO_TARGET_DIR=/tmp/build rust:1.99.1-bookworm \
  sh -ec 'scripts/debian-deps.sh arm && scripts/build-arm.sh'
```

The installer is written to `out/Audiobookshelf-0.5.0-beta.3-Y2.zip`. Copy only its extracted
app folder to the player. The ZIP, Cargo build directory and local session files are ignored by Git.

For a Y2Linux Buildroot toolchain, set the target compiler, archiver, linker and
pkg-config environment, then run `scripts/package.sh`. The sysroot needs libdrm,
GBM, EGL, GLESv2, libblkid and D-Bus development files. The player needs curl,
trusted CA certificates and Reborn’s installed libreborn_media.so for artwork.

## Releases

The [workflow](.github/workflows/build.yml) builds a ZIP on pushes, pull requests
and manual runs. The **y2-audiobookshelf** Actions artifact contains the player ZIP.
These runs do not create a release.

To publish an installer, check that `Cargo.toml`, `Cargo.lock` and `manifest.json`
agree on the version. Publish a GitHub release from the matching commit with a tag
such as `v0.5.0-beta.3`. Publishing triggers a fresh build. After both the test and
package jobs pass, the release job uploads the matching ZIP to **Assets**.
Check that the player ZIP appears before sharing the release link.

## Licence

[MIT](LICENSE). See also the [Reborn licence](LICENSE-Reborn) and
[Open Sans licence](assets/fonts/OpenSans-OFL.txt).
