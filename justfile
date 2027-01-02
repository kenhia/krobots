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
    cargo clippy --release -p krobots-api -p krobots-sim -p krobots-scout -p krobots-teams -p krobots-run -p krobots-eval -- -D warnings
    cargo test

# Apply formatting
fmt:
    cargo fmt

# Watch a segment in the window (e.g. `just watch --seed 7`)
watch *ARGS:
    cargo run -p krobots-shell -- {{ARGS}}

# Longwatch vs Switchback. Space starts play, G swaps gates for the second leg.
watch-round seed gates:
    cargo run --release -p krobots-shell -- --seed {{seed}} --gates {{gates}} --program1 longwatch --gate1 Longwatch --program2 switchback --gate2 Switchback --speed 2 --paused

# First meeting highlights. Close the first window to open the next round.
watch-picks:
    just watch-round 1119 1-2
    just watch-round 1117 2-3

# Firefly vs Longwatch. Watch the mortar follow up a beam stun at tick 884.
watch-firefly:
    cargo run --release -p krobots-shell -- --seed 1101 --gates 1-2 --program1 firefly --gate1 Firefly --program2 longwatch --gate2 Longwatch --speed 2 --paused

# Pharos vs Switchback. Long beam at tick 247, close-range burst at 475.
watch-pharos:
    cargo run --release -p krobots-shell -- --seed 1101 --gates 1-2 --program1 pharos --gate1 Pharos --program2 switchback --gate2 Switchback --speed 2 --paused

# First preseason. Space starts each game, close its window for the next.
watch-preseason:
    cargo run --release -p krobots-shell -- --seed 1105 --gates 1-2 --program1 switchback --gate1 Switchback --program2 pharos --gate2 Pharos --speed 2 --paused
    cargo run --release -p krobots-shell -- --seed 1105 --gates 3-1 --program1 longwatch --gate1 Longwatch --program2 firefly --gate2 Firefly --speed 2 --paused
    cargo run --release -p krobots-shell -- --seed 1105 --gates 3-1 --program1 switchback --gate1 Switchback --program2 firefly --gate2 Firefly --speed 2 --paused
    cargo run --release -p krobots-shell -- --seed 1105 --gates 2-1 --program1 pharos --gate1 Pharos --program2 longwatch --gate2 Longwatch --speed 2 --paused

# Switchback starts at gate 3 against Longwatch at 1 on both new seeds.
watch-switchback:
    cargo run --release -p krobots-shell -- --seed 1106 --gates 3-1 --program1 switchback --gate1 Switchback --program2 longwatch --gate2 Longwatch --speed 2 --paused
    just watch-round 1107 1-3

# Verify all six preseason passes and the collector without playing games (Python 3.10+)
check-preseason python="":
    @py="{{python}}"; \
    if [ -z "$py" ]; then py="$(uv python find --offline 2>/dev/null || command -v python3 || command -v python)"; fi; \
    "$py" -B -m unittest discover -s tools -v && \
    "$py" -B tools/preseason_audit.py && \
    "$py" -B tools/gate_pressure.py && \
    "$py" -B tools/field_comparison.py

# Remake the viewer screenshots in docs/viewer (see its README)
shots:
    cargo run -p krobots-shell -- --seed 20261219 --screenshot docs/viewer/whole-field-tick-1591.png --at-tick 1591 --screenshot docs/viewer/fight-tick-1591.png --at-tick 1591 --fight --screenshot docs/viewer/launch-pads-tick-30.png --at-tick 30 --view 1280,450,4.5 --screenshot docs/viewer/segment-end.png

# The scout benchmark: three Scout net teams, ten scouts each (scout-2 §12)
bench-scouts:
    cargo test --release -p krobots-sim ten_scouts_a_team_benchmark -- --ignored --nocapture
