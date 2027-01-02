# Audiobook Sync submission

Use the [submission guide](https://schulzcode.github.io/Y2Reborn/apps/submit.html)
and [store rules](https://github.com/SchulzCode/Y2Reborn/blob/main/docs/APP-STORE.md).
Submit the [store folder](../store/) containing the C application and its bundled source.
See the [licence notes](SOURCES.md).

## Device checks for review

Test **1.0.0-beta.6**. Record the Y2Linux and Reborn versions, build version, storage tested and any failures.
Keep server addresses, credentials and real library data out of public screenshots and logs.

- [ ] Install **Audiobook Sync** on Beta 10.1 or later. Check the two permission prompts.
- [ ] Test both services separately. Verify BookOrbit API key sign-in, search, a
      multipart manifest, an unknown size and cover art on a real server.
- [ ] Confirm private HTTP defaults to Cancel. Approve it only on a trusted LAN.
      Check that a public HTTP address is rejected.
- [ ] Download an untagged M4B. Check the author in Reborn and try a duplicate title.
- [ ] Download a long book with the screen dark. Interrupt Wi-Fi mid-part,
      reconnect and retry. Check completed parts remain and no partial file is played.
- [ ] Try an invalid login, then valid credentials. Check the secret stays masked.
      Reopen the app and confirm the account is remembered.
- [ ] Pair over private Wi-Fi. Check the fingerprint and wrong-code response. Let the
      display turn off, then wake it and verify the QR code, code and fingerprint are unchanged.
- [ ] Submit valid credentials from the phone while the Y2 screen is dark. Wake the
      player and confirm sign-in succeeded.
- [ ] In separate sessions, check that Back cancels setup and that the original 15-minute
      deadline still applies after waking. Confirm the old form no longer works.
- [ ] On a fresh install, browse covers, turn back from the first cover to search,
      then download a book to internal storage without a destination prompt and exit.
      Check that covers glide smoothly in both directions during a download. Reverse the wheel
      quickly and press Select mid-glide. Confirm the book matches the displayed title.
      Check Reborn discovers it under Audiobooks and plays it with Wi-Fi off.
- [ ] Download an MP3 book with an incorrect source album and check its book title,
      author, chapter order and embedded artwork in Reborn. Include a part over 8 MiB.
      Reopen it and confirm the new tags do not trigger another download.
- [ ] Choose the SD card and download a multipart book. Check the free space display.
      Browse another library while it downloads. Check artwork and the missing-cover
      fallback in the cover browser, details and queue. Verify the cover in Reborn after scanning.
      Add a second book, open the queue with Play, and remove the waiting entry.
      Check that the book percentage carries over between parts, the part counter
      advances and a time estimate appears during a longer transfer.
      Let the display sleep and wake it again. Press Play to leave the queue without
      stopping, then reopen it and press Back to stop the active book.
- [ ] Reopen, confirm **Save books to** still shows SD card and download the same title. Confirm completed parts are skipped and
      their sizes count toward the whole-book progress bar.
      Verify chapter order, playback and position after reopening in Reborn.
- [ ] Exit before removing the card. Reopen without the card and check the error.
      Confirm no files are silently redirected to internal storage.
- [ ] Forget the account, check downloaded files remain, then test API key login.

## Submission

Update [#371](https://github.com/SchulzCode/Y2Reborn/issues/371) with the SHA-1 mirror commit for [#372](https://github.com/SchulzCode/Y2Reborn/pull/372).
Check that the folder is visible at that revision. The form and follow-up comments are public.

| Field | Value |
| --- | --- |
| Title | App: Audiobook Sync |
| Repository | https://github.com/bratzelk/Y2AudiobookSync-store |
| Commit or tag | Use the published mirror commit for the exact build under review |
| Folder | `store` |
| Licence | MIT |

### What does it do, and why does it need its permissions?

Audiobook Sync browses and searches a personal Audiobookshelf or BookOrbit library and downloads
selected books for offline listening in Reborn. The owner selects internal storage or an SD card.
Completed parts are skipped. Known-size files with byte-range support can resume
from complete 1 MiB chunks cached privately on the player.

**Network** connects to the owner’s configured server using HTTPS by default for hostnames.
HTTP is available only for private IPv4 addresses after the player warns that the login
will travel unencrypted and the owner explicitly agrees. Bare private IPs use this prompt.
BookOrbit uses an API key and a POST request for library queries.
Audiobookshelf uses an API key or username and password with rotating session tokens.
The app sends the library, item and file identifiers,
search text and pagination parameters needed to browse, fetch cover art and download. It stores tokens
or an API key privately on the player and never saves the password. There is no telemetry.

Optional phone setup serves a temporary HTTPS form on the player’s private IPv4 address.
The phone sends the one-time pairing code, server address and credentials directly to the player.
The local listener stays active with the screen off for up to 15 minutes from startup.
It closes on an accepted form, five rejected attempts, Back or app exit.
There is no relay or external setup service. The player displays the certificate fingerprint.

**Music** checks available space, lists the app’s own files and saves audio and covers in its own
Audiobooks folder. It skips completed parts of the expected size and can replace a part
of a different size. Known-size MP3 copies receive book, author and track metadata plus
embedded cover artwork when available. The app leaves server files unchanged.
It does not delete files or play audio.

The app is MIT licensed. Bundled Mbed TLS source uses the Apache 2.0 option and Nayuki’s
QR encoder is MIT licensed. Both licence notices ship with the app.

### Updates

Confirm the rights declaration personally. Submit source only. Keep the app ID
`audiobook-sync` for updates, increase the manifest version and use the same GitHub
account. If automated review requests fixes, edit the issue’s revision or comment
`/check` after publishing the fix.
