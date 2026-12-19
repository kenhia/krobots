# Ken's notes on reference configuration ref-2

2026-12-18, verbatim. Given in answer to "Do you accept the three rulings and
ref-2 as the V0 configuration, or do you want to give notes first?"

---

Accept all as recommended. My notes from reading the reference-config.md

§2.1 - If I'm following right, the pads are allocated *on* the field. "Until its unit appears" and the obstacle bit. My tweak to that is that the pad itself is detectable and the unit that will use it is preposition behind an opaque force field. Enemy (and friendly) units would see the obstacle and know it is a launch pad if encountered, but would not know what's behind the force field. Possible we might want a bit of time for the force field to drop when a unit is about to emerge during which time the enemy units (friendlies already know) could see the unit...but this would be a matter of a few ticks and likely not worth the extra coding effort.

§2.1 Not for v0, but later, we may want to give a team a set amount of space and allow the team to arrange their pads (starting formation). Something we may want to consider during our testing during v0 (we can see how long to build a formation, if formations are even beneficial).

§4.4 "An **obstacle** is discovered when any point of it passes the same three tests for some sensor" - if we have a wall that is, for example, 50m long, scanning at one end would not detect it at all, conversely scanning the center of the wall would show the entire thing. Easy workaround here is that a wall would need to be constructed of "blocks" at an appropriate size to make scanning work (somewhat) realistically.

§4.5 - if a beam misses, should we see if it might hit something else? Simple answer is only first target, more realistic is a chance to hit something beyond (or to side) first target.

§4.6 - not for v0, but if/when we get to more complicated possible actions for the robots...a mortar that doesn't shoot on the move, but sets up and provides support. Once it "digs in", it would be a harder target, softer when on the move. Time required to dig in when it would be vulnerable. And yes, I'm thinking back to my time as an 11C...I'd like to see if mortars the way I knew them could be a thing...and having the XS scouts as FO fits. That said, if we test this and it doesn't add something, I'm willing to drop it.

§4.7 Why would a team not select "fast boot", all the stats are the same but fast is faster. Should we make price a bit higher (if intent is first reboot for a unit is always "fast", then ignore my comment). Also, my reading is that a unit could have up to three reboots (seems reasonable)...if not intended, we may need to be more explicit.

§6 Order for a custom or Trooper unit - I think we should predefine some modes (and the contract for each) but allow teams to create their own (probably with some limitations as to how much data can be included?). Units like the XS Scout come with code included, so no custom modes. Pushback from the council? Let as worded stand for now and reevaluate later?

Side bit - in one for the documents I noticed a mention that XS chassis would only be a few pixels (6?) wide. I'd like even scouts to be identifiable and this seems to be only a display issue. My thinking is that instead of trying to show the entire field of combat we show a viewport into it. That view *could* be zoomed in until the entire field was onscreen, but zooming out would show more detail in the robots. We may need to do some mockups of a couple different units and see how they look at different resolutions.

Document note: I dislike squiggles that can be corrected. Not a big thing, but we could set the markdown to "text" for generic blocks like this one (think the squiggle appears on each code block currently)

(Attached: a screenshot of markdownlint MD040, "Fenced code blocks should have
a language specified", on the lob scatter block in §4.6.)

---

Reader's note from Claude, not Ken's words: in the viewport paragraph "zoomed
in until the entire field was onscreen" and "zooming out would show more
detail" read as the two terms swapped. The meaning taken is a viewport that
can pull back to show the whole field and close in to show the robots in
detail.
