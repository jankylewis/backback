//! The strips in the settings file: `panes=` and `pane@strip` for each pane,
//! e.g. `terminal@output` for the terminal in the output's strip.

use super::{Pane, Seat, Strips, MAX_SIDE_BY_SIDE};

impl Pane {
    /// Its name in the settings file.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Results => "results",
            Self::Terminal => "terminal",
            Self::Output => "output",
            Self::Explorer => "explorer",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pane: &Self| pane.key() == key)
    }
}

impl Strips {
    /// The value of the `panes` line.
    #[must_use]
    pub fn encode(&self) -> String {
        self.seats
            .map(|(pane, owner): Seat| format!("{}@{}", pane.key(), owner.key()))
            .join(",")
    }

    /// The whole `panes` line; none for the usual layout, so a version from
    /// before the strips still reads the file.
    #[must_use]
    pub(crate) fn line(self) -> String {
        if self == Self::default() {
            String::new()
        } else {
            format!("panes={}\n", self.encode())
        }
    }

    /// Read [`Self::encode`]'s text; `None` unless each pane is there once,
    /// in the strip of a pane that is in its own, and drops could make it.
    #[must_use]
    pub fn decode(value: &str) -> Option<Self> {
        let seats: Vec<Seat> = value
            .split(',')
            .map(|seat: &str| {
                let (pane, owner): (&str, &str) = seat.split_once('@')?;
                Some((Pane::from_key(pane)?, Pane::from_key(owner)?))
            })
            .collect::<Option<Vec<Seat>>>()?;
        let each_once: bool = seats.len() == Pane::ALL.len()
            && Pane::ALL
                .iter()
                .all(|pane: &Pane| seats.iter().any(|seat: &Seat| seat.0 == *pane));
        let owned: bool = seats
            .iter()
            .all(|seat: &Seat| seats.contains(&(seat.1, seat.1)));
        let mut out: Self = Self::default();
        out.sit(seats);
        let fits: bool = out.panes_of(Pane::Explorer).count() <= 1
            && Pane::ALL
                .iter()
                .all(|owner: &Pane| out.panes_of(*owner).count() <= MAX_SIDE_BY_SIDE);
        (each_once && owned && fits).then_some(out)
    }
}
