//! Checking coach orders, and their records (ref-10 §6, T4 to T7; ruleset
//! v11 §10.3, T16 as amended by the refusal notice).
//!
//! The order types are the team's ([`krobots_api::orders`]); validation,
//! defaults and records are the engine's.

use crate::geom::Vec2;
use crate::hash::Fnv;
use crate::sensing::Picture;
use crate::unit::UnitKind;

pub use krobots_api::orders::{mode, Order, ScoutOrder, Target, UnitOrder, MAX_MODE};

/// Why a replacement order was refused (ref-10 §6 T7 [agreed]): "Where
/// several refusal reasons apply, record the first applicable reason in
/// this order: wrong order kind for the unit, unsupported mode, invalid
/// target reference, invalid point." The derived order is that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OrderRefusal {
    /// A scout order for a custom unit or Trooper, or a unit order for a
    /// scout.
    WrongKind,
    /// A mode above [`MAX_MODE`].
    UnsupportedMode,
    /// An enemy contact not in the team's picture when the order was
    /// issued, or a friendly position not in its roster.
    InvalidTarget,
    /// A waypoint, point target or scout destination that is not finite or
    /// lies outside the closed field boundary.
    InvalidPoint,
}

/// One invalid field of a refused order, for the diagnostic record
/// ("Identify invalid fields in the diagnostic record").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OrderField {
    /// The order's kind does not suit the unit.
    Kind,
    /// The mode.
    Mode,
    /// An enemy-contact target.
    EnemyTarget,
    /// A friendly-unit target.
    FriendTarget,
    /// A point target.
    PointTarget,
    /// A unit order's waypoint.
    Waypoint,
    /// A scout order's destination.
    Destination,
}

impl OrderField {
    /// The refusal reason this field's invalidity belongs to.
    fn reason(self) -> OrderRefusal {
        match self {
            OrderField::Kind => OrderRefusal::WrongKind,
            OrderField::Mode => OrderRefusal::UnsupportedMode,
            OrderField::EnemyTarget | OrderField::FriendTarget => OrderRefusal::InvalidTarget,
            OrderField::PointTarget | OrderField::Waypoint | OrderField::Destination => {
                OrderRefusal::InvalidPoint
            }
        }
    }
}

/// A unit's order before any coach has given it one (ref-10 §6 T6
/// [council]): "each custom unit and Trooper has mode 0, its own pad centre
/// as waypoint, no target and four zero words. Each XS spec scout has
/// `GoTo` its own pad centre."
pub fn default_order(kind: UnitKind, pad: Vec2) -> Order {
    match kind {
        UnitKind::Scout => Order::Scout(ScoutOrder::GoTo(pad)),
        UnitKind::Trooper | UnitKind::Custom => Order::Unit(UnitOrder::new(mode::HOLD, pad)),
    }
}

/// What a replacement is checked against: the unit it is for, the team's
/// roster size, the team's picture at the time of issue and the field's
/// size.
pub(crate) struct OrderContext<'a> {
    pub kind: UnitKind,
    pub roster_len: usize,
    pub picture: &'a Picture,
    pub width: f64,
    pub height: f64,
}

