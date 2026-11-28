# wt

A prettier `git worktree list`.

## Image
<img width="641" height="84" alt="image" src="https://github.com/user-attachments/assets/3b7689f3-efaa-44a7-a728-e94a43c9df20" />

## Installation

Install globally so `wt` is available as a direct command from anywhere:

### Using `uv` (recommended)

```bash
# From a local clone
uv tool install .

# Or directly from git
uv tool install git+https://github.com/saychakra/git-rich-worktree.git
```

### Using `pipx`

```bash
pipx install .
```

### Using `pip`

```bash
pip install .
```

## Usage

Run inside any git repository:

```bash
wt
```

## Uninstall

Depending on how you installed it:

```bash
# uv
uv tool uninstall wt

# pipx
pipx uninstall wt

# pip
pip uninstall wt
```
