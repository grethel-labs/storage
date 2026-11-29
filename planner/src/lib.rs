//! Plans the storage cluster: which node gives how much of its free space, which
//! nodes only use the storage, how much can be stored, and what survives what.
//!
//! Every node offers its free space minus what the applications on it still need
//! and a reserve for the system. A node whose offer is below a threshold stores
//! nothing and only uses the storage. A person can cap or set a node's offer.
//!
//! Copies of the same data go to different nodes, and to at least `min_places`
//! different places (sites or providers). The usable capacity is the largest amount
//! of data for which such a placement exists.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// Copies of every piece of data, 1 to 3.
    pub copies: u32,
    /// The copies of each piece of data are in at least this many places. 2 survives
    /// losing any place; more places survive more, but the smallest ones then limit
    /// what fits. Fewer places than this exist: all of them are used.
    pub min_places: u32,
    /// Share of a node's free space that stays free for the system, 0 to 90.
    pub reserve_percent: u32,
    /// At least this much stays free on every node, whatever the share says.
    pub reserve_min_gb: u64,
    /// A node offering less than this stores nothing.
    pub min_contribution_gb: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub name: String,
    /// The physical place or provider.
    pub place: String,
    pub free_gb: u64,
    /// What the applications on this node are still expected to need.
    #[serde(default)]
    pub services_gb: u64,
    /// A person's choice: offer at most this much. Zero keeps the node out.
    #[serde(default)]
    pub offer_gb: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub policy: Policy,
    pub nodes: Vec<Node>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Stores data.
    Storage,
    /// Uses the storage and serves it to its applications, but stores nothing.
    Gateway,
}

