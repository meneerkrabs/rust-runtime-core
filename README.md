# rust-runtime-core

Two independent, dependency-free Rust modules for blocking clients. No runtime,
network connection or database is required to build or test them.

* `sync::round` takes snapshot, exchange and merge callbacks. Only the final
  callback writes changes. Use `sync::order` before sending and `Change::new`
  before looking up local timestamps. Within one transaction, call `resolve`
  per incoming row and apply its `Action` before checking the next row.
  Missing rows never imply deletion. Live rows and tombstones win ties.
  `next_stamp` saturates at `i64::MAX`; no later timestamp can beat that value.
* `response::Sink` collects body bytes and parses header fragments via `feed`.
  Use one sink per exchange. It keeps duplicate fields across response blocks,
  uses lossy UTF-8, and waits for LF before parsing a line. Limit input sizes
  outside the sink. This is not an HTTP framing or validation library.

Use the crate as `rust_runtime_core` or copy either standalone module with
`LICENSE`. Run from the package root:

```sh
cargo build --locked --offline
cargo test --locked --offline
cargo package --locked --offline --allow-dirty
```

MIT © 2026 meneerkrabs.
