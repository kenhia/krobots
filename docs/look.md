# How krobots should look

Starting point for the viewer. The aim is that krobots and
[ksim](https://github.com/kenhia/ksim) look like they come from the same hand;
we may move away from what is here.

**Built so far** (sprint 004, `krobots`, see
[viewer/](viewer/README.md)): the field, plain unit shapes with their state,
beams, lobs, hit flashes, pan and zoom, playback, the score overlay and
screenshots. Not yet: unit artwork, fog-of-war views, the inset map,
broadcasts and reveals as events, the box score.

## Taken from ksim

- **Background** near-black blue, `rgb(7, 10, 16)`.
- **Team colours** start with ksim's two: orange `rgb(255, 180, 84)` and cyan
  `rgb(79, 214, 255)`. krobots needs five. The other three, by gate 3 to 5,
  are pink `rgb(255, 110, 170)`, red `rgb(240, 70, 90)` and violet
  `rgb(160, 130, 255)` (sprint 004, for Ken to confirm): every pair stays
  at least 25 CIELAB units apart under protanopia, deuteranopia and
  tritanopia as well as normal vision, which a test in
  `krobots-shell/src/palette.rs` checks.
- **Shots** are a paler tint of the team colour, as ksim's tracers are:
  `rgb(255, 226, 170)` and `rgb(190, 240, 255)`; for the other three, the
  team colour 55% of the way to white.
- **Obstacles** are dark fills with a lighter edge: fill `rgb(30, 40, 58)`,
  edge `rgb(84, 100, 130)`.
- **Panels** are the background colour at about 85% opacity, drawn over the
  field. Secondary text is grey `rgb(154, 166, 184)`.
- **Nothing takes space from the field.** Settings, statistics and graphs are
  drawn over it. Tab or Esc opens settings and pauses; Space pauses.
- **Unattended runs** can save a screenshot, which is how the window is
  checked without someone watching.

## New for krobots

- **Units have character.** A tank and an artillery piece should look
  different but related. A scout should look like neither. A viewer should be
  able to tell what a unit is for from its outline, before reading anything.
  Ideas to try: the outline follows the chassis size and the parts fitted (a
  barrel for a beam emitter, a stubby tube for a lob, a dish or mast for a big
  sensor, a small quick shape with no weapon for the scout).
- **Viewport.** The viewer can show the whole field and can close in far
  enough for even an XS scout to be identifiable (Ken, 2026-12-18). It pans
  and zooms, and the inset map shows where the viewport is. At one pixel a
  metre a scout is 6 pixels across and can only be a coloured moving mark;
  with the whole field fitted to the window its diameter in pixels is about
  `6 × min(window width ÷ 1400, window height ÷ 900)`.
- **Mockups.** Before settling the unit artwork, compare two or three unit
  types at several zoom levels and screen resolutions (Ken's suggestion).
  A first study exists (2026-12-18, by Codex): an XS scout and a Trooper in
  both team colours, on Crossroads at four window sizes and five zoom
  levels, with sprites. Ken likes it as a starting point and has not locked
  it in. It is in [unit-study/](unit-study/README.md); open the images at
  100%. Its findings worth keeping whatever happens to the
  art: choose detail by a unit's projected diameter in pixels, not by zoom
  level; keep the whole silhouette, barrel included, inside the collision
  circle; team colour says whose it is and shape says what it is; a beam
  aims independently of the hull, so the emitter needs its own layer.
- **State is visible at a glance**, like the lights on a laser-tag vest:
  active, stunned (dim, with a reboot indicator), disabled (a faint marker),
  and still under deployment protection. State lights and shot flashes are
  drawn at screen size, so they stay readable when pulled back. As built
  (sprint 004): protected is a white dot at the centre, stunned an amber
  ring filling clockwise as the reboot runs, disabled a faint outline and a
  grey X, a valid hit lights the target white for a moment. Close up the
  lights grow with the body and stay inside it.
- **Nothing drawn for the spectator may suggest a larger footprint** than the
  unit has.
- **A closed launch pad** is drawn as a force field: something is behind it
  and nobody can see what.
- **Playback:** pause, single step, half speed, double speed, faster.
- **Fog of war views.** The viewer can show ground truth or one team's
  picture: what it has discovered, and stale contacts fading with age.
- **Inset map.** When the whole field does not fit, an inset shows all of it
  with a heatmap of where each team's units are.
- **Arena broadcasts and firing reveals** should be visible events, since
  they are the moments when hidden information becomes known.
- **Box score** after a segment, in the spirit of a baseball box score.
