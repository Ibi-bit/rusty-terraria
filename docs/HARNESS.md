# Determinism harness

The oracle is the decompiled 1.4.6.1 C# program. Before it can record anything it must build on Linux, run headless, and turn one input file into identical dumps on every run.

## Build experiment (2026-11-26)

Tested in `/tmp/tb2`, a copy of the oracle:

1. Decompile with `-lv CSharp7_3 --no-dead-code`. C# 13 output uses `System.Index`/`Range`, which `net40` does not have; 7.3 avoids it.
2. Add references the decompiled csproj lacks. The extracted libraries are named `Terraria.Libraries.<Vendor>.<Assembly>.dll`; point each `<Reference>` at the file. The framework `HintPath`s pointed at the Steam install and must be replaced with `Microsoft.NETFramework.ReferenceAssemblies` 1.0.3.
3. Add shims for `MathF`, `Steamworks.APIDispatchDelegate<T>`, and the `WorkshopHelper` field ILSpy emitted as bare `Nullable`.

Result: 8,862 errors before references, **about 300 after**. The remaining errors are decompiler artifacts, not game-logic problems:

| Error | Count | Example | Cause |
|---|---|---|---|
| CS1620 | 80 | `TryGetValue(name, ref val)` | ILSpy emitted `ref` where the BCL signature is `out` |
| CS0246 | 56 | `ItemPair<ActiveSound>` | nested/native type not emitted by ILSpy 11.2 |
| CS0571 | 38 | operator called explicitly | ILSpy opcode translation |
| CS0030 | 20 | invalid generic conversion | unresolved generic nesting |
| CS0123 | 18 | delegate signature mismatch | Steam Input API differences |
| CS1503 | 16 | argument type mismatch | same |
| CS0266 | 10 | `int` to `ESteamInputType` | Linux Steamworks build differs from Windows |
| CS1540 | 8 | protected member access | decompiler visibility |
| other | ~40 | `out`, `params`, missing members | mixed |

Steam-specific failures are confined to `Terraria.Social.Steam`; the simulation does not use them. The build patch may stub that namespace as long as the stub is listed in the patch header.

## Host platforms

Source acquisition and recording must work on Linux, macOS, and Windows (Git Bash or WSL). `scripts/lib.sh` finds the Steam root per OS, parses `libraryfolders.vdf` and `appmanifest_105600.acf`, and resolves the macOS app bundle.

The build patch must not hardcode any host path. Add a required `TerrariaDir` MSBuild property and use `$(TerrariaDir)/FNA.dll`; the acquisition script passes it. Extracted `Terraria.Libraries.*.dll` references stay relative to the project.

- Linux: `dotnet build`, run under `mono`.
- macOS: `dotnet build`, run under `mono`; no WinForms window in headless mode.
- Windows: `dotnet build`, run under .NET Framework.

If `net40` cannot host the harness on macOS, retarget the build patch to `net8.0` and stub FNA in simulation code. That is a separate decision with its own patch header.

The Rust workspace builds and tests on all three hosts; `.github/workflows/ci.yml` runs the matrix on every push.

## Patch order

Stage 2 patches, applied serially to the oracle:

1. `0001-build-linux.patch` — references, target framework, `MathF`, `Index`/`Range`, Steam stubs, and the `ref`→`out` fixes. Must produce `Terraria.exe`.
2. `0002-seeded-rng.patch` — one `UnifiedRandom`, seeded from the recording header.
3. `0003-fixed-timestep.patch` — `Main.Update` advances one tick; no wall-clock reads in simulation.
4. `0004-headless.patch` — skip graphics, audio, input, window; no FNA calls from simulation.
5. `0005-recorded-input.patch` — one input line per tick.
6. `0006-dump-hook.patch` — write `docs/DUMP_FORMAT.md` every tick.

Each patch is a unified diff against the pinned oracle and is tested by running the same 100-tick input twice. The two dump files must be byte-identical.

## Running the oracle

Not verified yet. The intended shape:

```bash
mono bin/Debug/net40/Terraria.exe --headless --input recordings/smoke.txt --dump dumps/smoke.bin
```

`Content/` comes from the user's install and is never copied into the repo. If Mono cannot host the FNA references cleanly, the fallback is to retarget the build patch to `net8.0` and replace FNA calls in simulation code with stubs; that is a larger patch and gets its own decision record.

## Known risks

- ILSpy 11.2 is newer than the game; missing nested types such as `ItemPair<T>` may require hand-written patch fragments. Keep those fragments minimal and mark them in the patch header.
- The decompiled source must not be "cleaned up" for style. Every edit is a patch with a determinism or build reason.
- Linux Steamworks assemblies do not match the Windows API surface. Stub, do not port, Steam code.
- `MathF` shims must match .NET Core's `MathF` operation order. Prefer `(float)Math.X` and record the choice.
