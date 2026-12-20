I reviewed `71362cf` against draft v10 and ref-9. The build can start once the interface decisions below are recorded. The existing rules already settle most of the game mechanics. The largest remaining questions concern the information boundary, order validation and the ownership of the spec scout.

I would keep the coach deliberately simple in V0. It reads the team's information, maintains its own memory and replaces standing orders. There is no second messaging system.

## The coach and the tick

### T1 — Blocking · Clarification — When does the coach run?

Ruleset §8 still says “first guess 20”. Ref §2 has settled that number. `MatchParams::coach_period` already exists, but `Rules::check()` does not reject zero. The new scheduler must do so.

A coach runs even when its team has no active units. In particular, a whole team can be stunned and still have a useful coaching decision to make before its next reboot.

**Ruleset §8, replace the opening of the coach-period bullet**

> The coach runs once on tick 0 and once every K ticks thereafter, where K is the positive coach period in the reference configuration. It runs on each such tick played, irrespective of how many of its units are active or whether firing has closed. Deployment, a reboot, a new observation and a change of state do not cause an additional coach call.

**Ruleset §10.1, replace step 3**

> 3. Run all coaches due this tick on the completed step-2 observations. Apply their accepted orders. Then run every active unit's controller on those same observations and its resulting standing order. Collect all movement commands and firing requests before resolving any of them.

At ref-9 settings there are 300 coaching opportunities in a full segment, on ticks 0 through 5980. On tick 0 the first unit has deployed, the starting survey is available, and the coach can direct that first unit immediately.

### T2 — Blocking · New council decision — What does the coach receive?

Ruleset §8's “only the team picture” is too narrow when read alongside §6.2. The Rust `Picture` contains neither friendly reports nor the team's roster. The current `View` has the controller's own `UnitSpec`, but no equivalent list of all friendly designs.

Give both programs the roster information the rules already promise. Give the coach access to its own standing orders.

**Ruleset §6.2, add**

> The coach and every running controller receive the current segment tick, the field information permitted by §2, the team's complete roster in deployment order, each roster unit's built design, pad and scheduled deployment tick, the friendly reports specified in this section, and the same team picture. These are read-only inputs.
>
> The coach additionally receives the standing order for every roster unit, as it stood before this coach call. A controller additionally receives its own unit's current status, including signed speed, its own standing order and its private firing-request results. A controller receives no other unit's orders or private firing-request results. Neither program receives another program's private memory.
>
> Earlier friendly reports need not be supplied again. A program may remember information it received on an earlier call within the segment.

**Ruleset §8, add after the first paragraph**

> The coach's permitted inputs are specified in §6.2. Its only output affecting play is the set of orders specified in the reference configuration. It cannot command movement or firing directly.

This also settles an important distinction between the coach and controllers. A contact seen on tick 7 and updated on tick 13 is represented by its latest observation when the coach runs on tick 20. The coach gets no retrospective sequence of ordinary observations that the picture does not retain.

### T3 — Blocking · Clarification — What state exists, and when?

`TeamProgram::controller` currently constructs a controller at deployment (`segment.rs:1082`). Preserve that arrangement. A coach needs an independent lifetime beginning before the first coach call. A program without a coach should remain legal, including the existing test teams.

**Ref §6, add**

> A team may supply a coach. A team supplying none makes no order changes. Each segment starts with fresh coach state and fresh standing orders. Each unit's controller is initialized once, on deployment. A controller retains its private state through stun and reboot. A coach retains its private state between calls for the segment. Neither retains state into another segment.
>
> Program and controller construction must be deterministic from the fixed team program, its parameters and the permitted roster information. Construction supplies no additional observation or communication channel.

The factory itself must remain free of mutable tactical state. Otherwise a coach could communicate with a newly deploying controller through its constructor, bypassing the order limit.

## Orders and communications

### T4 — Blocking · New council decision — How are orders addressed?

Use one optional replacement per roster position. A group or all-units order is a convenience for constructing those replacements. There is no need for group identities, subscriptions, command queues or competing precedence rules.

**Ref §6, add under Coach**

