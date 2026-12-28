# Contributing

Contributions are accepted under the [MIT license](../LICENSE). Vulnerabilities: [SECURITY.md](SECURITY.md).

Issues and pull requests from outside are closed until version 0.0.1 of Ariane.

One subject per pull request, a title such as `feat(core): add the lock file`, and a test that failed before a fix. Everything is written in English.

## Checks

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo +nightly fuzz run identifiers -- -max_total_time=60
```

A new dependency needs its reason, the alternative that was refused, its license and its weight in the pull request. A small and simple need is written here instead.
