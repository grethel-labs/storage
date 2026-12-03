# storage

This repository is the place for the capacity planner, the design, the
[OpsTend](https://github.com/grethel-labs/opstend) adapter and the tests of a storage
service for a fleet: nodes give spare space to a shared, replicated pool, and applications
use storage classes on it. Today it contains a working, tested capacity planner and design
documents.

**Status: the capacity planner works. Nothing is deployed by this repository** – no data
can be stored with it, and no OpsTend adapter exists.

[Design](docs/architecture.md) · [Design in German](docs/konzept.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md)

## What works

The planner (Rust, [`planner/`](planner/)) answers, for your machines:

- how much each node gives: its free space, minus what its applications still need,
  minus a reserve – or what you choose for it;
- which nodes only **use** the storage because they have too little to give (small
  machines such as NUCs);
- how much fits, with 1–3 copies spread over at least N places, computed exactly (the
  tests compare it with an exhaustive placement on hundreds of random setups);
- whether it survives losing any node or any place, and whether writing goes on then;
- warnings, e.g. space that cannot be used because it is unevenly spread.

```sh
./bin/service plan --config examples/config.json
```

Requires Python 3.10+ and Rust (cargo) to build the planner once.

## The service contract

`./bin/service OPERATION --config PATH --format human|json`: `validate`, `status` and
`plan` work and change nothing. `apply`, `health`, `backup`, `restore`, `upgrade` and
`destroy` answer `not_implemented` (exit code 3). Invalid configuration: exit code 2.

## Development

```sh
cargo test --release --manifest-path planner/Cargo.toml
cargo clippy --all-targets --manifest-path planner/Cargo.toml -- -D warnings
python3 -m unittest discover -s tests
```

License: [Apache-2.0](LICENSE). No upstream software is bundled. The software the design
names keeps its own licence (Garage: AGPL-3.0; DRBD: GPL).

> **AI assistance notice:** created with substantial AI assistance. Review before relying
> on it; it is not production-ready.
