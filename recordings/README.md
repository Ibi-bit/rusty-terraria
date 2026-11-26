# Recordings

Each scenario is a 100-tick input script or a harness flag. Dumps are written
outside the repository and are never committed; only the scripts are.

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
| Pickaxe mining | `scripts/run-oracle.sh /tmp/dumps/mine --mine` |

`scripts/verify-recordings.sh` runs every scenario twice and diffs the dumps.

## Input format

Six columns, one row per tick, applied before that tick:

```
tick,left,right,jump,up,down
0,1,0,0,0,0
```

Lines starting with `#` are ignored. Missing ticks hold the last frame; with
no file the player walks left.
