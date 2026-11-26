# Oracle source

The oracle is the vanilla Terraria **1.4.6.1** dedicated server, decompiled locally from the user's Steam install. It never enters this repository.

## Why not tModLoader

The plan originally called for tModLoader's setup tool. On 2026-11-26:

- The installed game is 1.4.6.1 (`AssemblyInfo.cs`, `changelog.txt`).
- tModLoader `1.4.4` hardcodes client and server **1.4.4.9** in `setup/Core/TerrariaDecompileExecutableProvider.cs` and throws on any other version.
- tModLoader `1.4.5` targets Terraria 1.4.5.x and is still in development. There is no 1.4.6 branch.
- tModLoader's stage patches are diffed against 1.4.4.9, so even a forced decompile would not reach its "Terraria" stage.

The tModLoader clone is kept at `~/terraria-oracle/tModLoader` (commit `86edf91`) for reference only. It is not part of the build.

## What we do instead

Decompile `TerrariaServer.exe` directly with ILSpy 11.2.0.10050, pinned in `versions.lock`:

```bash
./scripts/acquire-oracle.sh
```

Output: `~/terraria-oracle/src/TerrariaServer1.4.6.1`.

- 1559 `.cs` files, including `Main`, `WorldGen`, `Player`, `NPC`, `Projectile`.
- `Properties/AssemblyInfo.cs` says `AssemblyVersion("1.4.6.1")`, matching the install.
- The dedicated server is already a console build and sets `Main.dedServ = true`; it avoids the client's window and FNA initialization.
- Embedded libraries (`ReLogic`, `Newtonsoft.Json`, `Steamworks.NET`, ...) are extracted next to the source.

The decompiled output is raw and does not compile as-is. `patches/0001-server-headless-oracle.patch` fixes the decompiler artifacts and adds the headless oracle entry point. Build it with:

```bash
./scripts/build-oracle.sh
```

## Why the server

`TerrariaServer.exe` is a separate 1.4.6.1 assembly containing the shared simulation: worldgen, tiles, NPCs, projectiles, items, liquids, lighting data, and the world update loop. It does not contain the client rendering/input layer, so it starts without FNA, SDL, or a window.

Player physics is client-side in the real game, but the server assembly contains the same `Player.Update` path. The harness feeds recorded control bits into it; fall, walk and jump are now verified against it. Worldgen, NPC AI, projectiles, and tile simulation are verified the same way.

## Rebuild risk

The build targets `net40` and runs under Mono. `scripts/build-oracle.sh` passes the install location as `TerrariaDir`; no host path is stored in the project.

If a future game update changes native dependencies, the fallback is to retarget the harness to `net8.0` and replace the remaining FNA type references with stubs. Do not change simulation code to make it compile without recording the change as a harness patch.

`-entities` additionally exports item, NPC and projectile defaults to TSV for `scripts/gen-entity-tables.py`; the TSV stays outside the repository.

## Privacy

`~/terraria-oracle` lives outside the repository. `oracle/`, `dumps/`, `reports/`, and `logs/` are gitignored, and `.githooks/pre-commit` rejects `.cs`, assemblies, assets, and oversized files.
