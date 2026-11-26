#!/usr/bin/env python3
"""Live view of the agents OpenCode is running for this repo.

    ./scripts/agents-tui.py           # this repo
    ./scripts/agents-tui.py --all     # every project on the local server
    ./scripts/agents-tui.py --plain   # one-shot, for scripts

Click an agent (or use Up/Down) to watch its latest messages. PgUp/PgDn
scroll. Press `a` to include other projects and `q` to quit.

Talks to the local OpenCode 2 service over its loopback HTTP API. No
dependencies beyond Python 3 and its standard library.
"""

from __future__ import annotations

import argparse
import base64
import json
import locale
import os
import sys
import textwrap
import time
import urllib.parse
import urllib.request
from dataclasses import dataclass

try:
    import curses
except ImportError:  # --plain and --self-test still work on Windows
    curses = None

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REFRESH_SECONDS = 2.0


# ---------------------------------------------------------------- data


def state_dir() -> str:
    base = os.environ.get("XDG_STATE_HOME") or os.path.join(
        os.path.expanduser("~"), ".local", "state"
    )
    return os.path.join(base, "opencode")


class Api:
    """Small client for the local OpenCode server, with one reconnect retry."""

    def __init__(self) -> None:
        self._load()

    def _load(self) -> None:
        path = os.path.join(state_dir(), "service.json")
        try:
            with open(path, encoding="utf-8") as fh:
                info = json.load(fh)
            self.url = info["url"].rstrip("/")
            password = info["password"]
        except (OSError, KeyError, ValueError) as exc:
            raise RuntimeError(
                f"OpenCode service not found at {path}; start opencode first"
            ) from exc
        token = base64.b64encode(f"opencode:{password}".encode()).decode()
        self.headers = {"Accept": "application/json", "Authorization": f"Basic {token}"}

    def get(self, path: str):
        for attempt in (0, 1):
            try:
                req = urllib.request.Request(self.url + path, headers=self.headers)
                with urllib.request.urlopen(req, timeout=5) as resp:
                    return json.load(resp)
            except Exception:
                if attempt:
                    raise
                # The service may have restarted with a new port or password.
                self._load()


@dataclass
class Agent:
    id: str
    title: str
    agent: str
    directory: str
    model: str
    created: int
    updated: int
    tokens_in: int
    tokens_out: int
    cost: float

    def where(self, root: str) -> str:
        try:
            rel = os.path.relpath(self.directory, root)
        except ValueError:  # different drive on Windows
            return self.directory
        if rel == ".":
            return "repo"
        if rel.startswith(".."):
            return self.directory
        parts = rel.split(os.sep)
        if len(parts) > 1 and parts[0] == "worktrees":
            return parts[1]
        return rel


def load_agents(api: Api, root: str, show_all: bool) -> list[Agent]:
    active = api.get("/api/session/active")["data"]
    sessions = {s["id"]: s for s in api.get("/api/session")["data"]}
    agents = []
    for sid in active:
        session = sessions.get(sid)
        if session is None:  # active session outside the first page of the list
            session = api.get(f"/api/session/{urllib.parse.quote(sid)}")["data"]
        location = session.get("location") or {}
        directory = location.get("directory") or ""
        if not show_all and directory != root and not directory.startswith(root + os.sep):
            continue
        when = session.get("time") or {}
        tokens = session.get("tokens") or {}
        model = session.get("model") or {}
        agents.append(
            Agent(
                id=session["id"],
                title=session.get("title") or "(untitled)",
                agent=session.get("agent") or "?",
                directory=directory,
                model=model.get("id") or "?",
                created=int(when.get("created") or 0),
                updated=int(when.get("updated") or 0),
                tokens_in=int(tokens.get("input") or 0),
                tokens_out=int(tokens.get("output") or 0),
                cost=float(session.get("cost") or 0),
            )
        )
    agents.sort(key=lambda a: (a.agent != "build", a.agent, a.where(root), a.title))
    return agents


def load_messages(api: Api, session_id: str, limit: int = 24) -> list[dict]:
    sid = urllib.parse.quote(session_id)
    return api.get(f"/api/session/{sid}/message?limit={limit}&order=desc")["data"]


# ---------------------------------------------------------------- formatting


