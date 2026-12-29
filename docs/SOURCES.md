# Source and licence notes

The application in `src/` was extracted from the Audiobookshelf feature branch of
[Kim's Y2Reborn fork](https://github.com/bratzelk/Y2Reborn). The source snapshot
includes local changes on top of `bfc9b3a0a300ec8b9c7ead2aa18c3eb3130ae360`,
including the download queue, session coordination and standalone build options.
Those changes are included here so a build does not need a sibling checkout.

- The six `crates/reborn-*` library sources, graphics assets, cover fixtures,
  preview renderer and skin test data derive from [Y2Reborn](https://github.com/SchulzCode/Y2Reborn).
  Preserve [the contributors' MIT notice](../LICENSE-Reborn) when distributing the app.
- Phone setup links vendored OpenSSL for HTTPS. Ship [its licence](../LICENSE-OpenSSL) with the installer.
- The Open Sans font licence is in [OpenSans-OFL.txt](../assets/fonts/OpenSans-OFL.txt).
- The MIT-licensed `crates/y2p-contract` comes from the Y2Linux revision in its
  [source record](../crates/y2p-contract/Y2LINUX-SOURCE). The only local change is
  the manifest pin for `serde_json` (1.0.145 to 1.0.157), matching the workspace
  to address RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659.
  Make contract changes in Y2Linux and sync the whole crate. Recheck the pin
  after syncing until upstream includes the fixes.
- The skin manifests, classic assets and examples are compile-time test fixtures
  for Reborn UI. The installer does not ship a collection of skins.
- The player supplies the media library. Enabling `reborn-media/build-media`
  builds a host copy against FFmpeg for decoder tests.

When updating the snapshot, review the local changes to the platform worker,
Audiobookshelf screens and media build configuration before importing upstream changes.
The app tests and targeted library tests in `scripts/test.sh` exercise this integration.
The complete upstream player and its full qualification dataset remain in Y2Reborn.