/// Checks one replacement (ref-10 §6 T5 [agreed], T7 [agreed]). Accepted,
/// it comes back as it will stand, with any negative zero coordinate made
/// positive ("Zero coordinates are represented as positive zero").
/// Refused, the first reason in the ruled order comes back with every
/// invalid field.
pub(crate) fn check(
    order: &Order,
    cx: &OrderContext,
) -> Result<Order, (OrderRefusal, Vec<OrderField>)> {
    let mut bad: Vec<OrderField> = Vec::new();
    let point_ok = |p: Vec2| {
        p.x.is_finite()
            && p.y.is_finite()
            && (0.0..=cx.width).contains(&p.x)
            && (0.0..=cx.height).contains(&p.y)
    };
    let scout = cx.kind == UnitKind::Scout;
    match order {
        Order::Unit(o) => {
            if scout {
                bad.push(OrderField::Kind);
            }
            if o.mode > MAX_MODE {
                bad.push(OrderField::Mode);
            }
            match o.target {
                None => {}
                Some(Target::Enemy(c)) => {
                    // "An enemy contact must exist in the team's picture at
                    // the time of issue. A stale contact remains a valid
                    // reference."
                    if !cx.picture.contacts.iter().any(|ob| ob.contact == c) {
                        bad.push(OrderField::EnemyTarget);
                    }
                }
                Some(Target::Friend(k)) if k >= cx.roster_len => {
                    bad.push(OrderField::FriendTarget);
                }
                Some(Target::Point(p)) if !point_ok(p) => {
                    bad.push(OrderField::PointTarget);
                }
                Some(Target::Friend(_) | Target::Point(_)) => {}
            }
            if !point_ok(o.waypoint) {
                bad.push(OrderField::Waypoint);
            }
        }
        Order::Scout(o) => {
            if !scout {
                bad.push(OrderField::Kind);
            }
            if let ScoutOrder::GoTo(p) = o {
                if !point_ok(*p) {
                    bad.push(OrderField::Destination);
                }
            }
        }
    }
    match bad.iter().map(|f| f.reason()).min() {
        Some(reason) => {
            bad.sort();
            Err((reason, bad))
        }
        None => Ok(canonical(order)),
    }
}

/// Negative zero coordinates made positive.
fn canonical(order: &Order) -> Order {
    let z = |p: Vec2| Vec2::new(p.x + 0.0, p.y + 0.0);
    match *order {
        Order::Unit(mut o) => {
            o.waypoint = z(o.waypoint);
            if let Some(Target::Point(p)) = o.target {
                o.target = Some(Target::Point(z(p)));
            }
            Order::Unit(o)
        }
        Order::Scout(ScoutOrder::GoTo(p)) => Order::Scout(ScoutOrder::GoTo(z(p))),
        Order::Scout(ScoutOrder::Recall) => *order,
    }
}

/// What became of one replacement.
#[derive(Clone, Debug, PartialEq)]
pub enum OrderOutcome {
    /// It is the standing order now (as `order` holds it, made canonical).
    Accepted,
    /// It was refused.
    Refused {
        /// The first reason in the ruled order.
        reason: OrderRefusal,
        /// Every invalid field.
        invalid: Vec<OrderField>,
        /// The standing order kept.
        retained: Order,
    },
}

/// One replacement a coach supplied (ruleset v11 §10.3 [agreed], amending
/// T16): "Record each accepted order replacement with its tick, team,
/// roster position and complete order. Record each refused replacement
/// with its tick, team, roster position, complete attempted order, reason
/// for refusal and the standing order retained." A deliberate replacement
/// with an identical order is recorded; an unchanged slot is not.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderRecord {
    /// The coach call's tick.
    pub tick: u32,
    /// The team's gate number.
    pub gate: u32,
    /// The roster position the slot addresses.
    pub roster_index: usize,
    /// The order: as accepted, or exactly as attempted when refused
    /// (non-finite coordinates kept bit for bit).
    pub order: Order,
    /// Accepted or refused.
    pub outcome: OrderOutcome,
}

/// Feeds an order to the state hash: its kind, then every field, with the
/// optional target's presence and kind (ruleset v11 §10.3 T16 [council]:
/// "Include the order kind, optional-target kind and presence, all
/// applicable coordinates and identities, and all four data words where
/// applicable"). Coordinates go in bit for bit, so non-finite submitted
/// values are compared exactly.
pub(crate) fn hash_order(h: &mut Fnv, order: &Order) {
    match order {
        Order::Unit(o) => {
            h.word(1);
            h.word(u64::from(o.mode));
            h.vec(o.waypoint);
            match o.target {
                None => h.word(0),
                Some(Target::Enemy(c)) => {
                    h.word(1);
                    h.word(u64::from(c.0));
                }
                Some(Target::Friend(k)) => {
                    h.word(2);
                    h.len(k);
                }
                Some(Target::Point(p)) => {
                    h.word(3);
                    h.vec(p);
                }
            }
            o.data.iter().for_each(|&w| h.word(u64::from(w)));
        }
        Order::Scout(ScoutOrder::GoTo(p)) => {
            h.word(2);
            h.vec(*p);
        }
        Order::Scout(ScoutOrder::Recall) => h.word(3),
    }
}

