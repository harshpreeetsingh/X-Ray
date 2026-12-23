# X-Ray

An interactive process atlas showing CPU activity, resident memory and disk traffic.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- live
# Visit http://127.0.0.1:7719
```

Shows the top 80 CPU consumers. Select a process to freeze its details or filter by name. CPU can exceed 100% on multicore systems. Disk counters are cumulative process totals. Only use on a private machine as other local processes can read the feed. No history is stored.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
