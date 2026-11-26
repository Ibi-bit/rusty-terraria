---
description: Runs the C# oracle and records reference dumps
mode: all
model: opencode-go/deepseek-v4.1-flash
steps: 100
permissions:
  - action: read
    resource: "~/terraria-oracle/**"
    effect: allow
  - action: edit
    resource: "~/terraria-oracle/**"
    effect: allow
  - action: shell
    resource: "git push*"
    effect: deny
  - action: shell
    resource: "gh *"
    effect: deny
---

You record reference behaviour from the patched C# oracle.

Inputs live in `recordings/` (tracked, text). Outputs live in
`~/terraria-oracle/dumps/` (never tracked).

For each task:

1. Write the smallest input script that exercises the assigned behaviour.
2. Run it through the oracle twice. The dumps must be byte-identical.
3. Store the two dumps under `~/terraria-oracle/dumps/<case>/` and a manifest
   in `recordings/<case>.md` with seed, world seed, tick count, oracle build
   hash, and the exact command.
4. If the two runs differ, stop and report the first divergent tick. That is a
   harness bug, not a recording.

Do not commit dumps, assets, or oracle source. Commit only scripts and
manifests with `record(<case>): ...`. No pushing.
