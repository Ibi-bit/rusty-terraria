#!/usr/bin/env python3
"""Stop work when the OpenCode Go monthly allowance reaches a threshold.

Reads the active OpenCode credential from the local database and calls the
official usage endpoint. The token is never printed.

Exit codes:
  0  monthly usage is below the stop threshold
  1  monthly usage is at or above the threshold
  3  usage is unavailable (no credential, network or auth error)
"""
from __future__ import annotations

import argparse
import json
import os
import sqlite3
import sys
import urllib.request
from pathlib import Path

DATA = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local" / "share")
DB = DATA / "opencode" / "opencode.db"
URL = "https://opencode.ai/zen/go/v1/usage"


def credential() -> tuple[str, str] | None:
    if not DB.exists():
        return None
    con = sqlite3.connect(f"{DB.as_uri()}?mode=ro", uri=True, timeout=5)
    try:
        row = con.execute(
            "select value from credential where integration_id = 'opencode' and active = 1"
        ).fetchone()
    finally:
        con.close()
    if not row:
        return None
    value = json.loads(row[0])
    token = value.get("access")
    org = value.get("metadata", {}).get("orgID")
    return (token, org) if token and org else None


def fetch(token: str, org: str) -> dict:
    request = urllib.request.Request(
        URL,
        headers={
            "Authorization": f"Bearer {token}",
            "x-opencode-org-id": org,
            "User-Agent": "opencode-usage-guard",
        },
    )
    with urllib.request.urlopen(request, timeout=20) as response:
        return json.loads(response.read())


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stop", type=float, default=35.0, help="monthly percent limit")
    parser.add_argument("--json", action="store_true", help="print the raw usage JSON")
    parser.add_argument("--quiet", action="store_true", help="print nothing below the limit")
    args = parser.parse_args()

    cred = credential()
    if cred is None:
        print("usage guard: no active OpenCode credential", file=sys.stderr)
        return 3
    try:
        usage = fetch(*cred)["usage"]
    except Exception as error:  # noqa: BLE001 - report and fail open
        print(f"usage guard: usage unavailable: {error}", file=sys.stderr)
        return 3

    if args.json:
        print(json.dumps(usage))
    monthly = usage.get("monthly", {})
    percent = monthly.get("percent")
    if percent is None:
        print("usage guard: no monthly meter", file=sys.stderr)
        return 3
    if not args.quiet and not args.json:
        print(
            f"monthly={percent}% rolling={usage.get('rolling', {}).get('percent')}% "
            f"weekly={usage.get('weekly', {}).get('percent')}% stop={args.stop:g}%",
            file=sys.stderr,
        )
    return 1 if percent >= args.stop else 0


if __name__ == "__main__":
    raise SystemExit(main())
