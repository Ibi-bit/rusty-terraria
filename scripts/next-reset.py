#!/usr/bin/env python3
"""Print the earliest future OpenCode Go reset as an ISO-8601 UTC timestamp."""
from __future__ import annotations

import datetime as dt
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> int:
    try:
        raw = subprocess.check_output(
            [sys.executable, str(ROOT / "scripts" / "usage_guard.py"), "--json"],
            stderr=subprocess.DEVNULL,
            text=True,
        )
        usage = json.loads(raw)
    except Exception as error:  # noqa: BLE001 - best effort
        print(f"next-reset: {error}", file=sys.stderr)
        return 1

    now = dt.datetime.now(dt.timezone.utc)
    future: list[dt.datetime] = []
    for meter in ("weekly", "monthly", "rolling"):
        value = usage.get(meter, {}).get("resetsAt")
        if not value:
            continue
        try:
            when = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
        except ValueError:
            continue
        if when > now:
            future.append(when)
    if not future:
        return 1
    print(min(future).isoformat().replace("+00:00", "Z"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
