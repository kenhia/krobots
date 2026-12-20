# internal/units: canned unit controllers

A controller here runs one kind of unit well, and any team may use it for
its units of that kind instead of writing its own: for example a scout that
explores and reports, a beam unit's aim-and-fire, a mortar's. Each gets its
own folder, `units/<unit>/`, with a README saying what the controller does,
what kind of unit it expects, and what it deliberately does not do.

**There are none yet.** Wanderer and Hunter each give every unit one
controller, which looks at the unit's weapons each tick and acts on them.
Nothing in them is honestly about one kind of unit, so nothing was split
out to here; splitting them would have invented a structure the code does
not have.

What would belong here:

- a controller worth reusing across teams, written for one design or one
  role (a scout, an artillery piece, a screen);
- with no dependence on a particular team's other units or coach.

What would not:

- the standard unit designs and reference rosters: those are rule numbers
  and live in `krobots-sim` (`reference.rs`);
- the spec scout's fixed controller, when it arrives (roadmap step 3): it is
  part of the product a team buys and cannot change, so it is a question
  for the council whether it is engine code or a canned controller here.