def fmt_age(ms: float) -> str:
    seconds = max(0, int(ms // 1000))
    if seconds < 60:
        return f"{seconds}s"
    minutes, _ = divmod(seconds, 60)
    if minutes < 60:
        return f"{minutes}m"
    hours, minutes = divmod(minutes, 60)
    return f"{hours}h{minutes:02d}m"


def fmt_tokens(count: int) -> str:
    if count >= 1_000_000:
        return f"{count / 1_000_000:.1f}M"
    if count >= 1000:
        return f"{count / 1000:.0f}k"
    return str(count)


TOOL_INPUT_KEYS = (
    "command",
    "filePath",
    "file_path",
    "path",
    "pattern",
    "url",
    "description",
    "query",
    "prompt",
    "name",
)


def tool_summary(part: dict) -> str:
    state = part.get("state") or {}
    data = state.get("input") or {}
    detail = ""
    for key in TOOL_INPUT_KEYS:
        value = data.get(key)
        if isinstance(value, str) and value.strip():
            detail = " ".join(value.split())
            break
    if not detail:
        for value in data.values():
            if isinstance(value, str) and value.strip():
                detail = " ".join(value.split())
                break
    status = state.get("status") or ""
    mark = {"running": "…", "completed": "✓", "error": "✗"}.get(status, "·")
    text = f"{mark} {part.get('name') or 'tool'}"
    if detail:
        text += f"  {detail}"
    return text[:300]


def wrapped(text: str, width: int) -> list[str]:
    lines = []
    for raw in text.expandtabs(4).splitlines() or [""]:
        lines.extend(
            textwrap.wrap(raw, width, replace_whitespace=False, drop_whitespace=True)
            or [""]
        )
    return lines


def message_lines(messages: list[dict], width: int) -> list[tuple[str, str]]:
    """Flatten newest-first API messages into (style, text) display lines."""
    lines: list[tuple[str, str]] = []
    ordered = list(reversed(messages))
    for index, message in enumerate(ordered):
        newest = index == len(ordered) - 1
        role = message.get("type") or ""
        if lines:
            lines.append(("", ""))
        for part in message.get("content") or []:
            kind = part.get("type")
            if kind == "text":
                text = (part.get("text") or "").strip()
                if not text:
                    continue
                prefix = "you › " if role == "user" else ""
                style = "user" if role == "user" else "text"
                lines.extend((style, line) for line in wrapped(prefix + text, width))
            elif kind == "tool":
                lines.extend(("tool", line) for line in wrapped(tool_summary(part), width))
            elif kind == "reasoning" and newest:
                text = " ".join((part.get("text") or "").split())
                if text:
                    clipped = text[:180] + ("…" if len(text) > 180 else "")
                    lines.append(("reason", clipped))
    return lines


def clip(text: str, width: int) -> str:
    if width <= 0:
        return ""
    return text if len(text) <= width else text[: width - 1] + "…"


# ---------------------------------------------------------------- curses ui


class State:
    def __init__(self, show_all: bool) -> None:
        self.agents: list[Agent] = []
        self.selected_id: str | None = None
        self.messages: list[dict] = []
        self.message_id: str | None = None
        self.follow = True
        self.top = 0
        self.last_count = 0
        self.last_height = 0
        self.error = ""
        self.show_all = show_all
        self.list_first = 0

    @property
    def selected(self) -> int:
        for index, agent in enumerate(self.agents):
            if agent.id == self.selected_id:
                return index
        return 0


PAIR_TITLE = 1
PAIR_RUN = 2
PAIR_AGENT = 3
PAIR_TOOL = 4
PAIR_USER = 5
PAIR_ERROR = 6


def color(pair: int, extra: int = 0) -> int:
    if curses is None or not curses.has_colors():
        return extra
    return curses.color_pair(pair) | extra


def setup(stdscr) -> None:
    try:
        curses.curs_set(0)
    except curses.error:
        pass
    if curses.has_colors():
        curses.start_color()
        try:
            curses.use_default_colors()
            background = -1
        except curses.error:
            background = curses.COLOR_BLACK
        curses.init_pair(PAIR_TITLE, curses.COLOR_CYAN, background)
        curses.init_pair(PAIR_RUN, curses.COLOR_GREEN, background)
        curses.init_pair(PAIR_AGENT, curses.COLOR_CYAN, background)
        curses.init_pair(PAIR_TOOL, curses.COLOR_YELLOW, background)
        curses.init_pair(PAIR_USER, curses.COLOR_MAGENTA, background)
        curses.init_pair(PAIR_ERROR, curses.COLOR_RED, background)
    stdscr.keypad(True)
    stdscr.timeout(250)
    try:
        curses.mousemask(curses.ALL_MOUSE_EVENTS)
    except curses.error:
        pass


def put(stdscr, y: int, x: int, text: str, attr: int = 0, width: int | None = None) -> None:
    height, total = stdscr.getmaxyx()
    if y < 0 or y >= height or x < 0 or x >= total:
        return
    if width is None:
        width = total - x
    if width <= 0:
        return
    try:
        stdscr.addstr(y, x, text[:width], attr)
    except curses.error:
        pass


def line(stdscr, y: int, x: int, width: int) -> None:
    if width <= 0:
        return
    try:
        stdscr.hline(y, x, curses.ACS_HLINE, width)
    except curses.error:
        pass


def shorten_home(path: str) -> str:
    home = os.path.expanduser("~")
    return "~" + path[len(home) :] if path.startswith(home + os.sep) else path


def refresh(state: State, api: Api | None, root: str) -> Api | None:
    try:
        if api is None:
            api = Api()
        state.agents = load_agents(api, root, state.show_all)
        if state.selected_id not in {a.id for a in state.agents}:
            state.selected_id = state.agents[0].id if state.agents else None
            state.messages = []
            state.message_id = None
            state.follow = True
            state.top = 0
        state.error = ""
    except Exception as exc:  # keep the last good view, show the reason
        state.error = str(exc).splitlines()[0][:200]
    return api


def refresh_messages(state: State, api: Api | None) -> Api | None:
    agent = next((a for a in state.agents if a.id == state.selected_id), None)
    if agent is None:
        state.messages = []
        state.message_id = None
        return api
    try:
        if api is None:
            api = Api()
        state.messages = load_messages(api, agent.id)
        state.message_id = agent.id
    except Exception as exc:
        state.error = str(exc).splitlines()[0][:200]
    return api


def draw(stdscr, state: State, root: str, interval: float) -> None:
    height, width = stdscr.getmaxyx()
    stdscr.erase()
    now = time.time() * 1000

    left = max(24, min(46, width // 3))
    detail_x = left + 2
    detail_width = max(1, width - detail_x)
    body_top = 2
    body_bottom = height - 1
    body_height = max(0, body_bottom - body_top)

    clock = time.strftime("%H:%M:%S")
    status = f"offline · {clock}" if state.error else f"{len(state.agents)} running · {clock}"
    put(stdscr, 0, 1, "AGENTS", color(PAIR_TITLE, curses.A_BOLD))
    label = "all projects" if state.show_all else os.path.basename(root)
    put(stdscr, 0, 8, clip(label, max(0, width - 30)), curses.A_DIM)
    if width - len(status) - 1 > 0:
        put(stdscr, 0, width - len(status) - 1, status,
            color(PAIR_RUN) if not state.error else color(PAIR_ERROR))
    line(stdscr, 1, 0, width)

    # Left: the running agents.
    selected = state.selected
    per_page = max(1, body_height // 2)
    first = 0
    if selected >= per_page:
        first = selected - per_page + 1
    state.list_first = first

    if not state.agents:
        put(stdscr, body_top + 1, 2, "No agents running.", curses.A_DIM)
        put(stdscr, body_top + 3, 1, clip("a  all projects", left - 2), curses.A_DIM)
    for offset, agent in enumerate(state.agents[first:]):
        index = first + offset
        y = body_top + offset * 2
        if y + 1 >= body_bottom:
            break
        is_selected = index == selected
        reverse = curses.A_REVERSE if is_selected else 0
        if is_selected:
            put(stdscr, y, 0, " " * left, reverse)
            put(stdscr, y + 1, 0, " " * left, reverse)

        age = fmt_age(now - agent.created)
        heading = f"● {agent.agent}"
        put(stdscr, y, 1, clip(heading, left - len(age) - 3), color(PAIR_AGENT, curses.A_BOLD) | reverse)
        put(stdscr, y, left - len(age) - 1, age, curses.A_DIM | reverse)

        sub = f"  {agent.where(root)} · {agent.title}"
        put(stdscr, y + 1, 0, clip(sub, left), curses.A_DIM | reverse)

    try:
        stdscr.vline(body_top, left, curses.ACS_VLINE, body_height)
    except curses.error:
        pass

    # Right: live detail for the clicked agent.
    agent = state.agents[selected] if state.agents else None
    y = body_top
    if agent is None:
        empty = "Nothing running on this server." if state.show_all else "Nothing running in this repo."
        put(stdscr, y + 1, detail_x, empty, curses.A_DIM)
        if not state.show_all:
            put(stdscr, y + 3, detail_x, "Start the fanout, then watch it here:", curses.A_DIM)
            put(stdscr, y + 4, detail_x, "  ./scripts/fanout.sh tasks/map-core.tsv")
            put(stdscr, y + 6, detail_x, "a  include every project", curses.A_DIM)
        if state.error:
            put(stdscr, y + 8, detail_x, clip("⚠ " + state.error, detail_width), color(PAIR_ERROR))
    else:
        put(stdscr, y, detail_x, clip(agent.title, detail_width), color(PAIR_TITLE, curses.A_BOLD))
        put(stdscr, y + 1, detail_x,
            clip(f"{agent.agent} · {agent.model} · running {fmt_age(now - agent.created)}", detail_width),
            color(PAIR_AGENT))
        put(stdscr, y + 2, detail_x, clip(shorten_home(agent.directory), detail_width), curses.A_DIM)
        meta = (f"{fmt_tokens(agent.tokens_in)} in · {fmt_tokens(agent.tokens_out)} out"
                f" · ${agent.cost:.2f} · updated {fmt_age(now - agent.updated)} ago")
        put(stdscr, y + 3, detail_x, clip(meta, detail_width), curses.A_DIM)

        message_top = y + 5
        view_height = max(1, body_bottom - message_top)
        if state.message_id != agent.id:
            line(stdscr, y + 4, detail_x, detail_width)
            put(stdscr, message_top + 1, detail_x, "loading…", curses.A_DIM)
            state.last_count = 0
            state.last_height = view_height
        else:
            lines = message_lines(state.messages, max(10, detail_width))
            state.last_count = len(lines)
            state.last_height = view_height
            if state.follow:
                state.top = max(0, len(lines) - view_height)
            else:
                state.top = min(state.top, max(0, len(lines) - view_height))
            visible = lines[state.top : state.top + view_height]
            if not visible:
                put(stdscr, message_top, detail_x, "waiting for output…", curses.A_DIM)
            for row, (style, text) in enumerate(visible):
                attr = {
                    "text": 0,
                    "user": color(PAIR_USER),
                    "tool": color(PAIR_TOOL),
                    "reason": curses.A_DIM,
                    "": curses.A_DIM,
                }.get(style, 0)
                put(stdscr, message_top + row, detail_x, clip(text, detail_width), attr)

            label = ""
            if len(lines) > view_height:
                position = f"{state.top + 1}-{min(len(lines), state.top + view_height)}/{len(lines)}"
                label = f" {position} "
            line(stdscr, y + 4, detail_x, max(0, detail_width - len(label)))
            if label:
                put(stdscr, y + 4, detail_x + detail_width - len(label), label, curses.A_DIM)

    # Footer: keys, or the current error.
    interval_label = f"{interval:.0f}s"
    if state.error:
        put(stdscr, body_bottom, 1,
            clip("⚠ " + state.error, max(1, width - len(interval_label) - 4)),
            color(PAIR_ERROR))
    else:
        keys = "↑↓/click agent · PgUp/PgDn scroll · r refresh · a all · q quit"
        put(stdscr, body_bottom, 1, clip(keys, max(1, width - len(interval_label) - 4)),
            curses.A_DIM)
    put(stdscr, body_bottom, max(1, width - len(interval_label) - 1),
        interval_label, curses.A_DIM)

    stdscr.refresh()


def select(state: State, index: int) -> None:
    if 0 <= index < len(state.agents):
        agent = state.agents[index]
        if state.selected_id != agent.id:
            state.selected_id = agent.id
            state.messages = []
            state.message_id = None
            state.follow = True
            state.top = 0


def scroll(state: State, delta: int) -> None:
    view = max(1, state.last_height)
    if state.follow:
        state.top = max(0, state.last_count - view)
        state.follow = False
    limit = max(0, state.last_count - view)
    state.top = min(max(0, state.top + delta), limit)
    if state.top >= limit:
        state.follow = True


def run_tui(stdscr, root: str, interval: float, show_all: bool) -> None:
    setup(stdscr)
    state = State(show_all)
    api: Api | None = None
    next_refresh = 0.0
    next_messages = 0.0

    while True:
        now = time.monotonic()
        if now >= next_refresh:
            api = refresh(state, api, root)
            next_messages = 0.0
            next_refresh = now + interval
        if now >= next_messages:
            api = refresh_messages(state, api)
            next_messages = now + interval
        draw(stdscr, state, root, interval)

        try:
            key = stdscr.getch()
        except curses.error:
            continue
        if key == -1:
            continue
        if key in (27, ord("q")):
            return
        if key in (curses.KEY_UP, ord("k")):
            select(state, state.selected - 1)
            if state.selected_id:
                next_messages = 0.0
        elif key in (curses.KEY_DOWN, ord("j")):
            select(state, state.selected + 1)
            if state.selected_id:
                next_messages = 0.0
        elif key == curses.KEY_PPAGE:
            scroll(state, -max(1, state.last_height - 1))
        elif key == curses.KEY_NPAGE:
            scroll(state, max(1, state.last_height - 1))
        elif key == curses.KEY_HOME:
            state.follow = False
            state.top = 0
        elif key == curses.KEY_END:
            state.follow = True
        elif key == ord("r"):
            next_refresh = 0.0
            next_messages = 0.0
        elif key == ord("a"):
            state.show_all = not state.show_all
            next_refresh = 0.0
        elif key == curses.KEY_MOUSE:
            try:
                _, mouse_x, mouse_y, _, button = curses.getmouse()
            except curses.error:
                continue
            wheel_up = getattr(curses, "BUTTON4_PRESSED", 0)
            wheel_down = getattr(curses, "BUTTON5_PRESSED", 0)
            if button & wheel_up:
                scroll(state, -3)
            elif button & wheel_down:
                scroll(state, 3)
            elif mouse_y >= 2 and mouse_y < stdscr.getmaxyx()[0] - 1:
                if mouse_x < max(24, min(46, stdscr.getmaxyx()[1] // 3)):
                    index = state.list_first + (mouse_y - 2) // 2
                    select(state, index)
                    if state.selected_id:
                        next_messages = 0.0


# ---------------------------------------------------------------- plain / tests


def run_plain(root: str, show_all: bool) -> int:
    try:
        api = Api()
        agents = load_agents(api, root, show_all)
    except Exception as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    now = time.time() * 1000
    for agent in agents:
        print(f"{agent.agent:<8} {agent.where(root):<12} {fmt_age(now - agent.created):>5}  {agent.title}")
    if not agents:
        print("no agents running" + ("" if show_all else f" in {root}"))
    return 0


def self_test() -> None:
    assert fmt_age(90_000) == "1m"
    assert fmt_age(3_600_000) == "1h00m"
    assert fmt_tokens(1_500_000) == "1.5M"

    part = {
        "type": "tool",
        "name": "shell",
        "state": {"status": "running", "input": {"command": "cargo test\n--all"}},
    }
    assert tool_summary(part) == "… shell  cargo test --all"

    messages = [
        {
            "type": "assistant",
            "content": [
                {"type": "reasoning", "text": "thinking hard"},
                {"type": "text", "text": "hello\nworld"},
                {"type": "tool", "name": "read", "state": {"status": "completed", "input": {"filePath": "src/main.rs"}}},
            ],
        }
    ]
    text = "\n".join(line for _, line in message_lines(messages, 80))
    assert "hello" in text and "world" in text
    assert "read" in text and "src/main.rs" in text
    assert "thinking hard" in text
    print("self-test ok")


def main() -> int:
    parser = argparse.ArgumentParser(description="Live TUI of running OpenCode agents.")
    parser.add_argument("--all", action="store_true", help="include every project, not just this repo")
    parser.add_argument("--plain", action="store_true", help="print running agents once and exit")
    parser.add_argument("--self-test", action="store_true", help="run offline sanity checks")
    parser.add_argument("--interval", type=float, default=REFRESH_SECONDS, help="refresh seconds (default 2)")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return 0
    if args.plain:
        return run_plain(ROOT, args.all)
    if curses is None:
        print("error: this dashboard needs a curses-capable Python (Linux/macOS)", file=sys.stderr)
        return 1

    locale.setlocale(locale.LC_ALL, "")
    curses.wrapper(run_tui, ROOT, max(0.5, args.interval), args.all)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
