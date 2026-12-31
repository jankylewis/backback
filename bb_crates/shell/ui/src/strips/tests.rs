use super::Pane::{Explorer, Output, Results, Terminal};
use super::{Half, Pane, Strips, MAX_SIDE_BY_SIDE};
use crate::Typography;

/// Each strip under the editor that holds a pane: whose it is, and its panes.
fn shown(strips: Strips) -> Vec<(Pane, Vec<Pane>)> {
    [Results, Terminal, Output]
        .into_iter()
        .map(|owner: Pane| (owner, strips.panes_of(owner).collect()))
        .filter(|(_, panes): &(Pane, Vec<Pane>)| !panes.is_empty())
        .collect()
}

/// The usual layout after `drops`, each a pane, its target and the half.
fn after(drops: &[(Pane, Pane, Half)]) -> Strips {
    let mut strips: Strips = Strips::default();
    for (pane, target, half) in drops {
        strips.put_beside(*pane, *target, *half);
    }
    strips
}

#[test]
fn a_dropped_pane_joins_the_strip_on_the_half_it_was_dropped_on() {
    assert_eq!(
        shown(Strips::default()),
        [
            (Results, vec![Results]),
            (Terminal, vec![Terminal]),
            (Output, vec![Output])
        ]
    );
    let left: Strips = after(&[(Terminal, Output, Half::Left)]);
    assert_eq!(
        shown(left),
        [(Results, vec![Results]), (Output, vec![Terminal, Output])]
    );
    let right: Strips = after(&[(Terminal, Output, Half::Right)]);
    assert_eq!(shown(right)[1], (Output, vec![Output, Terminal]));
    let up: Strips = after(&[(Output, Terminal, Half::Right)]);
    assert_eq!(shown(up)[1], (Terminal, vec![Terminal, Output]));
    assert!(!up.alone(Output) && !up.alone(Terminal) && up.alone(Results));
}

#[test]
fn three_side_by_side_is_the_most_in_any_order() {
    for (half, wanted) in [
        (Half::Left, vec![Terminal, Results, Output]),
        (Half::Right, vec![Terminal, Output, Results]),
    ] {
        let all: Strips = after(&[(Terminal, Output, Half::Left), (Results, Output, half)]);
        assert_eq!(shown(all), [(Output, wanted)]);
    }
}

#[test]
fn a_full_strip_refuses_a_fourth_pane() {
    let full: Strips = after(&[
        (Terminal, Output, Half::Left),
        (Explorer, Output, Half::Right),
        (Results, Terminal, Half::Left),
    ]);
    assert_eq!(shown(full)[1], (Output, vec![Terminal, Output, Explorer]));
    assert_eq!(shown(full)[0], (Results, vec![Results]), "refused");
    assert!(!full.takes(Results, Output) && full.takes(Explorer, Terminal));
}

#[test]
fn the_explorer_drops_into_a_strip_but_nothing_drops_beside_the_editor() {
    let mut strips: Strips = after(&[(Terminal, Explorer, Half::Left)]);
    assert_eq!(strips, Strips::default());
    strips.put_beside(Explorer, Output, Half::Left);
    assert_eq!(shown(strips)[2], (Output, vec![Explorer, Output]));
    strips.put_apart(Output);
    assert_eq!(strips, Strips::default(), "left alone, it goes back beside");
}

#[test]
fn a_pane_moves_within_its_strip_and_the_strip_stays_where_it_is() {
    let mut strips: Strips = after(&[(Terminal, Output, Half::Left)]);
    strips.put_beside(Output, Terminal, Half::Left);
    assert_eq!(shown(strips)[1], (Output, vec![Output, Terminal]));
    let same: Strips = strips;
    strips.put_beside(Terminal, Terminal, Half::Left);
    strips.put_beside(Terminal, Output, Half::Right);
    assert_eq!(strips, same, "already there");
}

#[test]
fn a_pane_taken_out_gets_its_own_strip_and_the_rest_stay_together() {
    for taken in [Terminal, Output] {
        let mut strips: Strips = after(&[(Terminal, Output, Half::Right)]);
        strips.put_apart(taken);
        assert_eq!(strips, Strips::default(), "{taken:?} out: as before");
    }
    let all: Strips = after(&[
        (Terminal, Output, Half::Left),
        (Results, Output, Half::Right),
    ]);
    let mut strips: Strips = all;
    strips.put_apart(Output);
    assert_eq!(
        shown(strips),
        [(Results, vec![Terminal, Results]), (Output, vec![Output])]
    );
    let mut strips: Strips = all;
    strips.put_apart(Terminal);
    assert_eq!(shown(strips)[1], (Output, vec![Output, Results]));
}

/// Every layout drops can make is saved and read back; the usual one adds no
/// line, so a version from before the strips still reads the file.
#[test]
fn every_layout_is_kept_and_a_file_without_one_has_the_usual() {
    let mut seen: Vec<Strips> = vec![Strips::default()];
    let mut at: usize = 0;
    while let Some(strips) = seen.get(at).copied() {
        at += 1;
        for pane in Pane::ALL {
            for target in Pane::ALL {
                for half in [Half::Left, Half::Right] {
                    let mut next: Strips = strips;
                    next.put_beside(pane, target, half);
                    if !seen.contains(&next) {
                        seen.push(next);
                    }
                }
            }
        }
    }
    // Without EXPLORER: the usual one, 3 pairs x 2 owners x 2 orders, all
    // three in 6 orders x 3 owners. EXPLORER with one other: 3 x 2 orders,
    // the other two apart or paired (4 ways). With two: 3 pairs x 2 owners
    // x 6 orders. Never all four.
    assert_eq!(seen.len(), (1 + 12 + 18) + 6 * (1 + 4) + 36);
    assert!(seen.iter().all(|strips: &Strips| {
        Pane::ALL
            .iter()
            .all(|owner: &Pane| strips.panes_of(*owner).count() <= MAX_SIDE_BY_SIDE)
    }));
    for strips in seen {
        let saved: Typography = Typography {
            strips,
            ..Typography::default()
        };
        assert_eq!(Typography::decode(&saved.encode()).unwrap(), saved);
        assert_eq!(Strips::decode(&strips.encode()), Some(strips));
    }
    assert!(!Typography::default().encode().contains("panes="));
}

#[test]
fn a_layout_that_cannot_be_is_refused() {
    for bad in [
        "",
        "terminal",
        "results@results,terminal@terminal,output@output",
        "results@results,terminal@terminal,output@output,output@output",
        "results@results,terminal@terminal,output@output,editor@editor",
        "results@terminal,terminal@output,output@output,explorer@explorer",
        "results@output,terminal@output,output@output,explorer@output",
        "results@results,terminal@explorer,output@output,explorer@explorer",
    ] {
        assert_eq!(Strips::decode(bad), None, "{bad:?}");
    }
    assert!(Typography::decode("backback settings v1\npanes=x\n").is_err());
}