impl OrderRecord {
    pub(crate) fn hash_into(&self, h: &mut Fnv) {
        h.word(u64::from(self.tick));
        h.word(u64::from(self.gate));
        h.len(self.roster_index);
        hash_order(h, &self.order);
        match &self.outcome {
            OrderOutcome::Accepted => h.word(0),
            OrderOutcome::Refused {
                reason,
                invalid,
                retained,
            } => {
                h.word(1 + *reason as u64);
                h.len(invalid.len());
                invalid.iter().for_each(|f| h.word(*f as u64));
                hash_order(h, retained);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensing::{ContactId, Observation, TeamLabel, UnitState};
    use krobots_api::catalogue::SizeClass;

    fn empty() -> Picture {
        Picture {
            contacts: Vec::new(),
            obstacles: Vec::new(),
            gates: Vec::new(),
            pads: Vec::new(),
            teams_seen: 0,
            reveals: Vec::new(),
            hit_reports: Vec::new(),
            broadcasts: Vec::new(),
        }
    }

    fn picture_with(contact: u32) -> Picture {
        Picture {
            contacts: vec![Observation {
                contact: ContactId(contact),
                pos: Vec2::new(100.0, 100.0),
                velocity: Vec2::new(0.0, 0.0),
                size: SizeClass::S,
                team: TeamLabel(1),
                state: UnitState::Active { protected: false },
                tick: 3,
            }],
            ..empty()
        }
    }

    fn cx<'a>(kind: UnitKind, picture: &'a Picture) -> OrderContext<'a> {
        OrderContext {
            kind,
            roster_len: 4,
            picture,
            width: 1400.0,
            height: 900.0,
        }
    }

    fn unit(mode: u8, waypoint: Vec2, target: Option<Target>) -> Order {
        Order::Unit(UnitOrder {
            mode,
            waypoint,
            target,
            data: [1, 2, 3, u32::MAX],
        })
    }

    #[test]
    fn defaults_hold_at_the_pad_or_go_to_it() {
        let pad = Vec2::new(60.0, 420.0);
        assert_eq!(
            default_order(UnitKind::Custom, pad),
            Order::Unit(UnitOrder {
                mode: 0,
                waypoint: pad,
                target: None,
                data: [0; 4]
            })
        );
        assert_eq!(
            default_order(UnitKind::Trooper, pad),
            default_order(UnitKind::Custom, pad)
        );
        assert_eq!(
            default_order(UnitKind::Scout, pad),
            Order::Scout(ScoutOrder::GoTo(pad))
        );
    }

    /// T5: every mode 0 to 15, every target kind, the closed boundary, any
    /// data bits, and a stale contact.
    #[test]
    fn legal_orders_are_accepted() {
        let p = picture_with(5);
        let c = cx(UnitKind::Custom, &p);
        for m in 0..=MAX_MODE {
            for target in [
                None,
                Some(Target::Enemy(ContactId(5))),
                Some(Target::Friend(0)),
                Some(Target::Friend(3)),
                Some(Target::Point(Vec2::new(1400.0, 900.0))),
            ] {
                let o = unit(m, Vec2::new(0.0, 900.0), target);
                assert_eq!(check(&o, &c), Ok(o));
            }
        }
        let s = cx(UnitKind::Scout, &p);
        for o in [
            Order::Scout(ScoutOrder::Recall),
            Order::Scout(ScoutOrder::GoTo(Vec2::new(1400.0, 0.0))),
        ] {
            assert_eq!(check(&o, &s), Ok(o));
        }
    }

    #[test]
    fn negative_zero_is_made_positive() {
        let p = empty();
        let o = unit(
            0,
            Vec2::new(-0.0, 5.0),
            Some(Target::Point(Vec2::new(3.0, -0.0))),
        );
        let Ok(Order::Unit(got)) = check(&o, &cx(UnitKind::Custom, &p)) else {
            panic!("accepted")
        };
        assert!(got.waypoint.x.is_sign_positive());
        let Some(Target::Point(t)) = got.target else {
            panic!()
        };
        assert!(t.y.is_sign_positive());
    }

    /// T7: each reason alone, then the ruled order with several at once,
    /// with every invalid field listed.
    #[test]
    fn refusals_take_the_first_reason_and_list_every_field() {
        let p = picture_with(5);
        let c = cx(UnitKind::Custom, &p);
        let ok = Vec2::new(10.0, 10.0);
        let cases = [
            (Order::Scout(ScoutOrder::Recall), OrderRefusal::WrongKind),
            (unit(16, ok, None), OrderRefusal::UnsupportedMode),
            (
                unit(0, ok, Some(Target::Enemy(ContactId(6)))),
                OrderRefusal::InvalidTarget,
            ),
            (
                unit(0, ok, Some(Target::Friend(4))),
                OrderRefusal::InvalidTarget,
            ),
            (
                unit(0, Vec2::new(f64::NAN, 1.0), None),
                OrderRefusal::InvalidPoint,
            ),
            (
                unit(0, Vec2::new(1400.0001, 1.0), None),
                OrderRefusal::InvalidPoint,
            ),
            (
                unit(0, Vec2::new(1.0, -1e-300), None),
                OrderRefusal::InvalidPoint,
            ),
            (
                unit(0, ok, Some(Target::Point(Vec2::new(f64::INFINITY, 0.0)))),
                OrderRefusal::InvalidPoint,
            ),
        ];
        for (o, why) in cases {
            assert_eq!(check(&o, &c).unwrap_err().0, why, "{o:?}");
        }
        let all_bad = unit(200, Vec2::new(f64::NAN, 0.0), Some(Target::Friend(9)));
        assert_eq!(
            check(&all_bad, &cx(UnitKind::Scout, &p)),
            Err((
                OrderRefusal::WrongKind,
                vec![
                    OrderField::Kind,
                    OrderField::Mode,
                    OrderField::FriendTarget,
                    OrderField::Waypoint
                ]
            ))
        );
        assert_eq!(
            check(&all_bad, &c).unwrap_err().0,
            OrderRefusal::UnsupportedMode
        );
        let s = cx(UnitKind::Scout, &p);
        assert_eq!(
            check(
                &Order::Scout(ScoutOrder::GoTo(Vec2::new(0.0, f64::NAN))),
                &s
            ),
            Err((OrderRefusal::InvalidPoint, vec![OrderField::Destination]))
        );
        assert_eq!(
            check(&unit(0, ok, None), &s),
            Err((OrderRefusal::WrongKind, vec![OrderField::Kind]))
        );
    }

    #[test]
    fn the_hash_sees_every_field_of_an_order() {
        let h = |o: &Order| {
            let mut f = Fnv::new();
            hash_order(&mut f, o);
            f.finish()
        };
        let base = UnitOrder {
            mode: 2,
            waypoint: Vec2::new(10.0, 20.0),
            target: None,
            data: [0; 4],
        };
        let mut seen = vec![h(&Order::Unit(base))];
        let mut variants = Vec::new();
        for w in 0..4 {
            let mut o = base;
            o.data[w] = 1;
            variants.push(o);
        }
        variants.push(UnitOrder { mode: 3, ..base });
        variants.push(UnitOrder {
            waypoint: Vec2::new(10.0, 21.0),
            ..base
        });
        variants.push(UnitOrder {
            target: Some(Target::Enemy(ContactId(0))),
            ..base
        });
        variants.push(UnitOrder {
            target: Some(Target::Friend(0)),
            ..base
        });
        variants.push(UnitOrder {
            target: Some(Target::Point(Vec2::new(0.0, 0.0))),
            ..base
        });
        for v in variants {
            seen.push(h(&Order::Unit(v)));
        }
        seen.push(h(&Order::Scout(ScoutOrder::Recall)));
        seen.push(h(&Order::Scout(ScoutOrder::GoTo(Vec2::new(0.0, 0.0)))));
        let n = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), n);
    }
}
