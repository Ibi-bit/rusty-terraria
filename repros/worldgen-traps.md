# worldgen Traps replay

Command:

```sh
ORACLE_WORLDGEN=/tmp/wg77-v2-a.trtl \
ORACLE_WORLDGEN_BASE=/tmp/wg76-v2-a.trtl \
ORACLE_WORLDGEN_RNG=/tmp/wg76.rng \
ORACLE_WORLDGEN_SEED=1144809147 \
cargo test --test worldgen_traps
```

First remaining mismatch:

```
(3224, 505)
got  active=true  type=28  wall=187  frameX=0   frameY=1224
want active=false type=0   wall=187  frameX=-1  frameY=-1
```

Base has a cluster of frame-important decorations here (types 28, 187, 396)
that C# `Traps` destroys as a group. The current port clears the type-187
pile at `3217..3219,510..511` and the type-28 pots at `3217..3219`, but
C# `TileFrame`/`CheckPot`/`CheckOrb` cascades through the adjacent
objects and clears the whole cluster (`3213..3228,501..511`). Porting that
cascade is the remaining work.

## RNG note

The oracle resets `Main.rand = new UnifiedRandom(seed)` at the start of
every generation pass (`WorldGenerator.RunPass`). An instrumented oracle
reports `inext=0` and the seed array of `new UnifiedRandom(1144809147)` at
the start of `Traps`.

`/tmp/wg76.rng` is not that state: it starts with `inext=53` and a
different seed array (it is the cursor after pass 75). Using
`UnifiedRandom::from_state` with it produces a different candidate stream
(first candidate `3775,942` instead of oracle `330,424`). The test
therefore parses the file as requested but falls back to
`UnifiedRandom::new(seed)` when the file is not the pass-start state.
With the fallback, the candidate stream matches the oracle exactly through
all recorded candidates.
