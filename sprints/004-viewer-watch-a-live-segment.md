# 004 — Viewer: watch a live segment

korg proposal 5576, work item 5575. Branch `004-viewer-watch-a-live-segment`.
Overseen sprint: Opus implements as a background subagent,
unattended; the overseer reviews the finished slice before the push. No rule
changes, so Astra is not needed.

Spec: work item 5575 (chosen by Ken on 2026-12-19, "Build that slice") and
[docs/look.md](../docs/look.md). Pattern, read only: ksim's `ksim-shell`
(eframe 0.38, the same window set-up, the same unattended screenshot idea).
No code is shared with ksim.

## Goal

A window, `krobots`, that plays a Crossroads segment live and shows ground
truth: the field, plain unit shapes with their state, beams and lobs, pan
and zoom, playback controls, a score overlay, and a screenshot mode so it
can be checked with nobody watching.

## Premise check (start of sprint)

- 5575: premise holds. There was no `krobots-shell` crate; the simulator
  had no window or GPU dependency. Most of what the viewer needs was already
  public on `Segment` (units, shots, lobs, lobs in flight, hits, scores,
  teams, ending). Missing: the field, unit specifications (radius, beam
  range for a beam that met nothing, reboot ticks) and the launch pads with
  their opening ticks.

Replay hashes before the sprint (`cargo run -p krobots-run -- --seed N`):

- `--seed 20261219`: `0x987ea08d31815b85`
- `--seed 7`: `0xe74e334496dfd69b`

## Log

### The simulator: read-only ground truth

`crates/krobots-sim/src/segment/spectator.rs` adds four read-only methods on
`Segment`: `field()`, `rules()`, `unit_spec(gate, roster_index)` and
`pads()` (with `PadSummary { gate, roster_index, disc, opens_on }` and
`closed_after(played)`). A controller is given a `View` and never the
`Segment`, so none of them is reachable from a controller. A test checks
that reading them leaves the state hash alone and that a pad reads closed
until its unit appears.

### The window: `krobots-shell`, binary `krobots`

eframe 0.38 (wgpu, winit, egui), as ksim. Drawing is egui shapes; with at
most a few dozen units there is no call for ksim's instanced GPU pass. The
crate is a thin window over plain, tested modules:

- `viewport.rs`: centre in metres and points a metre over a canvas; fit,
  framing two points, pan, zoom about the pointer, limits (from half the
  fitted scale to 40 points a metre, where an XS scout is 240 points
  across).
- `palette.rs`: every colour from docs/look.md, three new team colours,
  shot tints. A test simulates protanopia, deuteranopia and tritanopia
  (Machado, Oliveira and Fernandes 2009) and requires every pair of team
  colours to stay at least 25 CIELAB units apart under each, and under
  normal vision.
- `scene.rs`: the segment to `Mark`s in field metres, back to front. Sizes
  are metres (bodies, pads, blasts), screen points (shot lines) or *lights*,
  the larger of a fraction of the body and a screen minimum, so state stays
  readable pulled back and sits inside the body close up. Tests: every body
  at its true radius and its heading mark inside it; stunned, disabled and
  protected each carry their light; a beam ends where it ended and fades; a
  lob shows its blast circle in flight and its blast on landing; a valid hit
  flashes; the overlay counts every unit and its scores match the segment's.
- `playback.rs`: 20 ticks a second at normal speed (reference
  configuration), speeds ½, 1, 2, 4, 8 and 16, single steps when paused, at
  most 64 ticks a frame.
- `options.rs`: `krobots-run`'s match options plus speed, size and
  screenshots.
- `png.rs`: PNG writing with its own small deflate (fixed Huffman codes,
  back references to the pixel before and the pixel above), so a screenshot
  is about 200 KB instead of 4.3 MB; tested by reading it back with a test
  inflate.

A test in `main.rs` plays a segment through the viewer's own setup, building
every frame's marks and overlay, and checks its final state hash equals
`krobots_run::play`'s.

### Verifying the window

Unattended runs on Windows 11 (an RTX 5060 Ti, through Vulkan) at 1600×900. First pass found
three things, fixed:

- The fight view framed the firer's launch position, often a lob thrower
  hundreds of metres away, so the fight was a speck. Now: the latest of the
  last valid hit and the last beam that met an enemy, framing the firer's
  current position only when it is within 160 m of the target.
- State lights were fixed at screen size, so close up a reboot ring was a
  speck inside a scout. They are now the larger of a share of the body and
  the screen minimum.
- The hit flash was a thin ring smaller than a zoomed-in unit; it is now the
  target lit white, fading.

The final screenshots are in [docs/viewer/](../docs/viewer/README.md).

## Decide with Ken

Choices made for now, plain rather than polished; all are one-line changes.

- **Three new team colours**: pink `rgb(255, 110, 170)`, red
  `rgb(240, 70, 90)` and violet `rgb(160, 130, 255)`, by gate 3 to 5. Picked
  by searching for the set that keeps every pair furthest apart under the
  three colour-vision deficiencies and still reads on the dark field.
  Pink and red are the closest pair to normal eyes.
- **Shot tints for those three**: the team colour 55% of the way to white
  (ksim's own two are not quite one rule; the test allows sixteen levels).
- **State lights**: protected is a white dot at the centre; stunned is
  dimmed to 35% with an amber reboot ring that fills clockwise from twelve
  o'clock as the reboot runs; disabled is an outline ring at 22% and a grey
  X. Pulled right back, the lights are larger than a scout's body, as the
  work item asks; close up they sit inside it.
- **Heading mark**: a dark bar from the centre to the rim, a fifth of the
  radius wide.
- **Speeds**: ½× to 16×. The work item says "half, normal, double and
  faster".
- **Keys**: Space pause; Right or `.` single step; `[` `]` (or `-` `=`)
  slower and faster; F or Home fit; R restart; Tab or Esc settings.
- **Fight framing** in screenshots: the rule above, with 30 m of margin.
- **Overlay layout**: status top left (field, seed, tick, speed), teams top
  right (colour, roster, raw score, program, counts), the ending in the
  middle at the top, keys bottom left.

## Repaired in passing

None.

## Follow-ups

Already planned (proposal notes and roadmap): unit artwork with character,
per-team fog-of-war views, the inset map and heatmap, broadcasts and reveals
as visible events, the box score (work item 5574).

## Result

`just check` green: 364 tests (314 in `krobots-sim`, 2 of them new; 35 in
`krobots-shell`; 11 replay tests; 4 doc tests), clippy clean on all
targets.

Replay hashes after the sprint, unchanged, and each whole result record
identical to the one before apart from its build line:

- `--seed 20261219`: `0x987ea08d31815b85`
- `--seed 7`: `0xe74e334496dfd69b`

Not exercised in a live window: the keys, dragging and the mouse wheel.
Their logic (playback clock, settings pause, viewport pan and zoom, wheel
steps) is unit-tested, and the window opens and plays, but nobody pressed a
key. Ken's first session with it is that check.
