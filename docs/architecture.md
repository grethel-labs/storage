# Design

[Deutsch](konzept.md) – change both together.

This document describes a design. Of it, only the capacity planner is implemented and
tested. Nothing else described here exists in this repository, and nothing is deployed by
it.

## Goal

One storage for the fleet: nodes give spare space to a shared, replicated pool; remote
storage (NAS, cloud, existing shared storage) is connected and managed here; applications
use uniform **storage classes**. Highly available, and as fast as physics allows.

## What "very fast" can mean

A write is safe only once enough copies arrived. If they are at other places, every
write takes at least as long as the link there. So reads come from the nearest copy, and
classes for fast writing keep their synchronous copies inside one LAN and send them
elsewhere with a delay. No performance figure is given: nothing has been measured on real
hardware.

## Building blocks – deliberately no storage engine of our own

| Layer | Component | Why | State |
| --- | --- | --- | --- |
| Planning | **own planner (Rust)** | who gives how much, who only uses it, what survives what | **built and tested** |
| Object pool | [Garage](https://garagehq.deuxfleurs.fr/) (Rust, AGPL-3.0) | built for small nodes in different places; per-node capacity and zones; nodes without capacity as gateways; [layout](https://garagehq.deuxfleurs.fr/documentation/operations/layout/) | not implemented |
| Remote storage | [rclone](https://rclone.org/) with `crypt` | one way to reach storage outside the pool, whatever it speaks (see *Connectors*); encrypted before upload | not implemented |
| Shared filesystem (POSIX, NFS) | not chosen: JuiceFS on the pool, or SeaweedFS | needs a highly available metadata database; neither has been measured | not implemented |
| Shared block storage | LINSTOR/DRBD, within one place only | synchronous writes are [never faster than the round trip](https://linbit.com/drbd-user-guide/linstor-guide/); needs a kernel module and in practice three nodes | not implemented |

## Contribution

A node offers free space minus what its applications still need minus a reserve (a share
and a minimum), or what a person chooses (including nothing). Below the threshold it
stores nothing and is a **gateway**. Copies go to different nodes, and the copies of each
piece to at least `min_places` places: 2 survives losing a place; 3 survives more but the
smallest place then limits everything. Three copies keep writing when a node is away;
with two, writing stops until it is back.

## Storage classes

The design has five classes, none of them implemented: backups in the pool (S3); backups
elsewhere (a second, encrypted copy on a connected storage); files (S3, WebDAV); a shared
filesystem (NFS/POSIX); block devices within one place.

## Connectors

A connector attaches storage that is not part of the pool. Connectors are described by
the technology they speak, not by the company behind it:

| Kind of storage | Reached through |
| --- | --- |
| Disks in the fleet's own machines | the pool itself: every node gives its share (see *Contribution*) |
| A NAS in the local network, including appliances that come with a vendor's cloud (such as WD My Cloud) | SMB, NFS, SFTP or WebDAV, whichever the device offers locally |
| Object storage | the S3 API |
| Cloud drives made for people (such as Google Drive, Dropbox or iCloud Drive, and encrypted ones) | the provider's own API through the matching rclone backend, or WebDAV where the provider offers it |

Every connector states what it can do (read, write, checksums, delete), how signing in
works (a key, or a person in a browser) and how much space it has. Cloud drives made for
people differ most here: signing in often needs a browser, which is awkward on servers;
some give no checksums; some limit requests. Where checksums are missing, the design has
the service verify copies itself. No connector has been tried with a real device or
account, so none counts as supported.

## Security

Encrypted links between nodes (through the VPN across places); remote storage only ever
receives encrypted data, with the key also kept in the recovery kit, never only inside
the storage; credentials from OpsTend's secret store; NFS only inside sealed application
networks, since NFS has no real authentication and
[rclone's NFS server](https://rclone.org/commands/rclone_serve_nfs/) is experimental;
OpsTend keeps its own state itself, so the service can be restored without the storage.

## With OpsTend

In the design, OpsTend runs the service in its `storage` slot, hands the planner the node
facts, shows the plan as a preview before any change and runs it as a job, and application
backups go into the pool with a second copy elsewhere. None of this is implemented: OpsTend
reports the `storage` slot as something it cannot provide. OpsTend's own backups, including
[copies outside the fleet with restic](https://grethel-labs.github.io/opstend/backups.html),
do not use this service.

## Not decided

The shared filesystem: JuiceFS on the pool or SeaweedFS; neither has been measured. Garage
is AGPL-3.0: running it unmodified as its own service is unproblematic; changes to Garage
would have to be published.
