//! The setups the storage has to work in, and what must hold in each.

use storage_planner::{Input, Node, Policy, Role, plan};

fn policy(copies: u32) -> Policy {
    Policy {
        copies,
        min_places: copies.min(2),
        reserve_percent: 10,
        reserve_min_gb: 10,
        min_contribution_gb: 50,
    }
}

fn node(name: &str, place: &str, free_gb: u64) -> Node {
    Node {
        name: name.into(),
        place: place.into(),
        free_gb,
        services_gb: 0,
        offer_gb: None,
    }
}

#[test]
fn small_nodes_only_use_the_storage() {
    let input = Input {
        policy: policy(3),
        nodes: vec![
            Node {
                services_gb: 60,
                ..node("nuc-a", "home", 120)
            },
            node("server-1", "home", 2000),
            node("server-2", "home", 2000),
            node("vps", "provider", 500),
        ],
    };
    let found = plan(&input).unwrap();
    let nuc = &found.nodes[0];
    assert_eq!((nuc.role, nuc.contribution_gb), (Role::Gateway, 0));
    assert!(nuc.reason.contains("below the threshold"), "{}", nuc.reason);
    assert_eq!(found.nodes[1].contribution_gb, 1800);
    // Two places only: one copy at the provider limits what fits.
    assert_eq!(found.usable_gb, 450);
    assert_eq!(found.places_per_data, 2);
    assert!(found.survives_losing_any_place && found.writes_continue_when_a_node_is_lost);
    assert!(
        found.warnings.iter().any(|w| w.contains("cannot be used")),
        "{:?}",
        found.warnings
    );
}

#[test]
fn three_equal_nodes_in_one_place_survive_a_node_but_not_the_place() {
    let input = Input {
        policy: policy(3),
        nodes: (1..=3)
            .map(|i| node(&format!("n{i}"), "home", 1000))
            .collect(),
    };
    let found = plan(&input).unwrap();
    assert_eq!(found.usable_gb, 900);
    assert!(found.survives_losing_any_node && !found.survives_losing_any_place);
    assert!(found.warnings.iter().any(|w| w.contains("one place")));
}

#[test]
fn uneven_nodes_are_used_as_far_as_copies_allow() {
    let input = Input {
        policy: Policy {
            reserve_percent: 0,
            reserve_min_gb: 0,
            ..policy(2)
        },
        nodes: vec![
            node("big", "a", 1000),
            node("s1", "a", 100),
            node("s2", "a", 100),
        ],
    };
    // The big node holds one copy of everything; the others the second copy.
    assert_eq!(plan(&input).unwrap().usable_gb, 200);
}

#[test]
fn a_person_decides_how_much_a_node_gives() {
    let chosen = |offer| Node {
        offer_gb: Some(offer),
        ..node("a", "home", 1000)
    };
    let input = |offer| Input {
        policy: policy(1),
        nodes: vec![chosen(offer)],
    };
    assert_eq!(plan(&input(300)).unwrap().offered_gb, 300);
    let kept_out = plan(&input(0)).unwrap();
    assert_eq!(
        (kept_out.nodes[0].role, kept_out.usable_gb),
        (Role::Gateway, 0)
    );
    let too_much = plan(&input(5000)).unwrap();
    assert_eq!(too_much.offered_gb, 900, "never more than is spare");
    assert!(too_much.nodes[0].reason.contains("only 900 GB are spare"));
}

#[test]
fn too_few_nodes_with_space_store_nothing_and_say_why() {
    let input = Input {
        policy: policy(3),
        nodes: vec![
            node("a", "home", 1000),
            node("b", "home", 1000),
            node("nuc", "home", 20),
        ],
    };
    let found = plan(&input).unwrap();
    assert_eq!(found.usable_gb, 0);
    assert!(!found.survives_losing_any_node);
    assert!(found.warnings[0].contains("only 2 offer enough"));
}

#[test]
fn asking_for_three_places_lets_the_smallest_one_limit_everything() {
    let mut input = Input {
        policy: policy(3),
        nodes: vec![
            node("a1", "one", 1000),
            node("a2", "one", 1000),
            node("b", "two", 1000),
            node("c", "three", 500),
        ],
    };
    let two = plan(&input).unwrap();
    assert_eq!(two.places_per_data, 2);
    assert!(two.survives_losing_any_place);
    input.policy.min_places = 3;
    let three = plan(&input).unwrap();
    assert_eq!(three.places_per_data, 3);
    assert_eq!(three.usable_gb, 450, "the smallest place limits it");
    assert!(
        two.usable_gb > three.usable_gb,
        "{} {}",
        two.usable_gb,
        three.usable_gb
    );
}

#[test]
fn bad_input_is_refused() {
    for (copies, nodes) in [
        (0, vec![node("a", "x", 1)]),
        (4, vec![node("a", "x", 1)]),
        (1, vec![]),
        (1, vec![node("a", "x", 1), node("a", "y", 1)]),
        (1, vec![node("a", "", 1)]),
    ] {
        assert!(
            plan(&Input {
                policy: policy(copies),
                nodes
            })
            .is_err()
        );
    }
}

/// The capacity formula against a brute force placement of single units.
#[test]
fn the_usable_capacity_matches_an_exhaustive_placement() {
    fn place(
        capacity: &mut [u64],
        places: &[usize],
        copies: usize,
        min: usize,
        need: usize,
    ) -> bool {
        // Try every set of `copies` different nodes that spans enough places.
        let count = places
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            .min(min);
        fn search(
            capacity: &mut [u64],
            places: &[usize],
            copies: usize,
            spread: usize,
            left: usize,
        ) -> bool {
            if left == 0 {
                return true;
            }
            let n = capacity.len();
            for mask in 0u32..(1 << n) {
                if mask.count_ones() as usize != copies {
                    continue;
                }
                let chosen: Vec<usize> = (0..n).filter(|i| mask & (1 << i) != 0).collect();
                let seen: std::collections::BTreeSet<usize> =
                    chosen.iter().map(|i| places[*i]).collect();
                if seen.len() < spread || chosen.iter().any(|i| capacity[*i] == 0) {
                    continue;
                }
                chosen.iter().for_each(|i| capacity[*i] -= 1);
                let done = search(capacity, places, copies, spread, left - 1);
                chosen.iter().for_each(|i| capacity[*i] += 1);
                if done {
                    return true;
                }
            }
            false
        }
        search(capacity, places, copies, count, need)
    }

    // A small deterministic walk over many shapes.
    let mut seed = 7u64;
    let mut next = move |range: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % range
    };
    for _ in 0..600 {
        let n = 2 + next(3) as usize;
        let copies = 1 + next(3.min(n as u64)) as u32;
        let places: Vec<usize> = (0..n).map(|_| next(3) as usize).collect();
        let capacity: Vec<u64> = (0..n).map(|_| 1 + next(4)).collect();
        let min_places = 1 + next(u64::from(copies)) as u32;
        let input = Input {
            policy: Policy {
                copies,
                min_places,
                reserve_percent: 0,
                reserve_min_gb: 0,
                min_contribution_gb: 1,
            },
            nodes: (0..n)
                .map(|i| node(&format!("n{i}"), &format!("p{}", places[i]), capacity[i]))
                .collect(),
        };
        let found = plan(&input).unwrap().usable_gb as usize;
        let mut room = capacity.clone();
        let best = (0..=16)
            .rev()
            .find(|d| place(&mut room, &places, copies as usize, min_places as usize, *d))
            .unwrap_or(0);
        assert_eq!(
            found, best,
            "copies {copies}/{min_places}, places {places:?}, {capacity:?}"
        );
    }
}
