# Working rules for this tree

1. **`main` is never dirty.** A session ends with `git status --porcelain` printing nothing.
   Unfinished work is committed in small, semantic commits and pushed; nothing is left
   "for later". Work in progress lives on a branch or a worktree, never as uncommitted
   edits on `main`.
2. **The gate is `scripts/gate.sh`** (clippy, external tools, full test suite) and it runs
   before every commit. `.githooks/pre-push` runs the cheap half on every push. A clone
   needs `git config core.hooksPath .githooks` once to arm it.
3. **One target dir per worktree.** Give each worktree its own `CARGO_TARGET_DIR`, or
   `cargo clean -p <crate>` between trees. Sharing one target dir across checkouts lets
   cargo reuse objects compiled with another tree's `CARGO_MANIFEST_DIR`, which bakes a
   dead path into `env!("CARGO_MANIFEST_DIR")` and fails corpus tests for no visible
   reason.
4. **Tests only shell out to tools the gate can find.** `scripts/check-external-tools.sh`
   verifies every `Command::new("name")` literal resolves on this host. If a test needs a
   tool, the gate must be able to say so before the test runs.
5. **Commits are one thought each, one lowercase conventional line, no trailers**, and
   every commit is a green bisect point: clippy and the test suite pass *at that commit*,
   which includes updating the call sites of an API or lint attribute the commit adds.
