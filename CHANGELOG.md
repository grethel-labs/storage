# Changelog

## Unreleased

- The design describes connectors by the technology a storage speaks (local disks through the pool, NAS by SMB/NFS/SFTP/WebDAV, S3, cloud drives through their API), not by provider.
- Capacity planner (Rust): contribution per node, gateways below a threshold, copies over
  at least N places, exact usable capacity, what survives what; `bin/service plan`.
- Documentation states what exists, without plans. `capabilities.planned` in
  `service.yaml` is renamed to `not_implemented`.
