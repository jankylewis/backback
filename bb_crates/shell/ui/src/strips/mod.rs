//! Where the panes around the editor sit (BB-FEAT-129): each at its own
//! place, or side by side in one strip under the editor, as dropped.

mod bb_saved;
#[cfg(test)]
mod tests;

/// A pane that drags by its title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pane {
    /// Find in Files, references, Problems, a rename preview, or Debug.
    Results,
    /// The shells.
    Terminal,
    /// A test's output or failure.
    Output,
    /// EXPLORER and TESTS: beside the editor until dropped into a strip.
    Explorer,
}

impl Pane {
    /// Every pane, as their own strips lie from the top down.
    pub const ALL: [Self; 4] = [Self::Results, Self::Terminal, Self::Output, Self::Explorer];
}

/// The most panes side by side in one strip.
pub const MAX_SIDE_BY_SIDE: usize = 3;

/// The half of a pane that another one is dropped on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    /// The dropped pane goes left of it.
    Left,
    /// The dropped pane goes right of it.
    Right,
}

/// A pane, and the pane whose strip it is in.
type Seat = (Pane, Pane);

/// The strips. Each belongs to the pane that was there first: it keeps that
/// pane's place and height, whatever is dropped beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strips {
    /// Strip by strip, each one's panes left to right.
    seats: [Seat; 4],
}

impl Default for Strips {
    fn default() -> Self {
        Self {
            seats: Pane::ALL.map(|pane: Pane| (pane, pane)),
        }
    }
}

impl Strips {
    /// Whose strip `pane` is in: its own until it is dropped beside another.
    #[must_use]
    pub fn owner_of(&self, pane: Pane) -> Pane {
        self.seats
            .iter()
            .find(|seat: &&Seat| seat.0 == pane)
            .map_or(pane, |seat: &Seat| seat.1)
    }

    /// The panes in `owner`'s strip, left to right.
    pub fn panes_of(&self, owner: Pane) -> impl Iterator<Item = Pane> + '_ {
        self.seats
            .iter()
            .filter(move |seat: &&Seat| seat.1 == owner)
            .map(|seat: &Seat| seat.0)
    }

    /// Whether `pane` has a strip to itself.
    #[must_use]
    pub fn alone(&self, pane: Pane) -> bool {
        self.panes_of(self.owner_of(pane)).count() == 1
    }

    /// Whether `pane` can go beside `target`: into a strip under the editor
    /// that has room, or to another place in the strip it is in.
    #[must_use]
    pub fn takes(&self, pane: Pane, target: Pane) -> bool {
        let owner: Pane = self.owner_of(target);
        pane != target
            && owner != Pane::Explorer
            && (self.owner_of(pane) == owner || self.panes_of(owner).count() < MAX_SIDE_BY_SIDE)
    }

    /// `pane` was dropped on a half of `target`: it goes into that strip, on
    /// that side of it, if the strip takes it.
    pub fn put_beside(&mut self, pane: Pane, target: Pane, half: Half) {
        if !self.takes(pane, target) {
            return;
        }
        if self.owner_of(pane) != self.owner_of(target) {
            self.put_apart(pane);
        }
        let owner: Pane = self.owner_of(target);
        let mut seats: Vec<Seat> = self.without(pane);
        let at: usize = seats
            .iter()
            .position(|seat: &Seat| seat.0 == target)
            .map_or(seats.len(), |at: usize| match half {
                Half::Left => at,
                Half::Right => at.saturating_add(1),
            });
        seats.insert(at, (pane, owner));
        self.sit(seats);
    }

    /// `pane` goes back to its usual place. Panes left behind in a strip that
    /// was `pane`'s go on together, in the first one's; EXPLORER is last, so
    /// it never has others in its own place.
    pub fn put_apart(&mut self, pane: Pane) {
        let heir: Option<Pane> = self
            .panes_of(pane)
            .filter(|other: &Pane| *other != pane)
            .min();
        let mut seats: Vec<Seat> = self
            .without(pane)
            .into_iter()
            .map(|(other, owner): Seat| match heir {
                Some(heir) if owner == pane => (other, heir),
                Some(_) | None => (other, owner),
            })
            .collect();
        seats.push((pane, pane));
        self.sit(seats);
    }

    fn without(self, pane: Pane) -> Vec<Seat> {
        self.seats
            .iter()
            .copied()
            .filter(|seat: &Seat| seat.0 != pane)
            .collect()
    }

    /// Take `seats` strip by strip, so that one layout has one form.
    fn sit(&mut self, mut seats: Vec<Seat>) {
        seats.sort_by_key(|seat: &Seat| seat.1);
        if let Ok(seats) = <[Seat; 4]>::try_from(seats) {
            self.seats = seats;
        }
    }
}
