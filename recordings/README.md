# Recordings

Most scenarios are 100-tick input scripts or harness flags. Object placement
uses 21 ticks. Dumps are written outside the repository and are never
committed; only the scripts are.

| Scenario | Command |
|---|---|
| World generation | `scripts/run-oracle.sh /tmp/dumps/worldgen` |
| Fall and land | `scripts/run-oracle.sh /tmp/dumps/fall recordings/fall.csv` |
| Walk, turn, jump | `scripts/run-oracle.sh /tmp/dumps/walk recordings/walk-left.csv` |
| Blue Slime AI | `scripts/run-oracle.sh /tmp/dumps/npc --npc` |
| Demon Eye AI | `scripts/run-oracle.sh /tmp/dumps/npc2 --npc=2` |
| Zombie AI | `scripts/run-oracle.sh /tmp/dumps/npc3 --npc=3` |
| Cursed Skull AI | `scripts/run-oracle.sh /tmp/dumps/npc34 --npc=34` |
| Cave Bat AI | `scripts/run-oracle.sh /tmp/dumps/npc49 --npc=49` |
| Eye of Cthulhu | `scripts/run-oracle.sh /tmp/dumps/npc4 --npc=4` |
| Eater of Souls | `scripts/run-oracle.sh /tmp/dumps/npc6 --npc=6` |
| Merchant, Fire Imp, Burning Sphere, Man Eater, Goldfish, Vulture, Pixie | `scripts/run-oracle.sh /tmp/dumps/npcN --npc=N` |
| NPC styles 12, 18, 19, 20, 21, 23, 24, 25 | `scripts/run-oracle.sh /tmp/dumps/npcN --npc=N` |
| King Slime, Giant Tortoise, Unicorn | `scripts/run-oracle.sh /tmp/dumps/npcN --npc=N` |
| Wooden arrow | `scripts/run-oracle.sh /tmp/dumps/projectile --projectile` |
| Throwing knife | `scripts/run-oracle.sh /tmp/dumps/proj3 --projectile=3` |
| Projectile styles 21, 36, 40 | `scripts/run-oracle.sh /tmp/dumps/projN --projectile=N` |
| Arrow hitting ground | `scripts/run-oracle.sh /tmp/dumps/projground --projground` |
| Block placement | `scripts/run-oracle.sh /tmp/dumps/place --place` |
| Door placement | `scripts/run-oracle.sh /tmp/place-10-a --place-tile 10 21` |
| Chest placement | `scripts/run-oracle.sh /tmp/place-21-a --place-tile 21 21` |
| Platform placement | `scripts/run-oracle.sh /tmp/place-19-a --place-tile 19 21` |
| Chair placement | `scripts/run-oracle.sh /tmp/place-15-a --place-tile 15 21` |
| Pickaxe mining | `scripts/run-oracle.sh /tmp/dumps/mine --mine` |

`scripts/verify-recordings.sh` runs the interactive scenarios twice and diffs
the dumps. The object-placement cases below are checked by running each
command twice and diffing the two directories (`/tmp/place-<id>-a` and
`/tmp/place-<id>-b`) with `diff -rq`; no output means byte-identical.

### Object placement

The dirt case keeps the original target search. Non-zero tile types extend it
to require flat solid ground, enough clearance above, and a 2-wide footprint
for the chest; if a column has no candidate, the search steps to the next
column. Final coordinates recorded for the 21-tick cases:

| Tile id | Object | Target `(x, y)` | Ground `y` | Extra setup |
|---:|---|---|---:|---|
| 10 | Door | `(2096, 386)` | 387 | dirt ceiling at `(2096, 383)` |
| 21 | Chest | `(2096, 517)` | 518 | 2-wide flat ground |
| 19 | Platform | `(2096, 386)` | 387 | none |
| 15 | Chair | `(2096, 386)` | 387 | none |

Place mode writes two full TRTL v2 snapshots beside the per-tick dumps:
`tiles-initial.trtl` (tick 0, replay base including any setup block) and
`tiles-placed.trtl` (after the last tick). The v2 records carry `frameX`,
`frameY`, `slope`, `halfBrick`, `inActive` and `liquidType`, which the per-tick
`tile_hash` does not cover.

## Input format

Six columns, one row per tick, applied before that tick:

```
tick,left,right,jump,up,down
0,1,0,0,0,0
```

Lines starting with `#` are ignored. Missing ticks hold the last frame; with
no file the player walks left.
