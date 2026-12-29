# Development checks

- Run `scripts/lint.sh` and `scripts/test.sh` before finishing code changes.
  The README includes a Linux Docker command for both.
- Fix findings at the source. Do not relax thresholds or suppress a lint to pass CI.
  If an exception is necessary, explain the invariant with a narrow
  `#[expect(..., reason = "...")]` and document dependency exceptions in deny.toml.
- Keep disk, network and decoding work off the input thread. Preserve the ARMv7 build.
- Leave changes uncommitted for manual review.
