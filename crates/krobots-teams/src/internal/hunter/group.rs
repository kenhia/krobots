//! Groups of units, for a coach: a small helper written in team code, not
//! part of the interface (Ken, sprint 006: "a simple group helper in coach
//! code (create a group, add and remove units, send a group order that
//! fills each member's slot)").
//!
//! The rules give a coach one slot per roster position and nothing else:
//! "There is no separate group or broadcast order" (ref-10 §6, T4). A group
//! is the coach's own bookkeeping that turns one decision into one order
//! per member. Copy this file into your own team if it helps.

use krobots_api::orders::Order;

/// A set of roster positions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Group {
    /// Membership by roster position.
    members: Vec<bool>,
}

impl Group {
    /// An empty group for a roster of `roster_len` units.
    pub fn new(roster_len: usize) -> Self {
        Self {
            members: vec![false; roster_len],
        }
    }

    /// Adds the unit at roster position `k`; adding a member again does
    /// nothing.
    pub fn add(&mut self, k: usize) {
        self.members[k] = true;
    }

    /// Removes the unit at roster position `k`; removing a non-member does
    /// nothing.
    pub fn remove(&mut self, k: usize) {
        self.members[k] = false;
    }

    /// Whether the unit at roster position `k` is a member.
    pub fn contains(&self, k: usize) -> bool {
        self.members.get(k).copied().unwrap_or(false)
    }

    /// The members' roster positions, in roster order.
    pub fn members(&self) -> impl Iterator<Item = usize> + '_ {
        self.members
            .iter()
            .enumerate()
            .filter(|(_, m)| **m)
            .map(|(k, _)| k)
    }

    /// Whether the group has no members.
    pub fn is_empty(&self) -> bool {
        !self.members.iter().any(|m| *m)
    }

    /// Sends `order` to every member: fills each member's slot with it.
    /// Slots of units outside the group are left as they are.
    pub fn send(&self, order: Order, slots: &mut [Option<Order>]) {
        for k in self.members() {
            slots[k] = Some(order);
        }
    }

    /// As [`Group::send`], but only to members whose standing order
    /// (`standing`, as the coach view gives it) is not already `order`. A
    /// replacement identical to the standing order is legal but recorded,
    /// so this keeps the order record to real changes.
    pub fn send_changed(&self, order: Order, standing: &[Order], slots: &mut [Option<Order>]) {
        for k in self.members() {
            if standing[k] != order {
                slots[k] = Some(order);
            }
        }
    }

    /// The members as bits, roster position `k` at bit `k % 64` of word
    /// `k / 64`: for a coach's replay declaration.
    pub fn words(&self) -> Vec<u64> {
        let mut words = vec![0u64; self.members.len().div_ceil(64)];
        for k in self.members() {
            words[k / 64] |= 1 << (k % 64);
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use krobots_api::geom::Vec2;
    use krobots_api::orders::{mode, UnitOrder};

    #[test]
    fn a_group_adds_removes_and_sends_to_its_members_only() {
        let mut g = Group::new(5);
        assert!(g.is_empty());
        g.add(1);
        g.add(3);
        g.add(3);
        assert_eq!(g.members().collect::<Vec<_>>(), vec![1, 3]);
        g.remove(1);
        g.remove(4);
        g.add(0);
        assert_eq!(g.members().collect::<Vec<_>>(), vec![0, 3]);
        assert!(g.contains(3) && !g.contains(1) && !g.contains(99));
        assert_eq!(g.words(), vec![0b1001]);

        let go = Order::Unit(UnitOrder::new(mode::ATTACK, Vec2::new(10.0, 20.0)));
        let mut slots = vec![None; 5];
        g.send(go, &mut slots);
        assert_eq!(slots, vec![Some(go), None, None, Some(go), None]);

        // Only members whose standing order differs are sent it.
        let hold = Order::Unit(UnitOrder::new(mode::HOLD, Vec2::new(1.0, 1.0)));
        let standing = vec![go, hold, hold, hold, hold];
        let mut slots = vec![None; 5];
        g.send_changed(go, &standing, &mut slots);
        assert_eq!(slots, vec![None, None, None, Some(go), None]);
    }
}
