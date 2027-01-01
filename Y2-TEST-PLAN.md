# Test Audiobook Sync on a real Y2

## Results for 1.0.0-beta.6

- **Audiobookshelf** passed testing on a physical Y2.
- **BookOrbit** has been tested in the simulator with synthetic responses. Testing on a physical Y2 with a live BookOrbit server is still pending.

Use the checklist below for each new run. Record the service, app version, Y2Linux version, Reborn version and storage used. Tick each pass. Mark anything you can't test as **Skipped**.

## Install

- [ ] Extract `audiobook-sync-1.0.0-beta.6.zip`. Use Wi-Fi Share or USB to copy the entire `Apps/audiobook-sync` folder into **Apps** on internal storage. Stop sharing or eject USB.
- [ ] From Home, hold **Back** and choose **Audiobook Sync → Install**. Check that it requests only **network** and **music**.
- [ ] Open **Save books to**. Check free space and choose internal storage.

Upgrading from beta.5? Sign in again. Older downloads stay in the old app’s folder. Pick fresh test books so you can tell which copy Reborn plays.

## Pair with a phone

- [ ] Put both devices on the same trusted Wi-Fi. Choose **Sign in → Audiobookshelf → Connect with phone**. Scan the QR code and [verify the certificate fingerprint](README.md#connect-with-a-phone) before entering credentials.
- [ ] Try one wrong pairing code. Confirm it fails and the setup screen stays open.
- [ ] Let the Y2 screen turn off. Wake it and check that the QR code, pairing code and fingerprint are unchanged.
- [ ] Let the screen turn off again. Submit the correct code and login from the phone within 15 minutes. Wake the Y2 and check that you can browse libraries.
- [ ] Exit and reopen the app. Confirm it remembers the account and storage.

## Download a long multipart book

- [ ] Search for an MP3 book with cover art and several large parts. Check the title, author and cover in the list and details. Choose **Add to queue**.
- [ ] Keep browsing. Queue a second book, press **Play** to open the queue and select the waiting book to remove it. The first book should keep downloading.
- [ ] Check the cover, part number, total parts, bytes, overall percentage and estimated time left. The percentage should carry over when the next part starts.
- [ ] Leave the app open with the screen dark for several minutes. Wake it and check that the download advanced or finished.

## Interrupt Wi-Fi and retry

- [ ] During a multipart download, wait for one part to finish. Disconnect the Y2 from Wi-Fi mid-part, for example by turning off a test hotspot. Keep the app open.
- [ ] Wait for the queue to report a stall or failure. Reconnect. If the book failed, select it in **Download queue** to retry.
- [ ] Check the failed part count against the number of failed transfers. Confirm completed parts are skipped and the final book has no duplicate chapters.
- [ ] Start a large MP3 or M4B with a known size and byte-range support. Press **Play** in the queue to browse, then reopen the queue and verify the download continued.
- [ ] After several MiB, press **Back** in the queue. Check that the book stops and **Select** retries it. Repeat after closing and reopening the app by adding the same book again.
- [ ] With enough internal space, verify the saved progress returns. If you have server logs, check that the next audio request starts at a nonzero byte offset.

## Listen offline

- [ ] Exit the app, let Reborn scan and turn Wi-Fi off. Open **Audiobooks**. Check title, author, cover and chapter order. Play across a part boundary, then reopen the book and check your listening position.
- [ ] Reconnect and open the same book in Audiobook Sync. It should show **Downloaded** without fetching the audio again.
- [ ] With the queue empty, choose **Forget account**. Check that the books still play in Reborn.

## Additional checks

- [ ] **Manual login** — Try a wrong password, then a valid one. Check that secrets stay masked. Forget the account and try an Audiobookshelf API key.
- [ ] **Pairing limits** — In separate sessions, cancel with **Back** and let pairing expire after 15 minutes. Check that the old phone form stops working each time.
- [ ] **Private HTTP** — On a trusted network, enter a private server IP without a scheme. Check the unencrypted login warning defaults to **Cancel**. With dummy credentials, confirm `http://example.org` is rejected.
- [ ] **BookOrbit** — Forget the previous account and sign in with a BookOrbit API key. Search, download and play a book offline. If a part has no reported size, expect part number and bytes received instead of a percentage or ETA.
- [ ] **Author folders** — Download an untagged M4B. Check that Reborn shows the author’s name. If available, download two different books with identical titles and authors and check that both survive.
- [ ] **SD card** — Select the card and download a book. Exit before removing the card. Reopen without it and try another download. Expect a storage warning and no silent switch to internal storage.

For each failure, note the step, expected result, actual result and whether it repeats. Keep credentials, pairing codes, server addresses and personal library details out of shared reports.