> An order addresses one unit by its zero-based position in the team's deployment roster. One coach call supplies one slot per roster position. Each slot either leaves the standing order unchanged or supplies one complete replacement. A coach may give the same order to several units by filling their respective slots. There is no separate group or broadcast order.
>
> All accepted replacements take effect together before controller execution on that tick. An unchanged slot sends nothing. An order is never consumed by being read or by reaching its waypoint.

I would make duplicate recipients and nonexistent recipient positions unrepresentable in the interface. An engine-sized output buffer is sufficient. In particular, do not make the order of iteration through a collection of updates decide which order wins.

### T5 — Blocking · New council decision — What exactly is a legal order?

Ref §6 gives the fields but leaves their validity open. There is a useful distinction between a structurally valid order and an order that makes tactical sense.

**Ref §6, add after Order data**

> A custom-unit or Trooper order contains exactly one mode numbered 0 through 15, one absolute field waypoint, one optional target, and four unsigned 32-bit data words. A target is exactly one of a team-local enemy contact identity, a friendly roster position or an absolute field point. The absence of a target is distinct from every target value.
>
> A friendly position must exist in the team's roster. An enemy contact must exist in the team's picture at the time of issue. A stale contact remains a valid reference. Contact state, visibility, target suitability and the relationship between a mode and its target do not affect structural validity. The simulator does not resolve an enemy contact to its unobserved current position or replace the target when observations change.
>
> Waypoints, point targets and scout destinations use finite coordinates in metres within the closed field boundary. Zero coordinates are represented as positive zero. No obstacle, footprint, path, weapon range or reachability test is applied to these points. The four data words accept every bit pattern. Their interpretation belongs to the team.
>
> An XS spec scout order is exactly `GoTo(point)` or `Recall`, with no mode, target or order data.

A controller can read the latest observation of its designated contact from the ordinary picture. The absence of that observation in the current tick tells it nothing beyond what the picture already says.

I would use the existing `f64` field coordinates and exact in-bounds validation here. An order point is a declared location. It undergoes no physical range calculation requiring the weapon tolerances.

### T6 — Blocking · Clarification — What happens with no order, and through deployment or reboot?

The default-order paragraph in ref §6 needs to acknowledge §8.1. It also needs to distinguish a standing instruction from an enforced driving policy.

**Ref §6, replace Default order**

> Before the first coach call, each custom unit and Trooper has mode 0, its own pad centre as waypoint, no target and four zero words. Each XS spec scout has `GoTo` its own pad centre. A coach may replace any of these defaults on tick 0.
>
> A waiting or stunned unit retains the most recent accepted order, including any replacement issued while it is waiting or stunned. Its first controller call on deployment or reboot uses the order then standing, including any replacement on that tick. A disabled unit never executes another order. An order for a disabled roster position has no effect on play.
>
> A controller receives its standing order on every call. Reissuing an identical order supplies no additional signal. Team-written controllers determine how to act on their orders, including the default order.

An order accepted during a stun supersedes the one standing when the unit was stunned. There is no queue to drain on reboot and no implicit return to `hold`.

### T7 — Blocking · New council decision — What happens to a malformed order?

Reject the individual replacement. Retain the previously accepted order. One bad waypoint should not discard 23 good orders.

**Ref §6, add under Invalid commands**

> An order for the wrong kind of unit, an unsupported mode, an invalid target reference, or an invalid point is refused. The previous standing order remains in force. Record one coach fault for that roster position on that call, irrespective of how many fields are invalid. Other replacements from the same call are considered independently.
>
> Refusal does not cause a retry or an additional coach call. The next coach call sees the resulting standing orders. No separate order acknowledgement is supplied. A coach fault has no scoring consequence in the pre-league build.

Validate against the frozen step-2 picture and roster. Nothing about acceptance should depend on a hidden enemy or obstacle.

### T8 — Blocking · Clarification — Can units send messages?

Ref §6 already excludes additional shared writable state. Ruleset §7's perfect communications could nevertheless be read as permission to send arbitrary messages.

**Ruleset §7, add**

> In V0 the communication channels are the automatic sharing of observations and friendly reports specified in §6, and the coach's orders specified in §8. There is no additional unit-to-unit, unit-to-coach or coach-to-unit message channel. Programs cannot append data to an observation or friendly report.
>
> Shared observations and friendly reports are available without a transmission charge, bandwidth limit or additional delay at the steps specified by the rules. Orders are subject to the coach period and order format. A protected unit runs its controller and reads shared information normally, subject to its sensing and firing restrictions. Waiting, stunned and disabled units do not run controllers. The engine maintains their permitted reports and standing orders independently of controller execution.

