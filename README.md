# PQC-CT-CI

A defensive constant-time regression gate for cryptographic implementations. It compares two
validated timing classes with Welch's t statistic, a two-sample KS distance, and standardized effect
size, then emits a conservative policy classification and evidence hash.

```bash
cargo test --workspace
cargo run -p pqc-ct-cli -- demo
cargo run -p pqc-ct-cli -- analyze --class-a a.txt --class-b b.txt --fail-on-high
```

The output is evidence for review, not a proof of constant-time behavior. Reliable measurements
require controlled hardware, CPU affinity, warm-up, sufficient samples, compiler matrices, and
binary-level review. This project does not extract keys or provide offensive side-channel tooling.
