# Changelog

## Unreleased

- New logo in the family of OpsTend's mark (`assets/brand/`, [branding](docs/branding.md)). The README is rewritten with diagrams drawn by excaliplant from `docs/diagrams/*.puml`; `scripts/render-diagrams.sh` renders them, and `tests/test_diagrams.py` checks that the drawings match their sources.
- The design describes connectors by the technology a storage speaks (local disks through the pool, NAS by SMB/NFS/SFTP/WebDAV, S3, cloud drives through their API), not by provider.
- Capacity planner (Rust): contribution per node, gateways below a threshold, copies over
  at least N places, exact usable capacity, what survives what; `bin/service plan`.
- Documentation states what exists, without plans. `capabilities.planned` in
  `service.yaml` is renamed to `not_implemented`.
