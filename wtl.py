#!/usr/bin/env python3
"""wtl: a prettier `git worktree list`. Requires: pip install rich"""

import subprocess
from pathlib import Path

from rich.console import Console
from rich.table import Table


def git(*args, cwd=None):
    r = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def parse_worktrees():
    trees, cur = [], {}
    for line in git("worktree", "list", "--porcelain").splitlines():
        if not line:
            if cur:
                trees.append(cur)
                cur = {}
            continue
        k, _, v = line.partition(" ")
        cur[k] = v
    if cur:
        trees.append(cur)
    return trees


def main():
    trees = parse_worktrees()
    if not trees:
        print("Not a git repo.")
        return

    here = git("rev-parse", "--show-toplevel")
    home = str(Path.home())

    table = Table(header_style="bold cyan", border_style="dim")
    for col in ("", "Branch", "Status", "Ahead/Behind", "Last commit", "Path"):
        table.add_column(col)

    for t in trees:
        path = t["worktree"]
        branch = t.get("branch", "").replace("refs/heads/", "")
        if "bare" in t:
            branch = "[dim](bare)[/]"
        elif not branch:
            branch = f"[yellow]detached @ {t.get('HEAD', '')[:7]}[/]"
        else:
            branch = f"[bold green]{branch}[/]"

        dirty = git("status", "--porcelain", cwd=path)
        status = (
            f"[red]✗ {len(dirty.splitlines())} changed[/]"
            if dirty
            else "[green]✓ clean[/]"
        )

        ab = git("rev-list", "--left-right", "--count", "HEAD...@{u}", cwd=path).split()
        ahead_behind = (
            f"[green]↑{ab[0]}[/] [red]↓{ab[1]}[/]" if len(ab) == 2 else "[dim]-[/]"
        )

        age = git("log", "-1", "--format=%cr", cwd=path) or "-"
        marker = "[bold yellow]*[/]" if path == here else ""
        short = path.replace(home, "~", 1)

        table.add_row(marker, branch, status, ahead_behind, age, f"[dim]{short}[/]")

    Console().print(table)


if __name__ == "__main__":
    main()
