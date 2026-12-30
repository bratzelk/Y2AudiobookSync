# Development checks

- The maintained app is C in `store/`.
- Run `scripts/lint.sh` and `scripts/test.sh` before finishing code changes.
  The Docker command in README.md runs both in a disposable Linux environment.
- Fix findings at the source. Do not relax thresholds, add suppressions or regenerate
  dependency hashes merely to pass CI. Document dependency changes in docs/SOURCES.md.
- Keep disk, network and decoding work off the input thread. Preserve the ARMv7 SDK build.
- Leave changes uncommitted for manual review.
