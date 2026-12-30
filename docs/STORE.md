# Audiobookshelf Sync submission

Use the [submission guide](https://schulzcode.github.io/Y2Reborn/apps/submit.html)
and [store rules](https://github.com/SchulzCode/Y2Reborn/blob/main/docs/APP-STORE.md).
Submit the [store folder](../store/) containing the C application and its bundled source.
See the [licence notes](SOURCES.md).

## Device test before submission

Test **1.0.0-beta.5**. Record the Y2Linux and Reborn versions, build version, storage tested and any failures.
Keep server addresses, credentials and real library data out of public screenshots and logs.

- [ ] Install **Audiobookshelf Sync** on Beta 10.1 or later. Check the two permission prompts.
- [ ] Try an invalid login, then valid credentials. Check the secret stays masked.
      Reopen the app and confirm the account is remembered.
- [ ] Pair over private Wi-Fi. Check the fingerprint and wrong-code response. Let the
      display turn off, then wake it and verify the QR code, code and fingerprint are unchanged.
- [ ] Submit valid credentials from the phone while the Y2 screen is dark. Wake the
      player and confirm sign-in succeeded.
- [ ] In separate sessions, check that Back cancels setup and that the original 15-minute
      deadline still applies after waking. Confirm the old form no longer works.
- [ ] Choose internal storage, browse and search, download a book and exit.
      Check Reborn discovers it under Audiobooks and plays it with Wi-Fi off.
- [ ] Download an MP3 book with an incorrect source album and check its book title,
      author, chapter order and embedded artwork in Reborn. Include a part over 8 MiB.
      Reopen it and confirm the new tags do not trigger another download.
- [ ] Choose the SD card and download a multipart book. Check the free space display.
      Browse another library while it downloads. Check artwork and the missing-cover
      fallback in the book list, details and queue. Verify the cover in Reborn after scanning.
      Add a second book, open the queue with Play, and remove the waiting entry.
      Check that the book percentage carries over between parts, the part counter
      advances and a time estimate appears during a longer transfer.
      Let the display sleep and wake it again. Select the active entry to stop it.
- [ ] Reopen and download the same title. Confirm completed parts are skipped and
      their sizes count toward the whole-book progress bar.
      Verify chapter order, playback and position after reopening in Reborn.
- [ ] Exit before removing the card. Reopen without the card and check the error.
      Confirm no files are silently redirected to internal storage.
- [ ] Forget the account, check downloaded files remain, then test API key login.

## Submission draft

After the device test, publish the reviewed source and pin the exact tested revision in
the [GitHub form](https://github.com/SchulzCode/Y2Reborn/issues/new?template=11-app.yml).
Check that the folder is visible at that revision. The form and follow-up comments are public.

| Field | Value |
| --- | --- |
| Title | App: Audiobookshelf Sync |
| Repository | https://github.com/bratzelk/Y2Audiobookshelf |
| Commit or tag | Replace with the published commit SHA tested on the player |
| Folder | `store` |
| Licence | MIT |

### What does it do, and why does it need its permissions?

Audiobookshelf Sync browses and searches a personal Audiobookshelf library and downloads
selected books for offline listening in Reborn. The owner selects internal storage or an SD card.
Interrupted downloads can resume at file boundaries.

**Network** connects to the owner’s configured Audiobookshelf HTTPS endpoint.
It sends the username and password at login or an API key for authentication, session
tokens for authenticated requests and renewal, and the library, item and file identifiers,
search text and pagination parameters needed to browse, fetch cover art and download. It stores tokens
or an API key privately on the player and never saves the password. There is no telemetry.

Optional phone setup serves a temporary HTTPS form on the player’s private IPv4 address.
The phone sends the one-time pairing code, server address and credentials directly to the player.
The local listener stays active with the screen off for up to 15 minutes from startup.
It closes on an accepted form, five rejected attempts, Back or app exit.
There is no relay or external setup service. The player displays the certificate fingerprint.

**Music** checks available space, lists the app’s own files and saves audio and covers in its own
Audiobooks folder. It skips completed parts of the expected size and can replace a part
of a different size. New MP3 copies receive book, author and track metadata plus
embedded cover artwork when available. The app leaves server files unchanged.
It does not delete files or play audio.

The app is MIT licensed. Bundled Mbed TLS source uses the Apache 2.0 option and Nayuki’s
QR encoder is MIT licensed. Both licence notices ship with the app.

### Before opening the issue

Confirm the rights declaration personally. Submit source only. Keep the app ID
`audiobookshelf-sync` for updates, increase the manifest version and use the same GitHub
account. If automated review requests fixes, update the issue’s revision and comment
`/check` after publishing the fix.
