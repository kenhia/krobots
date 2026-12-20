# Viewer screenshots

Taken by the viewer itself, unattended, at 1600×900 on Windows 11 (first in
sprint 004, korg work item 5575; remade in sprint 006 when Hunter got its
coach), from a segment of `Balanced` (gate 1, orange, the `wanderer` test
team, no coach) against `Scout net` (gate 2, cyan, `hunter` version 2,
coached), seed 20261219. Open them at 100%.

| File | What it shows |
| --- | --- |
| [whole-field-tick-1591.png](whole-field-tick-1591.png) | The whole field fitted, mid-match: obstacles, gate areas and pads, every unit at its true size, Hunter's pack strung out east of centre under fire from two Wanderer units, a lob in the air, and stunned scouts with amber reboot rings by gate 2. |
| [fight-tick-1591.png](fight-tick-1591.png) | The same tick, zoomed in on the latest fight: the beam ending where it ended, the hit unit flashing white inside the blast circle of the lob in flight, Hunter's pack closing, and a disabled unit as a faint ring with an X. |
| [launch-pads-tick-30.png](launch-pads-tick-30.png) | Gate 2 at tick 30: eight pads still closed by their force fields, units that have appeared carrying the white protection light, one pad the roster does not use left bare. |
| [segment-end.png](segment-end.png) | The end of the segment (the tick limit, in this seed): how it ended and the final scores, which match `krobots-run`'s result for the same seed. |

To make them again:

```sh
cargo run -p krobots-shell -- --seed 20261219 \
  --screenshot docs/viewer/whole-field-tick-1591.png --at-tick 1591 \
  --screenshot docs/viewer/fight-tick-1591.png --at-tick 1591 --fight \
  --screenshot docs/viewer/launch-pads-tick-30.png --at-tick 30 --view 1280,450,4.5 \
  --screenshot docs/viewer/segment-end.png
```

`--fight` frames the latest fight; `--view X,Y,SCALE` centres on a point in
metres at SCALE points a metre. A Windows display scale above 100% gives
larger images. `just shots` runs the same command.
