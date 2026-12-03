# OpsTend integration

**Status: not implemented.** No OpsTend adapter exists in this repository. OpsTend lists a
`storage` slot and reports that it cannot provide it.

The contract in the [design](../../docs/architecture.md): OpsTend sends the planner the
facts of its nodes (name, place, free space, expected need of the applications, a person's
chosen offer) and shows the plan as a job preview. Neither side implements this. The only
part that works is `bin/service plan`.
