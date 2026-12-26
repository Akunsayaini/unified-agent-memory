# Contributing

Read the README, architecture, evaluation protocol and roadmap first. Small, independent changes with regression tests are preferred over broad rewrites.

Use the pinned Rust toolchain. Run cargo fmt --all -- --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --all-targets. If dependencies change, regenerate and commit Cargo.lock. Use synthetic data only in fixtures and reports.

For retrieval changes, include a baseline, candidate settings, relevance labels, dataset, latency and quality metrics. Do not claim improvements from a single smoke benchmark. For integration changes, report the client and version actually tested.

Never commit private databases, model credentials, chats, private file paths or logs. See SECURITY.md for vulnerability reporting.