The proximity sense and friend-or-foe identification in §3.3 feed the ordinary picture. They do not entitle a controller to an additional raw sensor stream.

Ruleset §9.4 still prohibits signalling between teams, including agreed movement codes. Nothing here requires suppressing ordinary tactical coordination within a team.

## The manager-facing boundary

### T9 — Blocking · Implementation decision — Where does the compiler enforce the boundary?

The proposed re-export module in `krobots-sim` is insufficient by itself. As long as `krobots-teams` depends on a crate with public `Segment`, `Field`, `Rules` and `reference`, team code can import them.

I would introduce a small dependency-free `krobots-api` crate containing the permitted interface. Both `krobots-sim` and `krobots-teams` depend on it. The runner and viewer continue to join the simulator and the teams.

| Crate | Responsibility |
|---|---|
| `krobots-api` | Public observation and command types, program traits, plain geometry and permitted helpers |
| `krobots-sim` | Simulation, hidden identities and state, validation, enforcement and fixed scout selection |
| `krobots-teams` | Team programs, coaches, team-written controllers and registry |
| `krobots-run`, `krobots-shell` | Match setup, results and viewing |

The existing sim paths can re-export API types for compatibility. The dependency must point in the correct direction.

**`crates/krobots-teams/README.md`, replace the dependency and convention paragraphs under What a team may use**

> Team code depends on `krobots-api` only. Its public interface comprises the team program, coach and controller contracts, their observation and order types, movement and firing commands and results, public design information, and the plain geometry and helpers used by those types.
>
> The simulator, field definitions, competition setup, random machinery, hidden identity mappings, scoring records, replay internals and viewer are outside this interface. The API exposes no handle, conversion or callback through which a team can obtain them.

Check the entire public type graph, including methods, nested types and `Debug` implementations. Moving `View` while retaining a publicly reachable simulator `UnitSpec` or a constructor that supplies the complete field would leave the boundary open.

Add a dependency check and negative compilation tests for importing simulator types from the teams crate. Keep the pre-league isolation duty in force. A Rust crate boundary cannot prevent arbitrary native code from reading files, using globals or inspecting its environment.

This is an engineering choice implementing existing policy. It does not need a new game rule.

### T10 — Blocking · New council decision — What configuration may a team know?

There is a genuine conflict between the unknown-field rule and §14.1's promise of a matching reference configuration. The council's reference configuration contains the complete Crossroads layout and the reference opponents.

Managers need the public mechanics. They must not be handed the answer to the scouting problem as part of their normal programming material.

**Ruleset §6.2, add**

> A team may know the public rules and numerical mechanics in force, including the component catalogue, movement and weapon parameters, deployment and coach periods, broadcast schedule and grid, and configured segment tick limit. A configured override of a public parameter is supplied at its effective value. These inputs are identical for all teams in the segment.
>
> Field-specific information is limited to §2 and subsequent permitted observations. Team code receives no field identifier, field definition, gate number, entrant identifier, opposing program identity, segment index, competition or segment seed, or precomputed information about the undiscovered field. These restrictions apply to coaches and to program construction as well as to controllers.

**Ruleset §14.1, add**

> The configuration supplied with the Team Ruleset contains the public mechanics and parameters in force. It omits undisclosed field layouts and assignments, opposing entries, council test plans, balance rationale and proposed changes. A team may use information legitimately inferred from its observations. It may not incorporate a supplied or preloaded map of an unknown competition field.

The field dimensions and own gate rectangle are legitimate inputs. The list of the eleven Crossroads obstacles is not. Public component data can be supplied as immutable values without exposing `Rules` and its engine methods.

The existing `Arena` is a good starting point. The configured tick limit matters, for example, because `--ticks` changes the broadcast schedule.

### T11 — Non-blocking · Clarification — What geometry helpers should the API provide?

Both test teams duplicate the heading convention. Hunter also reproduces the grid dimensions in `internal/hunter/controller.rs:91–98`. These are inexpensive to fix while extracting the API.

