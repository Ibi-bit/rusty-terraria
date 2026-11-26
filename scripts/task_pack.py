#!/usr/bin/env python3
"""Build a self-contained porting pack: task, oracle slice, exemplar, test template.

Usage:
    scripts/task_pack.py npc 692 [--name orca] [--dump /tmp/npc692-a]
    scripts/task_pack.py projectile 76

The pack goes to /tmp/task-packs/<kind>-<id>/ and contains only the lines a
porter needs. This is the token-saving path: workers read the pack, not the
2 MB decompiled source.
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
DEFAULT_TSV = Path("/tmp/oracle-entities.tsv")
DEFAULT_DUMP_ROOT = Path("/tmp")
FALLBACK_NPC_TEST = REPO / "crates/terraria/tests/npc_granite_flyer.rs"
FALLBACK_PROJECTILE_TEST = REPO / "crates/terraria/tests/projectile_beach_ball.rs"

# A covered style to show the worker when its own style is new.
STYLE_FALLBACK = {
    11: 32,
    16: 44,
    27: 15,
    28: 15,
    46: 45,
    47: 45,
    48: 45,
    50: 54,
    51: 57,
    52: 57,
    53: 57,
    62: 38,
    63: 38,
    64: 2,
    65: 2,
    66: 3,
    67: 3,
    68: 3,
    70: 20,
    71: 3,
    72: 25,
    73: 76,
    74: 76,
    75: 20,
    77: 79,
    78: 79,
    81: 79,
    82: 45,
    83: 43,
    84: 4,
    86: 42,
    87: 25,
    88: 43,
    90: 6,
    92: 4,
    94: 79,
    95: 85,
    96: 85,
    97: 85,
    100: 79,
    101: 79,
    105: 49,
    107: 32,
    108: 32,
    109: 26,
    110: 61,
    111: 85,
    117: 44,
    120: 60,
    121: 15,
    122: 42,
    126: 25,
}


def fail(message: str) -> "NoReturn":
    print(f"task_pack: {message}", file=sys.stderr)
    raise SystemExit(1)


def skip_literal(text: str, i: int) -> int:
    """Return the index just past a string or char literal starting at i."""
    quote = text[i]
    if quote == "@" and i + 1 < len(text) and text[i + 1] == '"':
        i += 2
        while i < len(text):
            if text[i] == '"':
                if i + 1 < len(text) and text[i + 1] == '"':
                    i += 2
                    continue
                return i + 1
            i += 1
        return i
    if quote == '"':
        i += 1
        while i < len(text):
            if text[i] == "\\":
                i += 2
                continue
            if text[i] == '"':
                return i + 1
            i += 1
        return i
    if quote == "'":
        i += 1
        while i < len(text):
            if text[i] == "\\":
                i += 2
                continue
            if text[i] == "'":
                return i + 1
            i += 1
        return i
    return i + 1


def match_brace(text: str, open_index: int) -> int:
    depth = 0
    i = open_index
    while i < len(text):
        char = text[i]
        if char == "/" and i + 1 < len(text) and text[i + 1] == "/":
            newline = text.find("\n", i)
            if newline == -1:
                return len(text) - 1
            i = newline + 1
            continue
        if char == "/" and i + 1 < len(text) and text[i + 1] == "*":
            end = text.find("*/", i + 2)
            i = len(text) if end == -1 else end + 2
            continue
        if char == "@" and i + 1 < len(text) and text[i + 1] == '"':
            i = skip_literal(text, i)
            continue
        if char in ('"', "'"):
            i = skip_literal(text, i)
            continue
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced brace")


def method_blocks(text: str, name: str):
    pattern = re.compile(
        r"\b(?:public|private|protected|internal)?\s*(?:static\s+)?(?:void|int|float|double|bool)\s+"
        + re.escape(name)
        + r"\s*\("
    )
    for match in pattern.finditer(text):
        open_index = text.find("{", match.end())
        semicolon = text.find(";", match.end())
        if open_index == -1 or (semicolon != -1 and semicolon < open_index):
            continue
        try:
            close_index = match_brace(text, open_index)
        except ValueError:
            continue
        yield match.start(), open_index, close_index


def line_range(text: str, start: int, end: int) -> tuple[int, int]:
    first = text.count("\n", 0, start) + 1
    last = text.count("\n", 0, end) + 1
    return first, last


def block_from_match(text: str, match: re.Match) -> str:
    open_index = text.find("{", match.end())
    if open_index == -1:
        semicolon = text.find(";", match.end())
        return text[match.start() : semicolon + 1]
    close_index = match_brace(text, open_index)
    return text[match.start() : close_index + 1]


def find_type_block(text: str, kind: str, npc_type: int) -> tuple[str, int] | None:
    for start, open_index, close_index in method_blocks(text, "SetDefaults"):
        body = text[open_index:close_index]
        exact = re.search(
            rf"(?:else\s+)?if\s*\(\s*[Tt]ype\s*==\s*{npc_type}\b", body
        )
        loose = re.search(rf"\b[Tt]ype\s*==\s*{npc_type}\b", body)
        match = exact or loose
        if match:
            return block_from_match(body, match), open_index + match.start()
    return None


def find_ai_block(text: str, style: int) -> tuple[str, str] | None:
    for name in (f"AI_{style:03d}", f"AI_{style}"):
        for start, open_index, close_index in method_blocks(text, name):
            return text[start : close_index + 1], f"method {name}"
    for start, open_index, close_index in method_blocks(text, "AI"):
        body = text[open_index:close_index]
        match = re.search(rf"\baiStyle\s*==\s*{style}\b", body)
        if match:
            return block_from_match(body, match), f"AI() branch aiStyle == {style}"
    match = re.search(rf"\baiStyle\s*==\s*{style}\b", text)
    if match:
        return block_from_match(text, match), f"top-level aiStyle == {style}"
    return None


def load_meta(kind: str, npc_type: int) -> dict[str, str]:
    if not DEFAULT_TSV.exists():
        return {}
    for line in DEFAULT_TSV.read_text(errors="ignore").splitlines():
        fields = line.split("\t")
        if len(fields) < 2 or fields[0] != kind or fields[1] != str(npc_type):
            continue
        if kind == "npc":
            names = ["kind", "type", "width", "height", "life", "damage", "defense", "ai_style"]
        else:
            names = ["kind", "type", "width", "height", "ai_style", "time_left"]
        return dict(zip(names, fields))
    return {}


def id_name(kind: str, npc_type: int) -> str | None:
    path = REPO / f"crates/terraria/src/ids/{kind}.rs"
    if not path.exists():
        return None
    pattern = re.compile(r"pub const (\w+): (?:i16|u16) = (-?\d+);")
    for match in pattern.finditer(path.read_text()):
        if int(match.group(2)) == npc_type:
            return match.group(1)
    return None


def snake(name: str) -> str:
    if "_" in name:
        return name.lower()
    value = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name)
    return value.lower()


def rust_style_functions(style: int) -> list[str]:
    path = REPO / "crates/terraria/src/npc.rs"
    if not path.exists():
        return []
    text = path.read_text()
    pattern = re.compile(rf"fn (ai_0*{style}_\w+)\s*\(")
    return [match.group(1) for match in pattern.finditer(text)]


def extract_rust_function(name: str) -> str | None:
    path = REPO / "crates/terraria/src/npc.rs"
    text = path.read_text()
    match = re.search(rf"\bfn {re.escape(name)}\s*\(", text)
    if not match:
        return None
    open_index = text.find("{", match.end())
    close_index = match_brace(text, open_index)
    start = text.rfind("\n", 0, match.start()) + 1
    return text[start : close_index + 1]


def test_template(
    kind: str, rust_name: str, display: str, const_name: str, npc_type: int, dump_dir: Path
) -> str:
    if kind == "npc":
        source = FALLBACK_NPC_TEST.read_text()
        source = source.replace("Granite Flyer", display)
        source = source.replace("granite_flyer", rust_name)
        source = source.replace("GRANITE_FLYER", const_name)
        source = source.replace("/tmp/npc483-a", str(dump_dir))
        source = source.replace("type-483", f"type-{npc_type}")
        source = source.replace("type 483", f"type {npc_type}")
        source = source.replace("483", str(npc_type))
        note = "// Generic single-NPC replay template. Adapt for multi-NPC dumps.\n"
    else:
        source = FALLBACK_PROJECTILE_TEST.read_text()
        source = source.replace("Beach Ball", display)
        source = source.replace("beach_ball", rust_name)
        source = source.replace("/tmp/proj155-a", str(dump_dir))
        source = source.replace("type 155", f"type {npc_type}")
        source = source.replace("155", str(npc_type))
        note = "// Generic single-projectile replay template.\n"
    return note + source


def dump_summary(kind: str, npc_type: int, dump_dir: Path) -> str:
    if not dump_dir.is_dir():
        return f"no dumps at {dump_dir}\n"
    ticks = sorted(dump_dir.glob("tick-*.bin"))
    if not ticks:
        return f"no tick-*.bin under {dump_dir}\n"
    last = ticks[-1]
    binary = REPO / "target/debug/dump-inspect"
    flag = "--npc-type" if kind == "npc" else "--projectile-type"
    if binary.exists():
        command = [str(binary), str(last), flag, str(npc_type)]
    else:
        command = [
            "cargo",
            "run",
            "-q",
            "-p",
            "terraria-dump",
            "--bin",
            "dump-inspect",
            "--",
            str(last),
            flag,
            str(npc_type),
        ]
    result = subprocess.run(command, cwd=REPO, text=True, capture_output=True)
    if result.returncode != 0:
        return result.stdout + result.stderr
    return f"last tick: {last.name}\n{result.stdout}"


def anchors(kind: str) -> str:
    path = REPO / f"crates/terraria/src/{kind}.rs"
    if not path.exists():
        return ""
    patterns = ["match self.ai_style", "NPC.Center", "fn from_stats"]
    lines = []
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if any(pattern in line for pattern in patterns):
            lines.append(f"{number}: {line.strip()}")
    return "\n".join(lines) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind", choices=["npc", "projectile"])
    parser.add_argument("type", type=int)
    parser.add_argument("--name", help="Rust constructor suffix, e.g. orca")
    parser.add_argument("--dump", help="dump directory")
    parser.add_argument("--out", help="output directory")
    parser.add_argument("--no-dump", action="store_true")
    args = parser.parse_args()

    base = Path(
        os.environ.get(
            "ORACLE_SRC",
            str(Path.home() / "terraria-oracle/src/Terraria1461/Terraria"),
        )
    )
    source_path = base / ("NPC.cs" if args.kind == "npc" else "Projectile.cs")
    if not source_path.exists():
        fail(f"oracle source not found: {source_path} (set ORACLE_SRC)")

    text = source_path.read_text()
    meta = load_meta(args.kind, args.type)
    style = int(meta.get("ai_style", "0")) if meta else 0
    name = args.name or id_name(args.kind, args.type) or f"npc_{args.type}"
    rust_name = snake(name)
    display = name.replace("_", " ").title()

    type_block = find_type_block(text, args.kind, args.type)
    if type_block is None:
        fail(f"no SetDefaults block for {args.kind} {args.type}")
    type_code, type_offset = type_block
    type_start, type_end = line_range(text, type_offset, type_offset + len(type_code))
    ai = find_ai_block(text, style) if style else None

    out = Path(args.out or f"/tmp/task-packs/{args.kind}-{args.type}")
    out.mkdir(parents=True, exist_ok=True)

    oracle_lines = [f"// {source_path} lines {type_start}-{type_end}"]
    oracle_lines.append("// --- SetDefaults ---")
    oracle_lines.append(type_code)
    if ai:
        ai_code, ai_label = ai
        oracle_lines.append(f"\n// --- {ai_label} ---")
        oracle_lines.append(ai_code)
    else:
        oracle_lines.append("\n// --- no AI block found; inspect AI() dispatch ---")
    (out / "oracle-slice.cs").write_text("\n".join(oracle_lines) + "\n")

    exemplar_style = style if rust_style_functions(style) else STYLE_FALLBACK.get(style, 3)
    functions = rust_style_functions(exemplar_style)
    exemplar_code = extract_rust_function(functions[0]) if functions else None
    (out / "exemplar.rs").write_text(
        exemplar_code
        or "// No close Rust exemplar found. Use ai_003_fighters as the shape.\n"
    )
    const_name = id_name(args.kind, args.type) or f"{args.kind.upper()}_{args.type}"
    prefix = "npc" if args.kind == "npc" else "proj"
    dump_dir = Path(args.dump or f"/tmp/{prefix}{args.type}-a")
    (out / "test-template.rs").write_text(
        test_template(args.kind, rust_name, display, const_name, args.type, dump_dir)
    )

    (out / "dump.txt").write_text(
        "not requested\n" if args.no_dump else dump_summary(args.kind, args.type, dump_dir)
    )

    meta_lines = [f"{key}={value}" for key, value in meta.items()]
    meta_lines.append(f"name={name}")
    meta_lines.append(f"rust_name={rust_name}")
    meta_lines.append(f"style={style}")
    meta_lines.append(f"oracle_source={source_path}")
    old_style = style if rust_style_functions(style) else STYLE_FALLBACK.get(style, 3)
    meta_lines.append(f"exemplar_style={old_style}")
    (out / "meta.txt").write_text("\n".join(meta_lines) + "\n")
    (out / "anchors.txt").write_text(anchors(args.kind))

    test_name = f"{args.kind}_{rust_name}"
    prompt = f"""# Port {display} ({args.kind} type {args.type}, aiStyle {style})

