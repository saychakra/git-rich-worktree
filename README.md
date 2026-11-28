# wt

A prettier `git worktree list`. All major git worktree operations are would still use the basic syntax, this is just for a better view of the different git worktrees.

## Installation

Install globally so `wt` is available as a direct command from anywhere:

### Prebuilt binary (macOS & Linux)

```bash
curl -fsSL https://raw.githubusercontent.com/saychakra/git-rich-worktree/main/install.sh | sh
```

### Using `cargo`

```bash
# From a local clone
cargo install --path .

# Or directly from git
cargo install --git https://github.com/saychakra/git-rich-worktree.git
```

## Usage

Run inside any git repository:

```bash
wt
```

## Uninstall

```bash
# If installed via install.sh
rm -f ~/.local/bin/wt

# If installed via cargo
cargo uninstall wt
```
