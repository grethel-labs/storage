<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg">
    <img src="assets/brand/logo-light.svg" alt="storage by Grethel Labs" width="295">
  </picture>
</p>

<p align="center"><b>Capacity planner for a shared, replicated storage pool in a fleet run by OpsTend.</b></p>

Nodes of a fleet give their spare disk space to one pool that keeps 1–3 copies of every
piece of data. This repository holds the tested **capacity planner** for that pool and the
[design](docs/architecture.md) of the service around it.

**Status: the planner works. Nothing is deployed by this repository** – no data can be
stored with it, and no OpsTend adapter exists.

[Design](docs/architecture.md) · [Design in German](docs/konzept.md) · [OpsTend integration](integration/opstend/README.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md)

## What the planner answers

For your machines: how much each node gives, which nodes only **use** the storage, how
much fits with the copies you ask for, and what the pool survives.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/planner-dark.svg">
  <img src="docs/diagrams/planner-light.svg" alt="examples/config.json goes into bin/service, which hands it as JSON to the Rust planner and prints the plan">
</picture>

- Copies of one piece of data go to different nodes, and to at least `min_places` places
  (sites or providers).
- The usable size is computed exactly; the tests compare it with an exhaustive placement
  on hundreds of random setups.
- Warnings say what is wrong, for example space that cannot be used because it is
  unevenly spread.

## How a node's share is decided

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/contribution-dark.svg">
  <img src="docs/diagrams/contribution-light.svg" alt="free space minus what applications need minus a reserve; a person's choice caps it; below the threshold the node is a gateway">
</picture>

| Policy setting | Meaning |
| --- | --- |
| `copies` | copies of every piece of data, 1–3 |
| `min_places` | the copies of each piece are in at least this many places (1 to `copies`) |
| `reserve_percent`, `reserve_min_gb` | space that stays free for the system: a share of the free space, at least this much |
| `min_contribution_gb` | a node offering less stores nothing |

Per node: `name`, `place`, `free_gb`, and optionally `services_gb` (what its applications
still need) and `offer_gb` (a person's choice; `0` keeps the node out).

## The example

`./bin/service plan --config examples/config.json` plans five nodes in three places:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/example-dark.svg">
  <img src="docs/diagrams/example-light.svg" alt="five nodes in three places: the small nuc-a is a gateway, the others give 1500, 1700, 300 and 600 GB; 900 GB are usable">
</picture>

```text
nuc-a            home         gateway         0 GB  only 48 GB to spare, below the threshold of 50 GB
server-1         home         storage      1500 GB  2000 GB free, minus 300 GB for applications and 200 GB reserve
server-2         home         storage      1700 GB  2000 GB free, minus 100 GB for applications and 200 GB reserve
vps-1            provider-a   storage       300 GB  as chosen
vps-2            provider-b   storage       600 GB  as chosen
usable: 900 GB with 3 copies in 2 place(s)
survives losing any node: True, any place: True
! 1400 GB of the offered space cannot be used: it is unevenly spread over nodes or places
```

## In an OpsTend fleet

OpsTend lists **Shared storage** (`storage`) among the slots a fleet needs and reports it
as one it cannot provide. This repository does not change that: it has no adapter, and
OpsTend does not call the planner. OpsTend's own backups, including copies outside the
fleet with restic, do not use this service.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/diagrams/design-dark.svg">
  <img src="docs/diagrams/design-light.svg" alt="OpsTend's storage slot is not connected; this repository has bin/service and the tested planner; Garage, rclone connectors and storage classes are design only">
</picture>

The [design](docs/architecture.md) describes the rest – a Garage object pool, connectors
through rclone with encryption, storage classes – and marks every part of it as not
implemented.

## Run it

**With OpsTend:** not possible; there is no adapter.

**By hand** (Python 3.10+ and Rust; the planner is built with cargo on first use):

```sh
./bin/service validate --config examples/config.json
./bin/service plan --config examples/config.json --format json
```

`./bin/service OPERATION --config PATH --format human|json`:

| Operation | Result | Exit code |
| --- | --- | --- |
| `validate`, `status`, `plan` | work and change nothing | 0 |
| `apply`, `health`, `backup`, `restore`, `upgrade`, `destroy` | `not_implemented` | 3 |
| any, with an invalid configuration | `invalid_config` | 2 |

The planner on its own: `storage-planner < input.json` reads `policy` and `nodes` and
writes the plan as JSON.

## Security

- The planner reads JSON on standard input and writes JSON; it opens no network
  connection and changes nothing. It reads at most 1 MiB and refuses more than 1000 nodes.
- `bin/service` reads one local file and accepts only the keys `service`, `environment`,
  `policy` and `nodes`; unknown keys in the policy or a node are refused.
- The configuration holds no secrets. Report vulnerabilities as described in
  [SECURITY.md](SECURITY.md).

## Tests

| Check | What it proves |
| --- | --- |
| `cargo test --release` (`planner/tests/plan.rs`) | shares, gateways, places, refusals, and the usable size against an exhaustive placement |
| `cargo fmt --check`, `cargo clippy -- -D warnings` | formatting and lints |
| `python3 -m unittest discover -s tests` | the service contract and its exit codes; the diagrams match their sources |

All of them run in CI on every pull request.

```sh
cargo test --release --manifest-path planner/Cargo.toml
python3 -m unittest discover -s tests
```

## Diagrams

The diagrams are PlantUML in [`docs/diagrams/`](docs/diagrams/), drawn with
[excaliplant](https://github.com/grethel-labs/excaliplant) in the Grethel Labs light and
dark themes. After changing a source, run `scripts/render-diagrams.sh` (Node.js 20+) and
commit the result; CI checks that the drawings match their sources.

## Related

[gateway](https://github.com/grethel-labs/gateway) · [OpsTend](https://github.com/grethel-labs/opstend). No integration with them is implemented here.

## License

[Apache-2.0](LICENSE). No upstream software is bundled. The software the design names
keeps its own licence (Garage: AGPL-3.0; DRBD: GPL). Logo and brand: see
[docs/branding.md](docs/branding.md).

> **AI assistance notice:** created with substantial AI assistance. Review before relying
> on it; it is not production-ready.
