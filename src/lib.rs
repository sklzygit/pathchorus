#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

/// A directory substitution and its strongest evidence for this destination.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Candidate {
    pub destination: PathBuf,
    pub from: PathBuf,
    pub to: PathBuf,
    /// Distinct missing paths explained by this substitution, including this one.
    pub support: usize,
}

/// Review decisions keyed by the original path.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Decision {
    /// No substitution met the support threshold.
    Missing,
    /// Exactly one supported destination, with no competing original.
    Suggested(Candidate),
    /// Multiple destinations or multiple originals claiming one destination.
    Review(Vec<Candidate>),
}

/// Infer directory moves from two inventories of native paths.
///
/// Duplicates count once. Existing files are reserved and omitted from the
/// report. Use at least two votes to avoid isolated filename matches.
///
/// Returns the first invalid input (relative, parent traversal, or no filename).
pub fn infer<P: AsRef<Path>, Q: AsRef<Path>>(
    original: &[P],
    current: &[Q],
    minimum: usize,
) -> Result<BTreeMap<PathBuf, Decision>, PathBuf> {
    let old = inventory(original)?;
    let now = inventory(current)?;
    let mut report = BTreeMap::new();
    let mut names = BTreeMap::new();
    for file in now.difference(&old) {
        names
            .entry(file.file_name().unwrap())
            .or_insert_with(Vec::new)
            .push(file);
    }
    // Each matching suffix implies one possible replacement of its parent prefix.
    let mut votes = BTreeMap::new();
    for file in old.difference(&now) {
        report.insert(file.clone(), Decision::Missing);
        if let Some(matches) = names.get(file.file_name().unwrap()) {
            for &target in matches {
                let mut a = file.as_path();
                let mut b = target.as_path();
                while a.file_name().is_some() && a.file_name() == b.file_name() {
                    a = a.parent().unwrap();
                    b = b.parent().unwrap();
                    votes
                        .entry((a, b))
                        .or_insert_with(Vec::new)
                        .push((file, target));
                }
            }
        }
    }
    let mut choices = BTreeMap::new();
    let mut claims = BTreeMap::new();
    for ((from, to), pairs) in votes {
        let support = pairs.len();
        if support < minimum {
            continue;
        }
        for (file, target) in pairs {
            claims
                .entry(target)
                .or_insert_with(BTreeSet::new)
                .insert(file);
            let best = choices
                .entry(file)
                .or_insert_with(BTreeMap::new)
                .entry(target)
                .or_insert_with(|| Candidate {
                    destination: target.clone(),
                    from: from.into(),
                    to: to.into(),
                    support,
                });
            if support > best.support {
                best.from = from.into();
                best.to = to.into();
                best.support = support;
            }
        }
    }
    for (file, options) in choices {
        let mut ranked: Vec<_> = options.into_values().collect();
        ranked.sort_by_key(|c| std::cmp::Reverse(c.support));
        let decision = if ranked.len() == 1 && claims[&ranked[0].destination].len() == 1 {
            Decision::Suggested(ranked.pop().unwrap())
        } else {
            Decision::Review(ranked)
        };
        report.insert(file.clone(), decision);
    }
    Ok(report)
}

fn inventory<P: AsRef<Path>>(paths: &[P]) -> Result<BTreeSet<PathBuf>, PathBuf> {
    paths
        .iter()
        .map(|p| {
            let p = p.as_ref();
            if !p.is_absolute()
                || p.file_name().is_none()
                || p.components().any(|c| c == Component::ParentDir)
            {
                Err(p.to_owned())
            } else {
                Ok(p.components().collect())
            }
        })
        .collect()
}
