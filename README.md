# pathchorus

Recover missing paths after moving a library, changing drives or restoring a backup.
Give Pathchorus the paths your app remembers and a fresh file listing. It infers
directory substitutions and returns a deterministic review plan without touching
the filesystem. No dependencies.

## Example

Two tracks moved together. A third copy of one track in Downloads has no
corroborating match, so a threshold of two filters it out.

```rust
use pathchorus::{infer, Decision};
use std::path::Path;

let root = if cfg!(windows) { Path::new("C:/") } else { Path::new("/") };
let old = [root.join("music/A/intro.wav"), root.join("music/B/end.wav")];
let now = [
    root.join("archive/A/intro.wav"),
    root.join("archive/B/end.wav"),
    root.join("Downloads/intro.wav"),
];
let plan = infer(&old, &now, 2).unwrap();
let Decision::Suggested(track) = &plan[&old[0]] else { panic!() };
assert_eq!(track.destination, now[0]);
assert_eq!(track.support, 2);
assert_eq!(track.from, root.join("music"));
assert_eq!(track.to, root.join("archive"));
```

## Add to a project

With access to the repository, add this to Cargo.toml.

```toml
[dependencies]
pathchorus = { git = "https://github.com/sklzygit/pathchorus.git", tag = "v0.1.0" }
```

## Reading the plan

- Existing paths are reserved. Duplicate inputs count once.
- Each shared trailing path segment sequence, down to the filename alone,
  gives a possible directory replacement. Each distinct missing path that
  lands on a listed file contributes one vote to that replacement.
- Each destination keeps its strongest mapping. Ties prefer the shorter
  source prefix. Zero and one both allow single-file matches.
- **Missing** means no destination reached the threshold. **Suggested** means
  one surviving destination with one claimant. **Review** covers competing
  destinations or a shared destination, even when one scores higher.
  Options sort by descending support then ascending path.

Use native absolute file paths without parent traversal. Matching uses Rust
path components, with no filesystem case folding, symlink resolution or
content checks. Renamed files cannot be matched by their old name.
A duplicate folder can look exactly like a move. Confirm identity before
saving changes or opening files, especially executables.

The filename index skips unrelated pairs. For a name appearing M times in
missing paths and N times in new paths, the algorithm compares M times N
pairs and stores one vote per matching suffix per pair. Scope inventories
to relevant folders when names repeat heavily.

## Development

Run `cargo test` for integration tests and the example above.