**Ref §1, add**

> The heading from point A to a distinct point B is `wrap_heading(atan2(−(By − Ay), Bx − Ax))`, in `[−π, π)`. Coincident points have no direction. The heading helper returns no heading for that case. The signed turn from heading a to heading b is `wrap_heading(b − a)`.

**Ref §2, following the broadcast grid definition, add**

> For cell `(row, column)` the field bounds are `column × W/4` to `(column + 1) × W/4` in x and `row × H/4` to `(row + 1) × H/4` in y. Its centre is the midpoint of those bounds. Cell membership follows the grid-line convention above.

Expose the inverse cell bounds and centre, `heading_to`, the existing heading wrap and the existing forward-vector helper. Use `BroadcastCell::of` for membership. The current `Rect::contains` includes both edges and would therefore assign an internal grid line to two adjacent rectangles.

These helpers must operate solely on supplied values. No hidden-world visibility or path query belongs in the API.

## Determinism, compute and faults

### T12 — Blocking · Clarification — How are iterations and private state kept independent?

The present controller replay contract is sound. Extend it to coaches and expressly exclude hidden communication through the team factory.

**Ruleset §10.3, add**

> Coach calls, controller calls and program construction must give the same results under every permitted ordering of teams and units. No program observes call order, another program's incomplete output, or any intermediate application of an order or command.
>
> The movement and firing portions of one controller's command are obtained in that order from the same observation and standing order. They may use the same private controller state. Neither receives the result of this tick's movement or firing before both portions have been supplied.
>
> Each coach and controller declares all persistent private state capable of affecting a future output. Its replay-state operation is deterministic and side-effect-free. An empty declaration is valid only when there is no such state. Program factories retain no mutable state affecting later construction or play.

There is no reason to mandate a particular physical order of callback invocation. Independence must survive the existing shuffle and reversal tests.

### T13 — Blocking · New council decision — Does the engine give teams random draws?

I would supply no random service in V0. The game already has randomness. A stochastic programming interface would require additional seed, event identity and replay rules.

There is a small discrepancy between the teams README's prohibition on randomness of one's own and ref §6's prohibition on external randomness. Deterministic private computation should be legal.

**Ref §6, add under Isolation**

> V0 supplies no random stream or random draw to a coach or controller. A program may use a deterministic sequence derived solely from its fixed parameters, permitted inputs and private state. Any retained sequence state is declared for replay. It may not obtain entropy from the host, simulator seed, another program or execution order.

This permits reproducible variation without exposing the seed used for accuracy and scatter. Update the README's “No randomness of its own” accordingly.

### T14 — Blocking · Clarification — What is bounded and recorded in the unmetered build?

The unmetered exception removes compute accounting. It does not remove the command limits or make a coach call repeatable until the coach is satisfied.

**Ref §6, add under Compute**

> Unmetered means that no allowance is debited for computation. The coach period, one replacement slot per roster unit, order-data limits, one movement command per active unit per tick and the firing-request rules remain in force. Every invocation must terminate. Coaches and controllers receive no measurement of execution time, host load or remaining compute.
>
> Record coach calls, accepted order replacements and coach faults per team, and controller calls and controller faults per unit. Record the unmetered designation with every result. Execution timing collected for engineering purposes is excluded from game decisions and deterministic replay comparison.

At the reference maximum, a full segment gives a team at most 7,200 replacement slots and 144,000 controller calls. No new instruction budget or scout compute share is needed yet.

One caution for the builder. Ref §4.9 already defines the treatment of duplicate and nonexistent emitter requests. Do not silently truncate the returned request list to the emitter count. That could remove a valid later request or its required result. Keep the existing per-request validation.

### T15 — Blocking · New council decision — What happens on panic or nontermination?

Separate malformed game commands from failure of the native program itself. We have deterministic handling for the former. We have no safe, deterministic way to resume an arbitrary Rust controller after a panic or to interrupt its infinite loop.

Do not introduce a wall-clock forfeiture rule.

**Ruleset §8, add after the pre-league exception**

> In the pre-league build an invalid returned command or order is handled by the reference configuration. A failure to construct a program, a panic during a program operation, or failure to return from an operation is a failed simulation run. It supplies no competitive result or placement. A failed invocation is not retried within the segment and its partially produced commands are not played.
>
> An operator or external supervisor may abandon a failed or unresponsive run. A host-time limit does not determine a game outcome. Record the failure and, where available, the program, operation, roster position and tick at which it occurred.

