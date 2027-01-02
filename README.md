<img src="store/icon.png" width="96" height="96" alt="">

# Audiobook Sync

Browse Audiobookshelf or BookOrbit, queue books and listen offline in Reborn on the Y2. Sign in on
the player or use a phone on the same Wi-Fi. Browse and search while books download to internal
storage or an SD card.

**1.0.0-beta.6** · [Releases](https://github.com/bratzelk/Y2AudiobookSync/releases) ·
[Install](#install-on-the-y2) · [Phone setup](#connect-with-a-phone) ·
[Build and test](#build-and-test) · [Store submission](docs/STORE.md)

| Browse | Book details | Download queue |
| --- | --- | --- |
| ![Cover Flow browser](docs/store/list.png) | ![Book and destination](docs/store/details.png) | ![Downloading and waiting books](docs/store/queue.png) |

These simulator previews use synthetic books. The [C app](store/) is the only maintained version.
Check Reborn before downloading titles you already have.

## Install on the Y2

You need **Y2Linux Beta 10.1 or later**, Reborn, Wi-Fi and a server account with download access.
Use an Audiobookshelf username and password or API key, or a BookOrbit API key with
library read and download permissions.

**Beta.6 testing status** · [Y2 test plan](Y2-TEST-PLAN.md)

- **Audiobookshelf** passed testing on a physical Y2. The latest queue controls and mid-file resume changes still need a device retest.
- **BookOrbit** has been tested in the simulator with synthetic responses. Testing on a physical Y2 with a live BookOrbit server is still pending.

**Upgrading from beta.5 or earlier?** The new app ID gives Audiobook Sync its own
login and music folder. Sign in again and check **Save books to**. Existing books stay under
`App Music/audiobookshelf-sync`. The new app cannot move or detect them. Check Reborn
before downloading the same book again. Use the old app to forget its account if needed.

1. Get `audiobook-sync-1.0.0-beta.6.zip` from the matching release’s **Assets** if
   published, or [build it locally](#build-and-test). The GitHub source archives are for developers.
2. Extract the ZIP. Copy the entire **Apps/audiobook-sync** folder into **Apps** on
   internal storage or the SD card. Check for `Apps/audiobook-sync/manifest.json`
   alongside the executable, `icon.png`, licences and `assets/setup.txt`.
   - **Wi-Fi Share** — Open the player’s share address in your browser, enter the code
     on the Y2 and open **Apps** on the chosen storage. Use **Upload a folder** to send
     the extracted `audiobook-sync` folder. Verify all seven files, including
     `setup.txt` inside `assets`, then stop sharing. If the folder upload leaves
     **Apps** empty, create `audiobook-sync`, upload the six top-level files,
     then create `assets` inside it and upload `setup.txt` there.
   - **USB** — Copy the folder, eject the player and disconnect the cable.
3. On Home, hold **Back** to open the app drawer.
   Choose **Audiobook Sync → Install**. A manual installation notice is expected.
   Check the requested permissions are **network** and **music**.
4. Downloads default to internal storage. Use **Save books to** on Home to check free space or choose the SD card.
   The player remembers this choice. You can change it when downloads have stopped.

| Home | Sign in | Storage |
| --- | --- | --- |
| ![Home](docs/store/1-home.png) | ![Sign-in methods](docs/store/2-sign-in.png) | ![Available space in the simulator](docs/store/3-storage.png) |

## Choose a server

Choose **Sign in**, then **Audiobookshelf** or **BookOrbit**. One account is active
at a time. To switch, finish the queue and choose **Forget account**.

Use HTTPS whenever possible. A hostname without a scheme uses HTTPS. For a private
IPv4 address such as `192.168.1.20:13378`, a missing scheme means HTTP. Specify
`https://` explicitly for a private IP with TLS. HTTP only works on 10.x.x.x,
172.16–31.x.x or 192.168.x.x after you approve **Use HTTP** on the player.
Anyone who can observe that traffic can read credentials, tokens and books.
The choice applies to the saved account. There is no automatic downgrade or redirect.

## Connect with a phone

1. Connect both devices to a trusted private Wi-Fi network. Select the service and choose **Connect with phone**.
   Scan the QR code on your Y2 or enter the displayed HTTPS address, including its port.
   If your scanner opens the pairing address over HTTP, the player redirects it to HTTPS.
   The sign-in form is only available over HTTPS.
2. The player creates a new self-signed certificate each time. Expect a browser warning.
   **Before entering credentials**, compare the certificate’s SHA-256 fingerprint with all four
   groups on the Y2, reading left to right across each row. Ignore case and separators.
   If they differ or your browser cannot show the fingerprint, close the tab and sign in
   on the player instead. Never install a certificate or profile for pairing.
3. Choose username and password or API key. The Y2 displays the code in two groups of three.
   Enter all six digits without spaces, then enter your server address (including any reverse
   proxy path) and credentials. Tap **Connect player**.
   Check the Y2 for the login result.

**You have 15 minutes to pair.** The screen can turn off while you fill in the form.
Wake the Y2 to see the same QR code, pairing code and fingerprint. Waking the screen
doesn’t restart the timer. Keep the app open and both devices on the same Wi-Fi.

Press **Back** to cancel. Setup also closes when the app exits, the timer runs out,
the player accepts a form or five attempts fail. If login fails, start a new session.
The player serves the form directly over private IPv4. Guest Wi-Fi may isolate the devices.

### Sign in on the player

Choose **API key** or, for Audiobookshelf, **Username and password**. Use the final server address, including the
port and proxy path if needed.
Turn the wheel to choose a character, **Select** to type, **Next** to change layouts,
**Previous** to delete, **Play** to submit or **Back** to cancel. Password and API key entry
shows only the character count. Use phone setup for characters outside the keyboard’s ASCII layouts.

## Download and listen

1. Choose **Browse libraries**, open a library, then turn the wheel to browse covers.
   Use **Next** and **Previous** to jump five positions. Turn back one step from the first cover
   for **Search** or **Clear search**. Page controls follow the last book.
   The app shows up to 128 libraries, 50 books per page and up to 50 Audiobookshelf search results. BookOrbit searches support paging.
   Audiobookshelf covers show listening time and narrator when available. Download status
   takes the narrator’s place while browsing.
2. Press **Select** to see book details, including audio format, file count, destination
   and total audio size when known. The overview shows the first series and book number
   when available. Turn the wheel forward to [read the description](docs/store/description.png), then scroll back up
   to the overview. Press **Select** from either view to add the book to the queue,
   or **Back** to return to the covers. Continue browsing while the app downloads one
   book at a time. It can hold 64 queue entries and makes room by dropping completed history.
3. Press **Play** in the cover browser or details, hold **Select** in the browser, or choose
   **Download queue** on Home. The queue opens on the active book.
4. Leave the app open while downloading. The screen can go dark. Back on Home opens the
   queue while work is pending. Holding Back exits the app and clears the in-memory queue.
5. Exit to Reborn and open **Audiobooks** once scanning finishes. Reborn handles playback
   and listening position. **Exit before removing the SD card.**

### Queue controls

| Button | In the download queue |
| --- | --- |
| **Back** | Stop the active book, even if another row is highlighted. With no active download, leave the queue. |
| **Play** | Return to the previous screen and keep downloading. |
| **Select** | Stop the highlighted active book, remove a waiting book or retry a stopped or failed book at the end of the queue. |

Stopping one book lets the next queued book start. A request already in progress may
take a moment to finish. A failed book shows the number of parts that failed to
transfer. If the app had to stop early, the number left includes any untried parts.
For a missing or full storage device, fix the storage problem before retrying.

### Reading download progress

When BookOrbit omits a part size, the queue shows the part number and bytes
received for that part. The app cannot predict total space or time in that case.
It streams unknown-size files unchanged, keeps the separate cover and skips a
nonempty matching file on retry. It cannot verify its size or add MP3 tags.

For books with known sizes, the bar, percentage and sizes cover the **whole book**. For example, if the first of
two files holds a quarter of the audio bytes, the second part starts at 25%.
The part counter shows which file is downloading. The time left is an estimate based
on the average transfer rate since this download started. It can change with Wi-Fi speed.
After ten seconds without new data, the queue shows a warning in place of the estimate.

### Resume an interrupted download

Select the stopped or failed book in the queue. After closing the app, choose the
same storage and add the book again. Completed files
with matching names and byte counts are skipped. For MP3s, the app recognises the original
size and the extra space reserved for tags (128 KiB, 512 KiB or 4,224 KiB per track).
This check cannot detect a replacement of the same size.

For known-size files larger than 1 MiB, the app saves complete 1 MiB chunks in
private storage when the server supports byte ranges. On retry it rebuilds the
file from the saved beginning and requests the remaining bytes. A change in
the reported size or revision invalidates that partial copy.

The cache holds up to four unfinished parts and 1 GiB total, subject to free
internal space, even when saving books to SD. If a limit is reached, only the
cached portion can be reused. Without a usable checkpoint, including for files
of unknown size, the interrupted file starts over. Finishing a file clears its
cached audio. **Forget account** clears all cached audio.

Reborn can show completed chapters while the rest of the book is downloading.
Missing or invalid covers do not block audio downloads.

Covers appear in the cover browser, book details and download queue. The app requests a 384-pixel
JPEG from Audiobookshelf or the audio cover from BookOrbit. JPEG and PNG covers
up to 4 MiB are saved beside the audio for Reborn. To repair a missing cover on an older
download, reopen the app with an empty queue, check the saved destination and open the book’s
details while online. Existing audio stays in place.

### MP3 titles and artwork

New MP3 downloads with a known size get ID3v2.4 tags. The book title becomes the album,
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
them again from the server, use the [offline repair tool](scripts/repair-mp3.py) on
a computer with Python 3.11 or newer. It reads one book at a time and writes verified
copies to a new folder. It never writes to the input folder.

1. Exit the app. Connect the Y2 by USB or use a local copy of its book folder under
   `App Music/audiobook-sync/Audiobooks/<author>/<book title>`. It must contain the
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

- **Network** connects to the selected server over HTTPS or approved private HTTP for authentication,
  browsing, search, covers and downloads. Requests include credentials or API key, session
  tokens, search text, pagination and library, item and file IDs as needed. Phone setup
  temporarily accepts local HTTPS connections. There is no telemetry.
- **Music** checks capacity and lists and writes files in
  `App Music/audiobook-sync/Audiobooks` on the chosen storage. Downloads may replace
  a part of a different size. The app does not request file deletion.

New downloads use `Audiobooks/<author>/<book title>` with an extra title suffix
when the folder is occupied by another book. Missing authors use `Unknown Author`.
Reborn may group books by one author as a series when series tags are absent.
Private folder ownership records remain after sign-out to prevent name collisions.

The player saves the service, server address, destination and session tokens or API key privately.
Passwords are never saved. **Forget account** clears local credentials and the storage
preference, and attempts server logout for password sessions. API keys remain valid until
revoked. Downloaded books stay on the player.

## Build and test

The app is built from C source with the [Y2Linux SDK](https://github.com/SchulzCode/Y2Linux).
The [service interface](store/shelf.h) supplies plain libraries, books and parts
to the shared browser, download queue and tag writer. [Audiobookshelf](store/audiobookshelf.c)
and [BookOrbit](store/bookorbit.c) own their endpoints and response parsing.
The BookOrbit adapter was checked against [upstream source](https://github.com/bookorbit/bookorbit/tree/432432a74c60ad8ee2b0a53db5cfb01d665eaa2c/server/src/modules)
and tested with synthetic responses. A live server test is still needed.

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
- [clang-tidy](.clang-tidy) checks all maintained app C files and their local headers
  for repeated branches, suspicious buffer sizes, loop errors and unsafe macros.
  Findings fail the build. A deliberately broken test verifies that duplicated
  branches and nested `sizeof` expressions fail. These checks run locally without
  uploading code or requiring an AI service.
- For maintained `store/*.[ch]` files, the limit is 400 physical lines per file.
  clang-tidy limits functions to a cognitive complexity score of 25, four levels of
  block nesting and an 80-line span. Split large routines by responsibility.
  The source check rejects non-overlapping copies of 100 consecutive tokens within
  or across files, ignoring comments and whitespace. It checks both exact tokens
  and copies with consistently renamed identifiers or changed numeric, string,
  character and boolean values. The latter comparison preserves literal categories,
  operators, direct call names and member names. It compares token patterns without
  resolving C types or scopes.
  The existing 20-line duplicate check also runs.
- Tests run the SDK checker, simulator with sanitizers, HTTPS pairing and transfer scenarios
  including screen-off and wake, pairing expiry, token refresh, cancellation,
  interrupted MP3 and M4B transfers, changed file revisions, failed parts,
  card faults and concurrent browsing.
- The [GitHub workflow](.github/workflows/build.yml) runs the same checks on pushes,
  pull requests, manual runs and published releases. The **y2-audiobook-sync** artifact
  contains the installer. A published release with a matching tag such as `v1.0.0-beta.6`
  triggers an upload of the matching ZIP after checks pass.

With the SDK tools on your Linux PATH, use `y2app sim store` for an interactive preview.
For the store’s standalone checks use `y2app check store`, `y2app sim store --shots pictures`
and `y2app pack store`. Direct SDK builds go to `store/build/`.

## Store submission

Track [issue #371](https://github.com/SchulzCode/Y2Reborn/issues/371) and
[review #372](https://github.com/SchulzCode/Y2Reborn/pull/372). See the
[device checklist](docs/STORE.md). The [SHA-1 mirror](https://github.com/bratzelk/Y2AudiobookSync-store)
carries the same store files for the review bot. Pin the tested mirror commit in the issue.
Use `store` for the folder and MIT for the licence. The store builds from source.
Keep the installer ZIP and generated archives out of the submission folder.

## Licence

[MIT](store/LICENSE) for the app. See [source and dependency notes](docs/SOURCES.md) for
Mbed TLS, QR encoding, licences and the source import procedure.
