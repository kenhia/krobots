# Windows: `just` runs recipes through `sh`, which Windows does not ship — put
# Git for Windows' `usr\bin` on PATH (it holds `sh.exe`) or run from Git Bash.
# (Upstream's own requirement: "sh must be available in the PATH".)

# List available recipes
default:
    @just --list

# Run CI gates (lint, typecheck, tests)
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Apply formatting
fmt:
    cargo fmt

# Watch a segment in the window (e.g. `just watch --seed 7`)
watch *ARGS:
    cargo run -p krobots-shell -- {{ARGS}}

# Remake the viewer screenshots in docs/viewer (see its README)
shots:
    cargo run -p krobots-shell -- --seed 20261219 --screenshot docs/viewer/whole-field-tick-1614.png --at-tick 1614 --screenshot docs/viewer/fight-tick-1614.png --at-tick 1614 --fight --screenshot docs/viewer/launch-pads-tick-30.png --at-tick 30 --view 1280,450,4.5 --screenshot docs/viewer/segment-end.png
