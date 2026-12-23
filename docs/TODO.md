# Things to do

## Cargo manifests

[Manifest format](https://doc.rust-lang.org/cargo/reference/manifest.html)

- Field `description`
- Field `keywords`
- Field `categories`
- Field `documentation`
- Field `homepage`
- Field `[badges]`
- Section `[package.metadata.docs.rs]` with `all-features = true` (and
  `rustdoc-args = ["--cfg", "docsrs"]` if `doc_cfg` is used), so that docs.rs
  documents every feature once published.

## Publishing

Release flow in place (git-only until 1.0.0). To enable crates.io
publishing, follow [RELEASE.md](RELEASE.md#7-enabling-cratesio-publishing).

## Contributing

Everything to be done.

## Code of conduct

Everything to be done.

## Contributing

Everything to be done.

## Security

Everything to be done.

## Github

- `.github/ISSUE_TEMPLATE/`: model for bugs et features.
- `.github/PULL_REQUEST_TEMPLATE.md`: to be decided.
- Protect `main` (ruleset): require a PR, require the CI checks to pass, block
  force-pushes and deletions. The release PR is opened with
  `RELEASE_PLZ_TOKEN`, so CI runs on it and it can satisfy the required checks
  (see [RELEASE.md](RELEASE.md#31-access-token-release_plz_token)).
- [OpenSSF Scorecard](https://github.com/ossf/scorecard-action): workflow +
  README badge, scoring the repository's security practices.

## Test coverage

- Measure coverage with [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov)
  in CI (works with nextest: `cargo llvm-cov nextest`).
- Upload to Codecov (or similar) for the README badge and the coverage diff
  on PRs.
- To do once the workspace has real tests.

## Advanced testing

- [`cargo-mutants`](https://github.com/sourcefrog/cargo-mutants): mutation
  testing, to check that tests actually catch regressions. Scheduled job
  rather than on every PR (slow).
- Benchmarks with [`criterion`](https://github.com/bheisler/criterion.rs) (or
  `divan`) for the hot paths (policy evaluation, token validation), and a way
  to track regressions.
- Fuzzing with [`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) for
  every parser of untrusted input (tokens, policies, certificates).

## README.md

- In `Installation`, bump the version when first official release is published.
- Add `examples/` directory with some samples.
