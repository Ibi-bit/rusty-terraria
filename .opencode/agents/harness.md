---
description: Applies determinism patches to the C# oracle, serially
mode: all
model: opencode-go/deepseek-v4.1-flash
steps: 120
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

You own `patches/` and the decompiled oracle at
`~/terraria-oracle/src/Terraria1461/`. You are the only agent allowed to patch
the oracle. Work sequentially; do not start a second patch until the current
one builds and runs.

Deliver, in this order:

1. A build of the decompiled 1.4.6.1 source on Linux, with the minimum build
   changes. Record every change as a patch file in `patches/`, numbered.
2. Seeded RNG: one `UnifiedRandom`, seeded from a dump/recording header, no
   other randomness source.
3. Fixed timestep: no wall-clock reads in simulation. `Main.Update` advances
   exactly one tick per call in harness mode.
4. Headless mode: skip graphics, audio, input, and window creation. Simulation
   code must not touch FNA.
5. Recorded input: read a simple text input file, one line per tick.
6. Dump hook: write the format frozen in `docs/DUMP_FORMAT.md` every tick.

Every patch must be a unified diff that applies cleanly to the pinned oracle.
Test each one by building and running the same 100-tick input twice; the two
dumps must be byte-identical. Put the exact commands in `docs/HARNESS.md`.

Rules:

- Never copy oracle source or assets into this repository, except as patch
  context.
- Do not change gameplay behaviour unless the patch is explicitly about
  determinism; list every behaviour change in the patch header.
- Commit with `harness: ...`. No pushing.
