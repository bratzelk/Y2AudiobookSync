<img src="store/icon.png" width="96" height="96" alt="">

# Audiobookshelf Sync

Browse your Audiobookshelf server, queue books and listen offline in Reborn on the Y2. Sign in on
the player or use a phone on the same Wi-Fi. Browse and search while books download to internal
storage or an SD card.

**1.0.0-beta.5** · [Releases](https://github.com/bratzelk/Y2Audiobookshelf/releases) ·
[Install](#install-on-the-y2) · [Phone setup](#connect-with-a-phone) ·
[Build and test](#build-and-test) · [Store submission](docs/STORE.md)

| Browse | Book details | Download queue |
| --- | --- | --- |
| ![Book list with cover and fallback](docs/store/list.png) | ![Book and destination](docs/store/details.png) | ![Downloading and waiting books](docs/store/queue.png) |

These simulator previews use synthetic books. The [C app](store/) is the only maintained version.
Check Reborn before downloading titles you already have.

## Install on the Y2

You need **Y2Linux Beta 10.1 or later**, Reborn, Wi-Fi and an Audiobookshelf account with
download access on an HTTPS server. This beta is awaiting device testing before submission.

1. Get `audiobookshelf-sync-1.0.0-beta.5.zip` from the matching release’s **Assets** if
   published, or [build it locally](#build-and-test). The GitHub source archives are for developers.
2. Extract the ZIP. Copy the entire **Apps/audiobookshelf-sync** folder into **Apps** on
   internal storage or the SD card. Check for `Apps/audiobookshelf-sync/manifest.json`
   alongside the executable, `icon.png`, licences and `assets/setup.txt`.
   - **Wi-Fi Share** — Open the player’s share address in your browser, enter the code
     on the Y2 and open **Apps** on the chosen storage. Use **Upload a folder** to send
     the extracted `audiobookshelf-sync` folder. Verify all seven files, including
     `setup.txt` inside `assets`, then stop sharing. If the folder upload leaves
     **Apps** empty, create `audiobookshelf-sync`, upload the six top-level files,
     then create `assets` inside it and upload `setup.txt` there.
   - **USB** — Copy the folder, eject the player and disconnect the cable.
3. On Home, hold **Back** to open the app drawer.
   Choose **Audiobookshelf Sync → Install**. A manual installation notice is expected.
   Check the requested permissions are **network** and **music**.
4. Open the app. Choose **Save books to**, check free space and select your destination.
   The player remembers this choice. You can change it when downloads have stopped.

| Home | Sign in | Storage |
| --- | --- | --- |
| ![Home](docs/store/1-home.png) | ![Sign-in methods](docs/store/2-sign-in.png) | ![Available space in the simulator](docs/store/3-storage.png) |

## Connect with a phone

1. Connect both devices to a trusted private Wi-Fi network. Choose **Sign in → Connect with phone**.
   Scan the QR code on your Y2 or enter the displayed HTTPS address, including its port.
2. The player creates a new self-signed certificate each time. Expect a browser warning.
   **Before entering credentials**, compare the certificate’s SHA-256 fingerprint with all four
   groups on the Y2, reading left to right across each row. Ignore case and separators.
   If they differ or your browser cannot show the fingerprint, close the tab and sign in
   on the player instead. Never install a certificate or profile for pairing.
3. Choose username and password or API key. Enter the six-digit pairing code, full HTTPS
   server address including any reverse proxy path, and credentials. Tap **Connect player**.
   Check the Y2 for the login result.

**You have 15 minutes to pair.** The screen can turn off while you fill in the form.
Wake the Y2 to see the same QR code, pairing code and fingerprint. Waking the screen
doesn’t restart the timer. Keep the app open and both devices on the same Wi-Fi.

Press **Back** to cancel. Setup also closes when the app exits, the timer runs out,
the player accepts a form or five attempts fail. If login fails, start a new session.
The player serves the form directly over private IPv4. Guest Wi-Fi may isolate the devices.

### Sign in on the player

Choose **Username and password** or **API key**. Use the final server address, including the
port and proxy path if needed. The app adds `https://` when omitted and refuses redirects.
Turn the wheel to choose a character, **Select** to type, **Next** to change layouts,
**Previous** to delete, **Play** to submit or **Back** to cancel. Password and API key entry
shows only the character count. Use phone setup for characters outside the keyboard’s ASCII layouts.

## Download and listen

1. Choose **Browse libraries**, open a library, then search or browse by title.
   The app shows up to 128 libraries, 50 books per page and the first 50 search results.
2. Open a book and choose **Add to queue**. Continue browsing while the app downloads one
   book at a time. It can hold 64 queue entries and makes room by dropping completed history.
3. Press **Play** in the book list or details, hold **Select** in the list, or choose
   **Download queue** on Home. The queue opens on the active book. Select a waiting
   book to remove it, an active book to stop it, or a failed or stopped book to retry
   at the end of the queue. Back returns to browsing.
4. Leave the app open while downloading. The screen can go dark. Back on Home opens the
   queue while work is pending. Holding Back exits the app and clears the in-memory queue.
5. Exit to Reborn and open **Audiobooks** once scanning finishes. Reborn handles playback
   and listening position. **Exit before removing the SD card.**

### Reading download progress

The bar, percentage and sizes cover the **whole book**. For example, if the first of
two files holds a quarter of the audio bytes, the second part starts at 25%.
The part counter shows which file is downloading. The time left is an estimate based
on the average transfer rate since this download started. It can change with Wi-Fi speed.
After ten seconds without new data, the queue shows a warning in place of the estimate.

To resume after closing the app, select the same storage and book again. Completed files
with matching names and byte counts are skipped. For MP3s, the app recognises the original
size and the extra space reserved for tags (128 KiB, 512 KiB or 4,224 KiB per track).
This is a size check, so it cannot detect different audio with a matching size. The interrupted file starts again. A partial book can appear in Reborn until
the remaining chapters arrive. Missing or invalid covers do not block audio downloads.

Covers appear in the book list, book details and download queue. The app requests a 384-pixel
JPEG and saves the cover beside the audio for Reborn. To repair a missing cover on an older
download, reopen the app with an empty queue, select the same storage and open the book’s
details while online. Existing audio stays in place.

### MP3 titles and artwork

Starting with beta.5, new MP3 downloads get ID3v2.4 tags. The book title becomes the album,
the author becomes the artist and album artist, and each track gets its part number and
a chapter title when available. The app embeds the downloaded cover in each MP3 and
keeps a separate cover file. It replaces the source ID3v2 tag on the player copy, so
unrelated tags may be lost. Audio is copied without re-encoding. The server stays unchanged.
Other audio formats keep their original metadata.

Large MP3s require HTTP byte ranges through the server and any reverse proxy. If a download
fails, check that the proxy forwards the Range header and returns partial responses.
Progress measures source audio bytes and excludes the added tags.

### Repair previously downloaded MP3s

Opening an older book can restore a missing cover file, but the Y2 music permission only
exposes existing file names and sizes. To embed artwork in existing tracks without fetching
them again from Audiobookshelf, use the [offline repair tool](scripts/repair-mp3.py) on
a computer with Python 3.11 or newer. It reads one book at a time and writes verified
copies to a new folder. It never writes to the input folder.

1. Exit the app. Connect the Y2 by USB or use a local copy of its book folder under
   `App Music/audiobookshelf-sync/Audiobooks/<id>/<book title>`. It must contain the
   numbered MP3s and `cover.jpg` or `cover.png`.
2. From the repository root, substitute the actual folder and author below. Use
   `--title "Book title"` if the folder name is incomplete.

```sh
python3 -m venv out/tag-tools
out/tag-tools/bin/python -m pip install mutagen==1.47.0
out/tag-tools/bin/python scripts/repair-mp3.py "/path/to/Book title" \
  "out/repaired/Book title" --author "Author name"
```

3. Keep a backup of the originals. After verification, replace the numbered MP3s in the
   same book folder on the Y2. Avoid adding duplicate tracks. Eject USB or stop Wi-Fi
   Share and let Reborn scan the library. The tool preserves chapter titles and checks
   that every byte after the original ID3v2 header is unchanged.

## Permissions and privacy

- **Network** connects to the configured Audiobookshelf HTTPS server for authentication,
  browsing, search, covers and downloads. Requests include credentials or API key, session
  tokens, search text, pagination and library, item and file IDs as needed. Phone setup
  temporarily accepts local HTTPS connections. There is no telemetry.
- **Music** checks capacity and lists and writes files in
  `App Music/audiobookshelf-sync/Audiobooks` on the chosen storage. Downloads may replace
  a part of a different size. The app does not request file deletion.

The player saves the server address, destination and session tokens or API key privately.
Passwords are never saved. **Forget account** clears local credentials and the storage
preference, and attempts server logout for password sessions. API keys remain valid until
revoked. Downloaded books stay on the player.

## Build and test

The app is built from C source with the [Y2Linux SDK](https://github.com/SchulzCode/Y2Linux).
With Docker installed, run from this repository root using the revision pinned in CI.

```sh
git clone https://github.com/SchulzCode/Y2Linux.git ../Y2Linux
git -C ../Y2Linux checkout c33bb685e65071234fbb82aaa10c1e25bee79b85
Y2_SDK="$PWD/../Y2Linux/sdk" scripts/store-docker.sh
```

For an existing checkout, point `Y2_SDK` at its `sdk` directory. The disposable Debian
container runs [lint](scripts/lint.sh) and [tests](scripts/test.sh). It writes the ARM
installer ZIP, compressed store archive and previews to `out/store/`. The test certificate
is trusted only in that container. Tests use synthetic data and a local HTTPS server.

- Lint checks formatting, native and ARMv7 compiler warnings, GCC and Clang static
  analysis, Cppcheck, ShellCheck, duplicate blocks, unsafe calls, permissions and dependency hashes.
- Tests run the SDK checker, simulator with sanitizers, HTTPS pairing and transfer scenarios
  including screen-off and wake, pairing expiry, token refresh, cancellation,
  interrupted downloads, card faults and concurrent browsing.
- The [GitHub workflow](.github/workflows/build.yml) runs the same checks on pushes,
  pull requests, manual runs and published releases. The **y2-audiobookshelf** artifact
  contains the installer. A published release with a matching tag such as `v1.0.0-beta.5`
  triggers an upload of the matching ZIP after checks pass.

With the SDK tools on your Linux PATH, use `y2app sim store` for an interactive preview.
For the store’s standalone checks use `y2app check store`, `y2app sim store --shots pictures`
and `y2app pack store`. Direct SDK builds go to `store/build/`.

## Store submission

Use the [device checklist and submission draft](docs/STORE.md) before opening the
[public submission form](https://github.com/SchulzCode/Y2Reborn/issues/new?template=11-app.yml).
After testing, publish the exact source you tested and enter its commit or tag.
Use `store` for the folder and MIT for the licence. The store builds from source.
Keep the installer ZIP and generated archives out of the submission folder.

## Licence

[MIT](store/LICENSE) for the app. See [source and dependency notes](docs/SOURCES.md) for
Mbed TLS, QR encoding, licences and the source import procedure.