Work only in this worktree. Read only these pack files:
- `{out}/oracle-slice.cs` (the exact C# SetDefaults and AI)
- `{out}/exemplar.rs` (one covered Rust AI of the same shape)
- `{out}/test-template.rs`
- `{out}/dump.txt`
- `{out}/meta.txt`

Do NOT open `NPC.cs`, `Projectile.cs`, or the whole `npc.rs`. Use `rg -n` for
a helper name and read only that function.

## Facts

{chr(10).join(meta_lines)}

## Steps

1. Add `Npc::{rust_name}` next to the other constructors, using `from_stats`.
2. Add the dispatch arm for `aiStyle {style}`, keeping the match sorted.
3. Port the AI block exactly; match float order. Add fields only if the AI
   needs them.
4. Make `crates/terraria/tests/{test_name}.rs` replay `{dump_dir}` and compare
   every active record within 1e-4.
5. Run:
   `ORACLE_TILES=/tmp/oracle-tiles.bin cargo test -q --test {test_name}`
6. Commit `port({args.kind}): add {display} ({args.kind} type {args.type}, aiStyle {style})`.

Stop when the test passes. No refactors, no docs, no extra tests.
Report at most 4 lines: commit hash, test result, files changed, mismatches.
"""
    (out / "prompt.md").write_text(prompt)

    print(out)


if __name__ == "__main__":
    main()