#[derive(Debug, Clone, Serialize)]
pub struct Share {
    pub name: String,
    pub place: String,
    pub role: Role,
    pub contribution_gb: u64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub nodes: Vec<Share>,
    pub offered_gb: u64,
    pub usable_gb: u64,
    pub copies: u32,
    /// In how many different places the copies of each piece of data are.
    pub places_per_data: u32,
    pub survives_losing_any_node: bool,
    pub survives_losing_any_place: bool,
    /// Writing needs two of three copies; with fewer copies it needs all of them.
    pub writes_continue_when_a_node_is_lost: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    Invalid(String),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::Invalid(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for PlanError {}

fn check(input: &Input) -> Result<(), PlanError> {
    let fail = |text: &str| Err(PlanError::Invalid(text.to_string()));
    let p = &input.policy;
    if !(1..=3).contains(&p.copies) {
        return fail("copies must be 1, 2 or 3");
    }
    if !(1..=p.copies).contains(&p.min_places) {
        return fail("min_places must be between 1 and copies");
    }
    if p.reserve_percent > 90 {
        return fail("reserve_percent must be at most 90");
    }
    if input.nodes.is_empty() || input.nodes.len() > 1000 {
        return fail("between 1 and 1000 nodes are expected");
    }
    let mut names = std::collections::BTreeSet::new();
    for node in &input.nodes {
        if node.name.is_empty() || node.place.is_empty() {
            return fail("every node needs a name and a place");
        }
        if node.free_gb > 1_000_000_000 {
            return fail("free_gb is not plausible");
        }
        if !names.insert(node.name.as_str()) {
            return fail("node names must be unique");
        }
    }
    Ok(())
}

fn share(node: &Node, policy: &Policy) -> Share {
    let reserve =
        (node.free_gb * u64::from(policy.reserve_percent) / 100).max(policy.reserve_min_gb);
    let spare = node
        .free_gb
        .saturating_sub(node.services_gb)
        .saturating_sub(reserve);
    let (offer, chosen) = match node.offer_gb {
        Some(limit) => (limit.min(spare), Some(limit)),
        None => (spare, None),
    };
    let (role, contribution, reason) = if chosen == Some(0) {
        (Role::Gateway, 0, "kept out by choice".to_string())
    } else if offer < policy.min_contribution_gb {
        (
            Role::Gateway,
            0,
            format!(
                "only {offer} GB to spare, below the threshold of {} GB",
                policy.min_contribution_gb
            ),
        )
    } else if chosen.is_some_and(|limit| limit > spare) {
        (
            Role::Storage,
            offer,
            format!(
                "asked for {} GB, but only {spare} GB are spare",
                chosen.unwrap_or(0)
            ),
        )
    } else if chosen.is_some() {
        (Role::Storage, offer, "as chosen".to_string())
    } else {
        (
            Role::Storage,
            offer,
            format!(
                "{} GB free, minus {} GB for applications and {reserve} GB reserve",
                node.free_gb, node.services_gb
            ),
        )
    };
    Share {
        name: node.name.clone(),
        place: node.place.clone(),
        role,
        contribution_gb: contribution,
        reason,
    }
}

/// Whether `data` GB can be stored `copies` times with the copies on different nodes
/// and in at least `spread` places. With at most three copies, "in at least `spread`
/// places" means: no place holds more than `copies - spread + 1` of them.
fn fits(places: &BTreeMap<&str, Vec<u64>>, copies: u64, spread: u64, data: u64) -> bool {
    let per_piece = copies - spread + 1;
    let room: u64 = places
        .values()
        .map(|nodes| {
            // One node holds at most one copy of a piece of data.
            let by_nodes: u64 = nodes.iter().map(|c| (*c).min(data)).sum();
            by_nodes.min(per_piece * data)
        })
        .sum();
    room >= copies * data
}

fn largest(places: &BTreeMap<&str, Vec<u64>>, copies: u64, spread: u64) -> u64 {
    let total: u64 = places.values().flatten().sum();
    let (mut low, mut high) = (0, total / copies);
    while low < high {
        let middle = (low + high).div_ceil(2);
        if fits(places, copies, spread, middle) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    low
}

pub fn plan(input: &Input) -> Result<Plan, PlanError> {
    check(input)?;
    let copies = input.policy.copies;
    let shares: Vec<Share> = input
        .nodes
        .iter()
        .map(|n| share(n, &input.policy))
        .collect();
    let mut places: BTreeMap<&str, Vec<u64>> = BTreeMap::new();
    for s in shares.iter().filter(|s| s.role == Role::Storage) {
        places
            .entry(s.place.as_str())
            .or_default()
            .push(s.contribution_gb);
    }
    let storing = places.values().map(Vec::len).sum::<usize>() as u32;
    let offered: u64 = places.values().flatten().sum();
    let mut warnings = Vec::new();

    let spread = input.policy.min_places.min(places.len() as u32).max(1);
    let usable = if storing < copies {
        warnings.push(format!(
            "{copies} copies need {copies} nodes with space; only {storing} offer enough"
        ));
        0
    } else {
        largest(&places, u64::from(copies), u64::from(spread))
    };
    let places_per_data = if usable == 0 { 0 } else { spread };

    let total_places: std::collections::BTreeSet<&str> =
        input.nodes.iter().map(|n| n.place.as_str()).collect();
    if usable > 0 && places_per_data < input.policy.min_places && places_per_data >= 2 {
        warnings.push(format!(
            "only {} places offer enough space, so copies are in {places_per_data}",
            places.len()
        ));
    }
    if usable > 0 && copies > 1 && places_per_data < 2 {
        warnings.push(if places.len() > 1 {
            "copies may all be in one place; set min_places to 2 to survive losing a place"
                .to_string()
        } else if total_places.len() > 1 {
            "all stored copies are in one place; the other places offer too little space"
                .to_string()
        } else {
            "all copies are in one place: a fire or theft there loses all of them".to_string()
        });
    }
    if usable > 0 && copies == 1 {
        warnings.push("one copy only: losing a disk loses data".to_string());
    }
    if usable > 0 && offered / u64::from(copies) > usable * 5 / 4 {
        warnings.push(format!(
            "{} GB of the offered space cannot be used: it is unevenly spread over nodes or places",
            offered - usable * u64::from(copies)
        ));
    }
    if usable > 0 && copies == 2 {
        warnings.push(
            "with two copies, writing stops while a node is away; reading goes on".to_string(),
        );
    }

    Ok(Plan {
        survives_losing_any_node: usable > 0 && copies > 1,
        survives_losing_any_place: usable > 0 && places_per_data >= 2,
        // Three copies need two to write. Losing one node keeps two of them.
        writes_continue_when_a_node_is_lost: usable > 0 && copies == 3,
        nodes: shares,
        offered_gb: offered,
        usable_gb: usable,
        copies,
        places_per_data,
        warnings,
    })
}