**Ref §6, add under Invalid commands**

> A non-finite movement command is handled by the existing whole-command replacement rule. A non-finite firing aim is handled independently under §4.9. A non-finite order point is handled by the order-refusal rule. Failure of one of these checks does not invalidate otherwise independent outputs.

This includes construction and replay-state operations. A program that corrupts its own memory before unwinding should never be resumed as if it had merely returned a bad waypoint.

An external watchdog can wait until tournament automation. The rule for what an abandoned run means is needed now.

### T16 — Blocking · Clarification — What enters the replay and result?

`Segment::state_hash()` currently hashes controller state, and `TeamSummary` records a single program version. Neither is sufficient for the new interface.

**Ruleset §10.3, add**

> Record the team program, coach and controller versions and fixed parameters required to reproduce each entry, identifying the absence of a coach where applicable. Record the version of the fixed scout controller with every result.
>
> Record each accepted order replacement with its tick, team, roster position and complete order, and each refused replacement with its tick, team, roster position and reason. Standing defaults are determined by the configuration. Keep these records available to the result, viewer and replay tools.
>
> Deterministic state comparison includes the coach period, every team's standing orders including those for undeployed units, declared coach and controller state, coach and controller call and fault counts, and the order record. Use stable team identity and roster position for comparison, independent of storage order. Include the order kind, optional-target kind and presence, all applicable coordinates and identities, and all four data words where applicable.
>
> The replay and result records do not enlarge the live observation interface.

A single team program version may identify all its team-written implementations if it uniquely specifies them. There is no need to force a separate version string on 24 instances of the same controller.

The result must distinguish a deliberate replacement with an identical order from an unchanged slot, although the receiving controller cannot distinguish them.

## The fixed scout and the reference teams

### T17 — Blocking · Implementation decision — Who constructs and owns the spec scout?

The simulator does. Its behaviour is part of the purchased unit. `internal/units/` is the right place for optional reusable team controllers. The fixed scout is compulsory.

**Ruleset §3.2, add under XS spec scout**

> The simulator selects and constructs the fixed controller for every XS spec scout, irrespective of the team program or roster in which it appears. A team cannot replace, wrap, initialize, parameterize or inspect that controller. Its only team-program input beyond the ordinary controller observations is its permitted scout order. Changes to the fixed controller are versioned league changes subject to council review. All teams in a match use the same version.

**`crates/krobots-teams/README.md`, amend TeamProgram**

> The simulator calls the team's controller factory for each custom unit and Trooper at deployment. It never calls that factory for an XS spec scout.

Concretely, dispatch on `UnitKind::Scout` at `segment.rs:1082`. Keep the implementation in a simulator-owned module, written against the ordinary API. The fixed code must receive no privileged field or enemy information.

Do not dispatch on `is_standard()`. That would also take the Trooper away from its manager.

### T18 — Blocking for scout integration · Clarification — What does the scout's behavioural contract require?

Ref §8.1 rightly requires a separate reviewed controller specification. It should remain separate. The interface build need not settle a navigation algorithm in a ruleset paragraph.

There are several details the controller specification should not have to reinterpret.

**Ref §8.1, add under Fixed behaviour**

> The scout uses the same team picture, friendly information and own-unit information as an ordinary controller. A discovered obstacle means geometry disclosed in that team's picture, including its starting survey. The scout has no access to undiscovered geometry. An unexpected obstruction stops movement under the ordinary collision rules.
>
> On tick `t`, the contacts considered for `GoTo` avoidance are those whose latest ordinary observation reports an active enemy, including a protected one, on a tick `s` satisfying `0 ≤ t − s < 20`. Use the last observed centre without extrapolation. A later observation of the contact as stunned or disabled removes it from this set. Firing reveals and broadcast cells do not create contacts for avoidance.
>
> The default `GoTo` follows the same avoidance rule as an issued `GoTo`. `Recall` does not apply that rule. Reaching a destination does not cancel the standing order.

