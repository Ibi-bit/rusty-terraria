# worldgen-terrain reference seed

`/tmp/wg1.trtl` is the pass-0 snapshot used by the integration test. Its hash
is `f0e3bf8efdd49545`.

The task called it "seed oracle-1", but the oracle's `-worldgen-stop` branch
runs before `WorldFile.LoadWorld`, so it never applies `Main.AutogenSeedName`.
`WorldFile.CreateMetadata` falls back to `SetSeedToRandom()`, which seeds from
`Environment.TickCount`. Every `-worldgen-stop` run therefore produces a
different world.

The snapshot was recorded at `2026-11-26T16:07:53.902793Z`. At that time
`Environment.TickCount` was `156786134`; `new UnifiedRandom(tick).Next()` is
`89534530`, and forcing that seed reproduces the snapshot:

```
$ mono TerrariaServer.exe -oracle -nogns -worldgen-stop 1 -worldgen-seed 89534530
oracle: forced Seed=89534530
terrain: lb=353 rb=3827 pad=5
terrain: num3=185.4 num4=450.924
oracle: tilehash=f0e3bf8efdd49545
```

So the test uses `REFERENCE_SEED = 89_534_530`. With the nominal seed
`TranslateSeed("oracle-1") == 1144809147` the pass instead produces
`010b21acf3031089` (beaches `lb=324 rb=3855`, `num3=162`,
`num4=369.84000000000003`). `ORACLE_WORLDGEN_SEED` overrides the test seed if
that snapshot is recorded later.

To make `-worldgen-stop` honour `-seed`, the harness should call
`Main.ActiveWorldFileData.SetSeed(seed)` after `CreateMetadata` (or use
`Main.DefaultSeed`). That is an oracle-harness change, not a simulation change.
