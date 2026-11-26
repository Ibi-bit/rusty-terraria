# Oracle source

The oracle is the vanilla Terraria **1.4.6.1** C# program, decompiled locally from the user's Steam install. It never enters this repository.

## Why not tModLoader

The plan originally called for tModLoader's setup tool. On 2026-11-26:

- The installed game is 1.4.6.1 (`AssemblyInfo.cs`, `changelog.txt`).
- tModLoader `1.4.4` hardcodes client and server **1.4.4.9** in `setup/Core/TerrariaDecompileExecutableProvider.cs` and throws on any other version.
- tModLoader `1.4.5` targets Terraria 1.4.5.x and is still in development. There is no 1.4.6 branch.
- tModLoader's stage patches are diffed against 1.4.4.9, so even a forced decompile would not reach its "Terraria" stage.

The tModLoader clone is kept at `~/terraria-oracle/tModLoader` (commit `86edf91`) for reference only. It is not part of the build.

## What we do instead

Decompile `Terraria.exe` directly with ILSpy 11.2.0.10050, pinned in `versions.lock`:

```bash
./scripts/acquire-oracle.sh
```

Output: `~/terraria-oracle/src/Terraria1461`.

- 1560 `.cs` files, 311k lines across `Main`, `WorldGen`, `Player`, `NPC`.
- `Properties/AssemblyInfo.cs` says `AssemblyVersion("1.4.6.1")`, matching the install.
- The client and dedicated server assemblies produce byte-identical `UnifiedRandom` source, so RNG work can start from either.
- Embedded libraries (`ReLogic`, `Newtonsoft.Json`, `Steamworks.NET`, ...) are extracted next to the source.

The decompiled output is raw. It has not been through tModLoader's patch stages, so it will not compile as-is; no patches exist yet. That is Stage 2 work.

## Rebuild risk

`Terraria.csproj` targets `net40` WinExe with WinForms and FNA references. To turn the decompiled source into a runnable oracle we must:

1. Build on Linux with reference assemblies (`Microsoft.NETFramework.ReferenceAssemblies.net40`) under .NET SDK or Mono `msbuild`.
2. Link the install's `FNA.dll` and native `lib64` dependencies.
3. Run under Mono with `Content/` from the install.

This has not been verified. If net40 cannot be made to build cleanly, fall back to porting the decompiled source onto `net8.0`/MonoGame-compatible references and keep the behaviour identical. Do not change simulation code to make it compile without recording the change as a harness patch.

## Privacy

`~/terraria-oracle` lives outside the repository. `oracle/`, `dumps/`, `reports/`, and `logs/` are gitignored, and `.githooks/pre-commit` rejects `.cs`, assemblies, assets, and oversized files.