The separate versioned specification must settle arrival tolerance and braking, route construction around partially discovered geometry, treatment of closed pads and friendly traffic, competing threats, blocked escape routes, deterministic ties, and recovery when progress fails. Its tests should cover the transition from observation age 19 to 20.

I would review that specification before accepting the scout implementation as the reference behaviour. No additional ruling from Ken is needed to begin writing it.

### T19 — Non-blocking · Clarification — What happens to the test teams and reference opponents?

Both Wanderer and Hunter currently drive every unit. Their reference rosters contain genuine XS scouts. Once T17 lands, teams without coaches will leave their scouts on the default `GoTo` orders. That is legal, but it will change the existing replays substantially.

**Ref §9.5, add**

> A reference roster specifies hardware and deployment order. Its team program, coach and controller versions are recorded separately. Reference and test teams use the same fixed scout controller and order restrictions as every other team.

I would give at least one of the two test teams a small real coach so the ordinary replay suite exercises the interface, including both scout orders. Preserve a no-coach fixture as well.

There is one definite test migration. `crates/krobots-run/tests/replay.rs:356–369` expects the `holds_fire` switch to distinguish controller states after tick 0. Balanced and Scout net both deploy an XS scout first (`reference.rs:119,161`). The fixed controller must be identical in the two runs.

Use a fixture with a team-controlled unit deploying first, or advance through tick 8 when Balanced deploys its Trooper. Keep the assertion that the firing mode changes declared controller state before any shot can be fired. Do not teach the scout about `holds_fire` to preserve that test.

### T20 — Non-blocking for this build · Clarification — What about the optional lob targeting annotation?

Ref §9.6 explicitly says to settle this with the controller interface. It can be specified now, even if the tournament instrumentation follows later.

**Ref §9.6, add to the first bullet**

> The optional targeting annotation on a lob request is a team-local enemy contact identity. For an accepted launch, look it up in the firing team's step-2 picture for that tick. Record whether the contact exists, whether its last observation was this tick and whether its last observed velocity was zero. An absent or unknown identity supplies no declared targeting basis. Record an unknown supplied identity separately from an omitted annotation.
>
> The annotation has no effect on request validation, firing results, random draws, impact, scoring, observations or coach orders. It is retained only for instrumentation and replay. Determine whether each hit finished a stunned unit independently under the ordinary combat rules.

Do not infer the annotation from a coach's attack target. A controller may have chosen something else. Preserve the existing independent spatial measure in `metrics::AimRecord`.

## Acceptance checks I would require

These are implementation tests of the decisions above, rather than further rules.

| Test | Required result |
|---|---|
| Tick 0 | Coach sees survey and first deployment. First controller sees the accepted tick-0 order. |
| Coach period | Calls on 0, 20, 40. A custom period works. Zero is rejected at setup. |
| Waiting unit | Two replacements before deployment yield only the latest order on its first call. |
| Stun and reboot | Orders change during stun. Reboot preserves private state and pending firing results. A due coach can replace the order on the reboot tick. |
| Fault isolation | One malformed replacement leaves that slot unchanged and all other valid slots effective. |
| Information boundary | Team code cannot import simulator types. The coach cannot read private firing results. Controllers cannot read other controllers' orders. |
| Hidden geometry | Changing an undiscovered obstacle while preserving all permitted inputs cannot change the coach's or scout's decision. |
| Fixed scout | A team factory that fails if asked for a scout still fields a mixed roster successfully. Troopers go through the team factory. |
| Replay coverage | Changing only coach memory, one waiting unit's order or one order-data word changes the hash before movement differs. |
| Fairness | A coached mixed roster reproduces orders, faults, pictures, private state, scores and hash under team and unit shuffles and both field-array reversals. |
| Reset | Reusing the same entry in another segment starts with fresh coach memory, controller memory and defaults. |
| Firing closure | A due coach and active controllers still run while outstanding lobs keep a closed segment alive. No call occurs after segment end. |

The new game decisions for Ken are **T2, T4, T5, T7, T10, T13 and T15**. T9 and T17 are my recommended engineering resolutions of sprint 005's open questions. The remainder makes existing mechanics precise or records their implementation consequences.

None requires reopening Ken's existing rulings. The build can proceed with these decisions marked `[council]`, with the fixed scout's navigation specification reviewed before teams are built against it.

READY