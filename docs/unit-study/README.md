# krobots art brainstorm — XS Scout and Trooper

Ken asked whether spectators could recognize these two units with the whole
field visible and what they would see as they zoomed in. This was a side
experiment by Codex alongside V0 planning. The artwork, zoom preferences and
detail thresholds are proposals. No rules or viewer decisions changed.

**My take** — At 1080p I can pick out the Trooper at full field. I can find
the Scout by size and colour, but I wouldn't rely on reading its heading.
At 2× the Scout's outline and eye are much clearer. At 4× both units carry
enough detail to follow a close engagement. Keep full field available for
strategy and try 2× and 4× as convenient zoom stops.

## Start with these images

Open the PNGs at **100%**. A preview scaled to fit a chat pane changes the
very thing we're testing.

1. [Unit designs](units.png) shows the shapes in both team colours.
   The top views use equal diameters for inspection. The bottom row shows the
   actual 6-to-16 size ratio.
2. [Resolution comparison](comparison.png) puts the Scout first
   in each pair. Compare the first two rows to see what simplifying the art
   buys at full field. The orange row tests a different heading.
3. [Zoom sequence](zoom-strip.png) follows the cyan pair just
   below the central rectangular obstacle at 1080p, from 1× through 16×.

## Crossroads at native resolution

Each frame shows the same staged encounter with five Scouts and one Trooper
per team. The cyan Trooper is firing across the lower lane. Positions are
illustrative. No simulation or spectator recognition test was run.

| Window | Scout / Trooper at 1× | Full field | Closer views |
| --- | --- | --- | --- |
| 1280 × 720 | 4.8 / 12.8 px | [1×](crossroads-720p-1x.png) | [2×](crossroads-720p-2x.png) · [4×](crossroads-720p-4x.png) · [8×](crossroads-720p-8x.png) · [16×](crossroads-720p-16x.png) |
| 1920 × 1080 | 7.2 / 19.2 px | [1×](crossroads-1080p-1x.png) | [2×](crossroads-1080p-2x.png) · [4×](crossroads-1080p-4x.png) · [8×](crossroads-1080p-8x.png) · [16×](crossroads-1080p-16x.png) |
| 2560 × 1440 | 9.6 / 25.6 px | [1×](crossroads-1440p-1x.png) | [2×](crossroads-1440p-2x.png) · [4×](crossroads-1440p-4x.png) · [8×](crossroads-1440p-8x.png) · [16×](crossroads-1440p-16x.png) |
| 3840 × 2160 | 14.4 / 38.4 px | [1×](crossroads-2160p-1x.png) | [2×](crossroads-2160p-2x.png) · [4×](crossroads-2160p-4x.png) · [8×](crossroads-2160p-8x.png) · [16×](crossroads-2160p-16x.png) |

Crossroads is 1400 × 900 m. For a window measured in physical pixels,
`diameter_px = 2 × radius_m × min(width / 1400, height / 900) × zoom`.
These are circular footprint diameters. A tapered hull occupies less of the
circle. At 1080p and 2× the units have exactly the same pixel budget as at
4K and 1×. Choose detail by projected diameter so both views agree.

## What to carry into a viewer prototype

- **XS Scout** — 3 m radius, unarmed, 200 m omnidirectional sensor. Keep a
  swept wedge with a rear notch. In the study it stays solid below 8.5 px,
  gains a dark aperture at 8.5 px, a ring at 12 px and detailed optics and
  drive pods at 28 px.
- **Trooper** — 8 m radius, M chassis, front S1 sensor, one B2 beam and
  plate armor. Keep two broad shoulders and a single bright barrel. Add
  track and turret detail at 25 px and full shading at 44 px. The front
  sensor follows the hull. The beam can aim in any direction instantly.
  The mockup shows the shot direction independently of hull heading.
- **Footprint and colour** — keep the entire silhouette, including the
  barrel, inside the collision circle. Team colour identifies affiliation.
  Shape identifies role. Both designs use cyan and orange on the near-black
  field from [the viewer notes](../look.md).

The relevant source is [reference config ref-4](../../sprints/planning/reference-config/reference-config.md),
especially §§3, 4.4–4.5, 8, 9.1 and 12. See also the
[ruleset](../../sprints/planning/ruleset/ruleset.md) and
[roadmap](../../sprints/planning/roadmap.md).

## Assets and limits

The [original concept](concept.png) came from the built-in image
generator. The [study notes](study.txt) preserve the prompt.
Codex redrew the shapes in Canvas for the scaled views. The deliverables are
PNGs. The drawing code was not saved with this study.

The [sprite folder](sprites/) contains 28 transparent square PNGs
in both colours at 8, 16, 32, 64, 128, 256 and 512 px. For example, see the
[cyan Scout](sprites/xs-scout-cyan-128.png) and
[orange Trooper](sprites/trooper-orange-128.png). Anchor each at
the canvas centre. The sprites face up (+π/2 in ref-4). The standalone
Trooper PNG has the barrel baked in. A viewer that aims independently needs
separate hull and emitter layers or procedural drawing.

**Next experiment:** Show moving, rotating units without labels at 720p and
1080p. Ask viewers to identify the team, unit type and facing separately.
Add a same-sized mortar carrier to check whether the Trooper reads by its
weapon once size stops giving away the answer. State lights, fog, crowding
and the three additional team colours remain untested.

This study was moved from the ignored `.scratch/` into `docs/unit-study/`
on 2026-12-19. This file is the original handoff with its links repointed;
the images sit beside it. The asset ZIP held the same files and was not
committed.
