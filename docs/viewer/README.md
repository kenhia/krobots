# Viewer screenshots

Taken by the viewer itself, unattended, at 1600×900 on Windows 11 (sprint 004,
korg work item 5575), from a segment of `Balanced` (gate 1, orange, the
`wanderer` test team) against `Scout net` (gate 2, cyan, `hunter`), seed
20261219. Open them at 100%.

| File | What it shows |
| --- | --- |
| [whole-field-tick-1614.png](whole-field-tick-1614.png) | The whole field fitted, mid-match: obstacles, gate areas and pads, every unit at its true size, a beam exchange and a lob in the air east of centre. |
| [fight-tick-1614.png](fight-tick-1614.png) | The same tick, zoomed in on that fight: the beams ending where they ended, a hit unit flashing white, a stunned scout with its amber reboot ring, disabled scouts as faint rings with an X, and the blast circle of the lob in flight. |
| [launch-pads-tick-30.png](launch-pads-tick-30.png) | Gate 2 at tick 30: eight pads still closed by their force fields, units that have appeared carrying the white protection light, one pad the roster does not use left bare. |
| [segment-end.png](segment-end.png) | The end of the segment: how it ended and the final scores, which match `krobots-run`'s result for the same seed. |

To make them again:

```sh
cargo run -p krobots-shell -- --seed 20261219 \
  --screenshot docs/viewer/whole-field-tick-1614.png --at-tick 1614 \
  --screenshot docs/viewer/fight-tick-1614.png --at-tick 1614 --fight \
  --screenshot docs/viewer/launch-pads-tick-30.png --at-tick 30 --view 1280,450,4.5 \
  --screenshot docs/viewer/segment-end.png
```

`--fight` frames the latest fight; `--view X,Y,SCALE` centres on a point in
metres at SCALE points a metre. A Windows display scale above 100% gives
larger images.
