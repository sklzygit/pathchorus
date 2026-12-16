use pathchorus::{Decision::*, infer};
use std::path::PathBuf;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    let root = if cfg!(windows) { "C:/" } else { "/" };
    names
        .iter()
        .map(|name| PathBuf::from(root).join(name))
        .collect()
}

#[test]
fn duplicates_and_unchanged_files_do_not_vote() {
    let old = paths(&["a/x", "a/x", "a/y"]);
    let plan = infer(&old, &paths(&["b/x", "b/x", "a/y", "b/y"]), 2).unwrap();
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[&old[0]], Missing);
}

#[test]
fn copies_rank_by_support_and_path() {
    let old = paths(&["a/x", "a/y"]);
    let mut now = paths(&["d/x", "c/x", "z/y", "z/x"]);
    let plan = infer(&old, &now, 1).unwrap();
    let Review(options) = &plan[&old[0]] else {
        panic!()
    };
    assert_eq!(
        options.iter().map(|c| &c.destination).collect::<Vec<_>>(),
        [&now[3], &now[1], &now[0]]
    );
    now.reverse();
    assert_eq!(plan, infer(&old, &now, 1).unwrap());
}

#[test]
fn collisions_require_review() {
    let old = paths(&["a/x", "b/x"]);
    let plan = infer(&old, &paths(&["c/x"]), 1).unwrap();
    assert_eq!(plan.len(), 2);
    assert!(plan.values().all(|d| matches!(d,Review(v) if v.len()==1)));
}

#[test]
fn existing_files_are_reserved() {
    let old = paths(&["a/x", "b/x"]);
    assert_eq!(infer(&old, &old[1..], 1).unwrap()[&old[0]], Missing);
}

#[test]
fn invalid_inputs() {
    for bad in ["relative", "a/../b", ""] {
        let path = if bad == "relative" {
            PathBuf::from(bad)
        } else {
            paths(&[bad]).remove(0)
        };
        assert_eq!(
            infer(&paths(&[]), std::slice::from_ref(&path), 2),
            Err(path)
        );
    }
}
