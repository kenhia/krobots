# How krobots should look

Starting point for the viewer. Nothing here is built yet, and we may move away
from it; the aim is that krobots and
[ksim](https://github.com/kenhia/ksim) look like they come from the same hand.

## Taken from ksim

- **Background** near-black blue, `rgb(7, 10, 16)`.
- **Team colours** start with ksim's two: orange `rgb(255, 180, 84)` and cyan
  `rgb(79, 214, 255)`. krobots needs five; the other three are to be chosen
  to sit with these and stay distinguishable for colour-blind viewers.
- **Shots** are a paler tint of the team colour, as ksim's tracers are:
  `rgb(255, 226, 170)` and `rgb(190, 240, 255)`.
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
- **State is visible at a glance**, like the lights on a laser-tag vest:
  active, stunned (dim, with a reboot indicator), disabled (a faint marker).
- **Fog of war views.** The viewer can show ground truth or one team's
  picture: what it has discovered, and stale contacts fading with age.
- **Inset map.** When the whole field does not fit, an inset shows all of it
  with a heatmap of where each team's units are.
- **Arena broadcasts and firing reveals** should be visible events, since
  they are the moments when hidden information becomes known.
- **Box score** after a segment, in the spirit of a baseball box score.
