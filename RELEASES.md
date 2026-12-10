# Pggname releases

## Pggname 0.4.1 (2026-12-09)

* GFA parsing tolerates CRLF (Windows) line endings.

## Pggname 0.4.0 (2026-11-21)

* Major rewrite of the `pggname` tool:
  * Two graphs can be compared for identity, a subgraph relationship, or isomorphism.
  * Existing names will be reused unless told to discard and recompute them.
  * GFA files can be gzip-compressed.
  * The option to benchmark different variants of the naming scheme was removed.

## Pggname 0.3.0 (2026-08-24)

* Supports GBZ version 3 with Zstandard compressed BWT.
* Uses the `gbz` implementation of `GraphName`.
* `pggname --store-name` now writes the same GBZ version it read.

## Pggname 0.2.2 (2026-05-05)

* Sets `target-cpu=native` by default.

## Pggname 0.2.1 (2026-04-17)

* Uses `simple_sds` version 0.4.1 and `gbz` version 0.6.1.

## Pggname 0.2.0 (2026-02-12)

* Supports GBZ version 2 with Zstandard compressed sequences.

## Pggname 0.1.0 (2025-12-26)

Initial release of the stable graph name scheme. The reference implementation supports GFA and GBZ graphs.

## Release process

* Clean up with `cargo clean`.
* Update version in `Cargo.toml`.
* Switch to crates.io versions of dependencies, if necessary.
* Update `RELEASES.md`.
* Run `cargo clippy`.
* Run tests with `cargo test` and `cargo test -- --ignored`.
* Build documentation with `cargo doc`.
* Build the optimized version with `cargo build --release`.
* Commit the final changes for the release.
* Publish in crates.io with `cargo publish`.
* Push to GitHub.
* Draft a new release in GitHub.
