# Architecture

[Deutsch](konzept.md) – change both together.

## Goal

One storage for the fleet: nodes give spare space to a shared, replicated pool; remote
storage (NAS, cloud, existing shared storage) is connected and managed here; applications
use uniform **storage classes**. Highly available, and as fast as physics allows.

## What "very fast" can mean

A write is safe only once enough copies arrived. If they are at other places, every
write takes at least as long as the link there. So reads come from the nearest copy,
classes for fast writing keep their synchronous copies inside one LAN and send them
elsewhere later, and no performance figure is promised before it was measured on real
hardware.

## Building blocks – deliberately no storage engine of our own

| Layer | Component | Why | State |
| --- | --- | --- | --- |
| Planning | **own planner (Rust)** | who gives how much, who only uses it, what survives what | **built and tested** |
| Object pool | [Garage](https://garagehq.deuxfleurs.fr/) (Rust, AGPL-3.0) | built for small nodes in different places; per-node capacity and zones; nodes without capacity as gateways; [layout](https://garagehq.deuxfleurs.fr/documentation/operations/layout/) | planned |
| Remote storage | [rclone](https://rclone.org/) with `crypt` | NAS (SMB, SFTP), S3 clouds, [Internxt](https://rclone.org/internxt/); encrypted before upload | planned |
| Shared filesystem (POSIX, NFS) | open: JuiceFS on the pool, or SeaweedFS | needs a highly available metadata database; must be measured first | **open** |
| Shared block storage | LINSTOR/DRBD, within one place only | synchronous writes are [never faster than the round trip](https://linbit.com/drbd-user-guide/linstor-guide/); needs a kernel module and in practice three nodes | later |

## Contribution

A node offers free space minus what its applications still need minus a reserve (a share
and a minimum), or what a person chooses (including nothing). Below the threshold it
stores nothing and is a **gateway**. Copies go to different nodes, and the copies of each
piece to at least `min_places` places: 2 survives losing a place; 3 survives more but the
smallest place then limits everything. Three copies keep writing when a node is away;
with two, writing stops until it is back.

## Storage classes

Backups in the pool (S3); backups elsewhere (a second, encrypted copy on a connected
storage); files (S3, WebDAV); a shared filesystem (NFS/POSIX, open); block devices within
one place (later).

## Connectors

Every connector states what it can do (read, write, checksums, delete) and its space.
**Internxt:** rclone supports it (tier 2, externally maintained, no checksums). According
to [Internxt](https://help.internxt.com/en/articles/13430180-how-to-set-up-native-rclone-support-for-internxt-drive),
native access needs its top plan and signing in needs a browser, which is awkward on
servers; Internxt's WebDAV is the alternative. Both must be tried with a real account
before they count as supported, and the service verifies copies itself.

## Security

Encrypted links between nodes (through the VPN across places); remote storage only ever
receives encrypted data, with the key also kept in the recovery kit, never only inside
the storage; credentials from OpsTend's secret store; NFS only inside sealed application
networks, since NFS has no real authentication and
[rclone's NFS server](https://rclone.org/commands/rclone_serve_nfs/) is experimental;
OpsTend keeps its own state itself, so the service can be restored without the storage.

## With OpsTend

OpsTend runs the service in its `storage` slot, hands the planner the node facts, shows
the plan as a preview before any change and runs it as a job. Application backups go into
the pool and a second copy elsewhere.

## Order

1. Done: the planner and its tests.
2. Deploy the pool: Garage in containers on Linux nodes, layout from the plan, health;
   on real machines, including losing a node.
3. Backups into the pool and the first copy elsewhere (NAS, S3), then Internxt with a
   real account. This closes the biggest gap first.
4. Shared filesystem: measure both candidates, then choose.
5. Block storage within one place.

## Open decisions

The shared filesystem (after measuring). Garage is AGPL-3.0: running it unmodified as its
own service is unproblematic; changes to Garage would have to be published.
