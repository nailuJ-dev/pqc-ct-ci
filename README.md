# PQC-CT-CI

[![CI](https://github.com/nailuJ-dev/pqc-ct-ci/actions/workflows/ci.yml/badge.svg)](https://github.com/nailuJ-dev/pqc-ct-ci/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![Security](https://img.shields.io/badge/focus-side--channel%20regression-critical)

**Make timing leakage a failing CI check.**

PQC-CT-CI is a defensive timing-distribution analysis toolkit for cryptographic implementations. It turns raw timing samples into reproducible evidence that can be stored, compared, reviewed, and eventually used as a release gate.

The project is intentionally broader than a single statistical test. A timing regression is rarely convincing because of one number alone, so the reference engine combines multiple signals and hashes the evidence set for traceability.

> **Engineering principle:** constant-time behavior is a property to continuously verify, not a comment to trust.

## Why this matters

Cryptographic code can be mathematically correct and still leak information through execution time. Optimizer changes, compiler upgrades, new CPU targets, refactors, and seemingly harmless branches can all change timing behavior.

That makes side-channel resistance a software lifecycle problem as much as a cryptography problem.

PQC-CT-CI is designed for teams that want to move from:

```text
“we reviewed this code for constant-time behavior”
```

to:

```text
“this build produced measurable timing evidence and the regression gate passed”
```

## What is implemented

The core crate currently provides:

- validated finite timing samples;
- bounded sample counts up to 10,000,000 values per class;
- absolute Welch t-statistic;
- two-sample Kolmogorov-Smirnov distance;
- absolute standardized effect size;
- class means;
- deterministic SHA-256 evidence hashing;
- explainable risk classification (`low`, `review`, `high`);
- CLI analysis of two timing datasets;
- optional non-zero CLI exit on high risk;
- HTTP analysis endpoint;
- request size, concurrency, and timeout limits;
- metrics, health, readiness, request IDs, structured logging, and graceful shutdown;
- hardened OCI/Kubernetes deployment assets;
- CI, dependency auditing, license policy, and reproducibility documentation.

## Analysis model

Given two timing classes, for example:

```text
class A = operation on secret class A
class B = operation on secret class B
```

PQC-CT-CI computes three complementary indicators:

### Welch t-statistic

Highlights differences in means relative to observed variance.

### KS distance

Compares the empirical timing distributions, not only their means.

### Standardized effect size

Measures the magnitude of the mean difference in pooled standard-deviation units.

The current reference policy marks results as high risk when strong evidence appears in the t-statistic or effect size, and as review-worthy for smaller but still meaningful distribution shifts.

The thresholds are intentionally visible in code. They are a baseline policy, not a universal scientific constant.

## Architecture

```text
pqc-ct-ci/
├── crates/
│   ├── pqc-ct-core/       # validated samples, statistics, risk classification, evidence hash
│   ├── pqc-ct-cli/        # local/CI-friendly analysis
│   └── pqc-ct-service/    # bounded Axum analysis API
├── deploy/kubernetes/
├── .github/workflows/
├── Dockerfile
├── docker-compose.yml
├── SECURITY.md
├── THREAT_MODEL.md
└── REPRODUCIBILITY.md
```

The statistical engine is isolated from collection and deployment concerns so it can be reused from custom harnesses.

## Quick start

```bash
cargo generate-lockfile
make verify
```

Run the built-in demonstration:

```bash
cargo run -p pqc-ct-cli -- demo
```

Analyze two newline-separated timing-sample files:

```bash
cargo run -p pqc-ct-cli -- analyze \
  --class-a ./samples/class-a.txt \
  --class-b ./samples/class-b.txt \
  --fail-on-high
```

A minimal sample file is simply:

```text
100.0
101.0
99.5
100.5
100.2
```

The HTTP endpoint accepts the same two classes as JSON arrays under `class_a` and `class_b`.

Use the process exit code to integrate the high-risk result into CI.

## HTTP service

```bash
cargo run -p pqc-ct-service
```

Endpoints:

```text
GET  /healthz
GET  /readyz
GET  /metrics
POST /v1/analyze
```

The service is useful for centralized benchmarking systems that collect measurements elsewhere and submit bounded datasets for analysis.

## Evidence traceability

Every report contains an `evidence_sha256` derived deterministically from both sample classes. This allows a report to be tied back to the exact numerical evidence without storing secrets inside the report itself.

A practical pipeline can archive:

```text
commit SHA
compiler + flags
CPU model
OS/kernel
measurement harness version
sample evidence hash
analysis report
```

That turns timing analysis into something reviewable during incident response, release approval, or compiler/toolchain upgrades.

## Security posture

PQC-CT-CI is strictly defensive. It analyzes timing distributions; it does not recover keys, automate exploitation, or implement attack tooling.

The repository also applies:

- workspace-wide forbidden `unsafe` code;
- finite-value validation;
- explicit sample-count limits;
- bounded request bodies and concurrency;
- bounded server execution time;
- generic external API errors;
- non-root containers;
- hardened Kubernetes settings;
- dependency and license policy checks.

See [`SECURITY.md`](SECURITY.md) and [`THREAT_MODEL.md`](THREAT_MODEL.md).

## Where it fits

Potential integration points include:

- post-quantum signature/KEM implementation CI;
- cryptographic library release pipelines;
- compiler regression matrices;
- firmware and embedded crypto validation;
- internal security qualification;
- red-team / blue-team defensive measurement labs;
- reproducible academic benchmark pipelines.

## Productization paths

A production-grade platform can grow from this core by adding:

1. a controlled timing harness with CPU affinity and warm-up policy;
2. build matrices across compilers, optimization levels, and architectures;
3. baseline-vs-PR regression comparison;
4. SARIF and GitHub Checks output;
5. distribution plots and confidence diagnostics;
6. CPU frequency/noise telemetry;
7. binary inspection hooks for secret-dependent branches and memory access;
8. signed analysis attestations;
9. historical dashboards by commit and target;
10. configurable organization-level risk policies.

## Project status

PQC-CT-CI is a **production-oriented statistical reference engine and CI foundation**. The current core is suitable for analyzing pre-collected timing data. It does not yet replace a carefully controlled measurement laboratory, and a low-risk score is not a proof of constant-time execution.

That limitation is intentional and explicit: the tool reports evidence; it does not manufacture certainty.

## Runtime configuration

| Variable | Default | Bounds / purpose |
|---|---:|---|
| `APP_BIND` | `0.0.0.0:8080` | HTTP bind address |
| `APP_MAX_BODY_BYTES` | `1048576` | `1..=16777216` |
| `APP_MAX_CONCURRENCY` | `32` | `1..=1024` |
| `APP_REQUEST_TIMEOUT_SECONDS` | `30` | `1..=300` |
| `RUST_LOG` | `info` | tracing filter |

## Deployment

```bash
docker build -t pqc-ct-ci:dev .
docker compose up --build
kubectl apply -f deploy/kubernetes/deployment.yaml
```

## Verification

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
cargo audit
cargo deny check
```

## Contributing

Changes to statistical thresholds or risk classification should include explicit rationale and regression fixtures. Measurement features should keep collection metadata separate from secret material.

## License

MIT OR Apache-2.0.
