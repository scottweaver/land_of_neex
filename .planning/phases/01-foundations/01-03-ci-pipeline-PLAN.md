---
phase: 01-foundations
plan: 03
type: execute
wave: 2
depends_on: [01-01-workspace-skeleton, 01-02-legal-docs]
files_modified:
  - .github/workflows/ci.yml
autonomous: false
requirements: [FND-05, FND-06]
tags: [ci, github-actions, guardrail, foundations]
must_haves:
  truths:
    - "Pushing any branch or opening a PR against master triggers CI on ubuntu-latest"
    - "CI runs, in order: Swatinem/rust-cache → cargo check → cargo fmt --check → cargo clippy -D warnings → cargo test → asset-byte grep"
    - "A commit that adds a tracked `.CC`, `MAZE*`, `.TIL`, or `.PAL` file causes CI to fail with a clear \"WoX asset bytes detected\" error"
    - "A clean commit that follows the workspace and lint rules passes CI without intervention"
    - "The CI workflow uses the same Rust toolchain (1.89.0) as local development, via the committed rust-toolchain.toml"
  artifacts:
    - path: ".github/workflows/ci.yml"
      provides: "GitHub Actions workflow running the Phase 1 guardrail pipeline"
      contains: "ubuntu-latest"
      min_lines: 50
  key_links:
    - from: ".github/workflows/ci.yml"
      to: "rust-toolchain.toml"
      via: "rustup auto-selects pinned channel"
      pattern: "rust-toolchain"
    - from: ".github/workflows/ci.yml"
      to: "Cargo.toml workspace"
      via: "cargo check/fmt/clippy/test --workspace"
      pattern: "--workspace"
    - from: ".github/workflows/ci.yml asset-byte step"
      to: ".gitignore asset patterns"
      via: "git ls-files | grep -E '...'"
      pattern: "git\\s+ls-files"
---

<objective>
Create the GitHub Actions CI workflow that enforces Phase 1's hard guarantees: workspace compiles, formats, lints, and tests cleanly on every push/PR; and committed WoX asset bytes (`*.CC`, `MAZE*`, `*.TIL`, `*.PAL`) are rejected by a non-bypassable authoritative gate.

Purpose: CI is the gate that prevents `--no-verify` and "forgot to run locally" from leaking guardrail failures into master. The asset-byte grep is the authoritative Pitfall 11 gate (`.gitignore` is defense-in-depth; CI is the enforcement). The lint pipeline prevents Phase 2+ from accumulating fmt/clippy drift that's painful to retrofit.

Output: A single `.github/workflows/ci.yml` committed to the repo, verified by the developer via a real push that exercises both the happy path and the asset-byte rejection path.
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/execute-plan.md
@$HOME/.claude/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@.planning/phases/01-foundations/01-CONTEXT.md
@.planning/research/PITFALLS.md
@.planning/research/STACK.md
@.planning/phases/01-foundations/01-01-workspace-skeleton-PLAN.md
@.planning/phases/01-foundations/01-02-legal-docs-PLAN.md

<interfaces>
<!-- Expected workspace state when this plan runs (post-Wave 1). -->
- Cargo.toml (workspace root, resolver=2, bevy pinned 0.18)
- rust-toolchain.toml (channel = 1.89.0)
- 11 crates exist (5 wox-*, 5 neex-*, 1 neex-app binary)
- .gitignore has the asset-byte patterns as defense-in-depth
- PROVENANCE.md / CONTRIBUTING.md / BEVY_VERSION_NOTES.md / README.md exist

<!-- Decisions this plan implements (from 01-CONTEXT.md). -->
- D-06: CI runs on GitHub Actions (not local-only, not pre-commit-only)
- D-07: CI fires on `push` (any branch) AND `pull_request` (target master)
- D-08: Single `ubuntu-latest` job (Linux-only for v1)
- D-09: Steps in order — cache → cargo check → fmt → clippy → test → asset-byte grep
- D-10: Asset-byte grep uses `git ls-files | grep -E '...'` over tracked files only
- D-14: cargo-nextest NOT wired into Phase 1 CI (stock cargo test is sufficient)

<!-- Research references for implementation details. -->
- Swatinem/rust-cache: https://github.com/Swatinem/rust-cache — pin exact version (Claude's call per D-10 discretion)
- FND-06 patterns: `*.CC`, `MAZE*`, `*.TIL`, `*.PAL` (case-insensitive match to cover Windows-cased uploads)
</interfaces>
</context>

<tasks>

<task type="auto" tdd="false">
  <name>Task 1: Create .github/workflows/ci.yml with the 6-step pipeline and asset-byte guardrail</name>
  <read_first>
    - .planning/phases/01-foundations/01-CONTEXT.md (D-06 through D-10, D-14 — authoritative)
    - .planning/research/PITFALLS.md §Pitfall 6 (Bevy version churn — CI must pin Rust/Bevy), §Pitfall 11 (committed assets — CI grep is the authoritative gate)
    - Cargo.toml (confirm workspace member list — CI runs `cargo check --workspace` against it)
    - rust-toolchain.toml (confirm 1.89.0 — CI uses this via rustup's auto-selection)
    - .gitignore (confirm asset-pattern alignment — CI patterns must match .gitignore patterns)
  </read_first>
  <files>.github/workflows/ci.yml</files>
  <behavior>
    - Workflow file is valid YAML and GitHub Actions syntax
    - Triggers on `push` (any branch) AND `pull_request` with `branches: [master]`
    - Runs on `ubuntu-latest`
    - Uses Swatinem/rust-cache for dependency caching
    - Runs all 6 steps in the order specified by D-09
    - Asset-byte grep step fails the build with a clear "WoX asset bytes detected" error message on match
    - Workflow does NOT install mold (CI uses default linker; mold is a local-only dev convenience per D-12)
  </behavior>
  <action>
Create the directory `.github/workflows/` if it does not exist, then write the file below.

**File: `.github/workflows/ci.yml`**

```yaml
name: CI

# Triggers per D-07:
# - push to any branch → gives single-maintainer push-to-master flow a guardrail
# - pull_request → gives PRs a distinct status check
on:
  push:
    branches: ['**']
  pull_request:
    branches: [master]

# Sensible defaults for a Rust workspace.
env:
  CARGO_TERM_COLOR: always
  RUSTFLAGS: "-D warnings"
  # Opt out of incremental compilation in CI — faster cold builds, smaller cache.
  CARGO_INCREMENTAL: "0"

jobs:
  # Single job per D-08: Linux-only for v1. Windows/macOS earn their matrix seats
  # when platform expansion becomes v2 scope.
  check:
    name: Workspace check / fmt / clippy / test / guardrail
    runs-on: ubuntu-latest
    timeout-minutes: 30

    steps:
      - name: Checkout
        uses: actions/checkout@v4
        with:
          # Need full history for `git ls-files` to enumerate tracked files
          # accurately in the asset-byte grep step.
          fetch-depth: 1

      - name: Install Linux build dependencies for Bevy
        # Bevy 0.18 with x11 + wayland features needs these system libraries
        # on ubuntu-latest to build successfully.
        run: |
          sudo apt-get update
          sudo apt-get install -y --no-install-recommends \
            libasound2-dev \
            libudev-dev \
            libwayland-dev \
            libxkbcommon-dev \
            pkg-config

      - name: Install Rust toolchain
        # rust-toolchain.toml pins 1.89.0; rustup reads it automatically on
        # first cargo invocation. Explicit setup-toolchain step just ensures
        # rustup is on PATH and components are installed.
        uses: dtolnay/rust-toolchain@stable
        with:
          toolchain: "1.89.0"
          components: rustfmt, clippy

      # Step 1 (D-09.1): Cache ~/.cargo/registry, ~/.cargo/git, target/.
      # Bevy pulls a huge transitive dep graph; without cache, CI time balloons.
      - name: Cache cargo artifacts
        uses: Swatinem/rust-cache@v2
        with:
          # Separate caches per workflow/job so dependency changes don't
          # invalidate unrelated caches.
          shared-key: "workspace-check"
          cache-on-failure: true

      # Step 2 (D-09.2): Workspace compiles.
      - name: cargo check
        run: cargo check --workspace --all-targets

      # Step 3 (D-09.3): Formatting matches rustfmt defaults.
      - name: cargo fmt --check
        run: cargo fmt --all -- --check

      # Step 4 (D-09.4): Clippy lints clean (zero warnings).
      - name: cargo clippy
        run: cargo clippy --workspace --all-targets -- -D warnings

      # Step 5 (D-09.5): All tests pass. Stock cargo test per D-14 (no nextest
      # in Phase 1 — reconsider post-Phase 3 when test count grows).
      - name: cargo test
        run: cargo test --workspace --all-targets

      # Step 6 (D-09.6, D-10): Asset-byte guardrail (FND-06, Pitfall 11).
      # Scope: tracked files only via `git ls-files` — the working tree may
      # contain /WoX/ (gitignored) legitimately for local dev; we only reject
      # files that have been staged/committed.
      #
      # Patterns per FND-06:
      #   *.CC      — archive files (case-insensitive to catch `.CC` and `.cc`)
      #   MAZE*     — extracted map files
      #   *.TIL     — tileset files
      #   *.PAL     — palette files
      #
      # Failure mode: print the offending path and exit 1 with a clear
      # "WoX asset bytes detected" message. Success: print "no WoX asset
      # bytes tracked in git" and exit 0.
      - name: Asset-byte guardrail (no committed WoX bytes)
        run: |
          set -eo pipefail
          echo "Scanning tracked files for WoX asset bytes..."
          # -iE: case-insensitive extended regex
          # Pattern anchors: extensions at end-of-path; MAZE* matches basenames
          # starting with MAZE (case-insensitive).
          MATCHES=$(git ls-files | grep -iE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' || true)
          if [ -n "$MATCHES" ]; then
            echo "::error::WoX asset bytes detected in the repository."
            echo "::error::Land of Neex must not commit copyrighted game assets."
            echo "::error::Offending tracked files:"
            while IFS= read -r path; do
              echo "::error::  $path"
            done <<< "$MATCHES"
            echo "::error::See CONTRIBUTING.md Hard Rule 3 and .gitignore."
            exit 1
          fi
          echo "OK: no WoX asset bytes tracked in git."
```

**Implementation notes for the executor:**

1. **Create the `.github/workflows/` directory** if it does not exist (it won't — Phase 1 is greenfield):
   ```
   mkdir -p .github/workflows
   ```

2. **Write the YAML file** exactly as above. YAML is whitespace-sensitive — preserve 2-space indentation.

3. **Validate locally if possible** — the developer can run `actionlint` or similar if installed, but this is not required. GitHub's workflow parser will validate on first push.

4. **Do NOT install mold** in CI. Per D-12, mold is a local-only dev ergonomics choice. Adding `sudo apt install mold` to CI would succeed but adds unnecessary install time and diverges from the D-10 "bash is sufficient" principle.

5. **Do NOT add a matrix** for Windows/macOS (D-08). If this were v1.1 scope, we'd add `strategy.matrix.os`, but v1.0 is Linux-only per PROJECT.md.

6. **Do NOT add cargo-nextest** (D-14). Stock `cargo test --workspace` is the authoritative invocation. Revisit after Phase 3 when test count grows.

7. **Pin action versions:**
   - `actions/checkout@v4` (current stable)
   - `Swatinem/rust-cache@v2` (current stable)
   - `dtolnay/rust-toolchain@stable` with explicit `toolchain: "1.89.0"` — belt-and-suspenders with rust-toolchain.toml

8. **The pipe regex** `(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)` is case-insensitive (`-iE` flag) so it catches `XEEN.CC`, `xeen.cc`, `Xeen.CC`, `MAZE0001.DAT`, `maze0001.dat`, `foo.TIL`, `FOO.pal`, etc. The `(^|/)maze` anchor prevents false positives like `amazement.md` while catching both top-level `MAZE0001.DAT` and nested `path/to/MAZE9999.evt`.

9. **Error messages use GitHub Actions log grouping** (`::error::`) so the GitHub UI surfaces the failure prominently in the PR/commit summary.

After writing the file, run these local sanity checks:

```bash
# YAML parseable (requires python3 with pyyaml, or use `yq` if available)
python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))" && echo "YAML OK"

# Workflow file is where GitHub expects it
test -f .github/workflows/ci.yml

# The grep regex correctly accepts/rejects test cases — simulate the guardrail
# NOTE: these commands require a git repo; they are sanity checks, not tests.
echo "XEEN.CC" | grep -iE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && echo "grep matches .CC correctly"
echo "foo/MAZE0001.DAT" | grep -iE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && echo "grep matches MAZE* correctly"
echo "src/amazement.rs" | grep -iE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' || echo "grep correctly ignores 'amazement.rs'"
echo "README.md" | grep -iE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' || echo "grep correctly ignores README.md"
```

Do NOT commit yet — commit happens after the human-verify checkpoint passes.
  </action>
  <verify>
    <automated>
test -f .github/workflows/ci.yml && [ "$(wc -l < .github/workflows/ci.yml)" -ge 50 ] && python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))" && grep -q 'ubuntu-latest' .github/workflows/ci.yml && grep -q 'Swatinem/rust-cache' .github/workflows/ci.yml && grep -q 'cargo check --workspace' .github/workflows/ci.yml && grep -q 'cargo fmt --all -- --check' .github/workflows/ci.yml && grep -q 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml && grep -q 'cargo test --workspace' .github/workflows/ci.yml && grep -q 'git ls-files' .github/workflows/ci.yml && grep -q 'WoX asset bytes detected' .github/workflows/ci.yml && grep -q 'pull_request' .github/workflows/ci.yml && grep -q 'branches: \[master\]' .github/workflows/ci.yml && grep -q '1.89.0' .github/workflows/ci.yml && ! grep -qE 'cargo-nextest|nextest' .github/workflows/ci.yml && ! grep -qE 'mold|fuse-ld' .github/workflows/ci.yml && echo "" | grep -iE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' >/dev/null || true && echo "XEEN.CC" | grep -qiE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && echo "path/to/MAZE0001.DAT" | grep -qiE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && echo "foo.TIL" | grep -qiE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && echo "bar.PAL" | grep -qiE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && ! echo "src/amazement.rs" | grep -qiE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && ! echo "README.md" | grep -qiE '(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)' && echo "TASK-1 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - `.github/workflows/ci.yml` exists and is valid YAML (parseable by `yaml.safe_load`)
    - Workflow triggers on `push` to all branches AND `pull_request` targeting `master` (verified by presence of `pull_request` + `branches: [master]` tokens)
    - Runs on `ubuntu-latest` exclusively (no matrix, no windows/macos strings)
    - Uses `Swatinem/rust-cache` action (verified by token match)
    - Pins Rust toolchain to `1.89.0` (verified by literal `1.89.0` match in the file)
    - Contains, in sequence, these six step invocations: `cargo check --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, plus `git ls-files` asset-byte grep and the literal string "WoX asset bytes detected"
    - Does NOT contain `nextest` or `cargo-nextest` (per D-14)
    - Does NOT contain `mold` or `fuse-ld` in CI steps (per D-12 — mold is local-only)
    - Asset-byte grep regex is correct: matches `XEEN.CC`, `path/to/MAZE0001.DAT`, `foo.TIL`, `bar.PAL`; does NOT match `src/amazement.rs` or `README.md` (all four positive + two negative test cases verified inline in the automated check)
    - File is at least 50 lines (substantive workflow, not a stub)
  </acceptance_criteria>
  <done>`.github/workflows/ci.yml` is valid YAML, implements D-06..D-10, with a correct asset-byte grep regex. Ready for human-verify checkpoint.</done>
</task>

<task type="checkpoint:human-verify" gate="blocking">
  <name>Task 2: Human verification — push to GitHub, watch CI pass, confirm asset-byte guardrail rejects a test CC file</name>
  <what-built>
    - `.github/workflows/ci.yml` — GitHub Actions workflow with the 6-step pipeline and asset-byte guardrail
    - Triggers on push (any branch) + PR (→ master)
    - Runs on ubuntu-latest with Rust 1.89.0 and Swatinem/rust-cache
  </what-built>
  <how-to-verify>
    **Developer: this checkpoint requires pushing to GitHub and observing the Actions tab. It verifies FND-05 (CI runs cargo check/fmt/clippy on every push) and FND-06 (CI fails on committed WoX bytes). Do NOT skip — this is the only way to verify the authoritative gate works before other phases depend on it.**

    ### Part A — Happy path (CI passes on a clean workspace)

    1. Ensure the local workspace is clean and all three plans' files are committed:
       ```
       git status
       ```
       Should show zero untracked/modified files.

    2. Push the current branch (likely `master`) to GitHub:
       ```
       git push origin master
       ```
       (Or whichever branch the GSD workflow is committing on.)

    3. Open the GitHub Actions tab:
       ```
       gh run watch
       ```
       (Or visit `https://github.com/scottweaver/land_of_neex/actions` in a browser.)

    4. Watch the "CI" workflow run. Expected:
       - **All 6 steps pass (green checkmarks):** checkout, install deps, install Rust, cargo cache, cargo check, cargo fmt --check, cargo clippy, cargo test, asset-byte guardrail.
       - **Asset-byte step output:** "OK: no WoX asset bytes tracked in git."
       - **Total run time:** ~8-15 minutes on first run (Bevy cold compile); ~2-5 minutes on cached subsequent runs.

    ### Part B — Sad path (CI rejects a committed WoX asset)

    1. Create a test branch (throwaway, will be deleted):
       ```
       git checkout -b ci-assetbyte-test
       ```

    2. Create a harmless placeholder file with a forbidden name:
       ```
       echo "dummy" > TEST_XEEN.CC
       git add -f TEST_XEEN.CC   # -f overrides .gitignore
       git commit -m "test(ci): verify asset-byte guardrail rejects .CC files"
       git push -u origin ci-assetbyte-test
       ```

    3. Watch the CI run for this branch:
       ```
       gh run watch
       ```

       Expected:
       - Steps 1-5 pass (workspace is still valid).
       - **Step 6 (asset-byte guardrail) FAILS** with the error:
         ```
         WoX asset bytes detected in the repository.
         Land of Neex must not commit copyrighted game assets.
         Offending tracked files:
           TEST_XEEN.CC
         See CONTRIBUTING.md Hard Rule 3 and .gitignore.
         ```
       - The GitHub UI shows the workflow run as red/failed.
       - A PR opened from this branch to master would be blocked.

    4. **Clean up the test branch and commit:**
       ```
       git checkout master
       git branch -D ci-assetbyte-test
       git push origin --delete ci-assetbyte-test
       # If a PR was created, close it.
       ```

       (The `TEST_XEEN.CC` file should not remain anywhere — the branch deletion removes it from the remote, and `git checkout master` removes it from the working tree. Verify with `ls | grep -i xeen` — only `.planning/` references should appear.)

    ### Part C — Sanity: MAZE* pattern also rejected

    Optional but recommended — repeat Part B with a file named `MAZE0001.DAT`:
    ```
    git checkout -b ci-maze-test
    echo "dummy" > MAZE0001.DAT
    git add -f MAZE0001.DAT
    git commit -m "test(ci): verify asset-byte guardrail rejects MAZE* files"
    git push -u origin ci-maze-test
    gh run watch
    # Expect: guardrail fails with MAZE0001.DAT as the offending file.
    # Clean up: git checkout master && git branch -D ci-maze-test && git push origin --delete ci-maze-test
    ```

    ### Approval criteria

    - [ ] Part A: clean push passes all 6 CI steps.
    - [ ] Part B: CI correctly rejects a committed `.CC` file with the expected error message.
    - [ ] Part C (optional): CI correctly rejects a committed `MAZE*` file.
    - [ ] All test branches cleaned up (no `TEST_XEEN.CC`, `MAZE0001.DAT`, or test branches remaining in the repo or on the remote).

    **If Part A fails**, describe the failing step and its error output — the planner will create a gap-closure PLAN.md.
    **If Part B fails** (i.e., CI does NOT reject the test file), this is a critical defect in the guardrail regex or workflow trigger. Describe and do not approve until fixed.
  </how-to-verify>
  <resume-signal>Type "approved" after Parts A and B (minimum) pass and all test branches are cleaned up. Otherwise describe which part failed and how.</resume-signal>
  <files>n/a — human verification only; no files in the repo are produced or modified. Task 2 Part B creates a transient test branch that is deleted before approval.</files>
  <action>Present the how-to-verify Parts A, B, and optionally C to the developer and wait for the resume signal. The developer pushes to GitHub (happy path), then creates a throwaway branch with a placeholder .CC file to exercise the asset-byte guardrail end-to-end, then cleans up. No file modifications to the repository proper are made — only transient test branches that are deleted.</action>
  <verify>Developer manually pushes to GitHub, observes the Actions tab, creates and pushes a test branch with a forbidden filename, observes the guardrail reject it, cleans up the test branch, and types "approved" — OR describes which part failed.</verify>
  <done>Developer has confirmed that FND-05 is met (CI runs cargo check/fmt/clippy/test on every push against ubuntu-latest with Rust 1.89.0) AND FND-06 is met (CI fails with "WoX asset bytes detected" on a committed .CC file). All test branches are deleted and the master branch is clean.</done>
</task>

</tasks>

<threat_model>
## Trust Boundaries

| Boundary | Description |
|----------|-------------|
| Developer commit → GitHub remote | CI is the authoritative enforcement point; local `.gitignore` is defense-in-depth |
| GitHub Actions → GitHub-owned secrets | Phase 1 CI uses no secrets — no deployment, no cloud access, no package publishing |
| GitHub Actions → third-party actions | `actions/checkout@v4`, `Swatinem/rust-cache@v2`, `dtolnay/rust-toolchain@stable` — pinned major versions |

## STRIDE Threat Register

| Threat ID | Category | Component | Disposition | Mitigation Plan |
|-----------|----------|-----------|-------------|-----------------|
| T-01-10 | Information disclosure | Committed WoX asset bytes | mitigate | Asset-byte grep step rejects tracked files matching `*.CC`, `MAZE*`, `*.TIL`, `*.PAL`. Regex verified against positive and negative test cases in Task 1's automated verify AND exercised end-to-end in Task 2's human checkpoint Part B |
| T-01-11 | Tampering | Supply-chain attack via third-party GitHub Actions | mitigate | Pin major versions (`@v4`, `@v2`, `@stable`). Not SHA-pinning (overhead vs. value for Phase 1); revisit if threat model changes or a concrete incident emerges. Swatinem and dtolnay are well-known, widely-used maintainers |
| T-01-12 | Denial of service | Runaway CI compute | mitigate | `timeout-minutes: 30` caps job runtime; Phase 1 CI has no parallelism to overrun. Cache reduces cold-start cost |
| T-01-13 | Elevation of privilege | GITHUB_TOKEN scope | accept | Default job token has read-only access to the repo; no write permissions needed for Phase 1 CI. No explicit permissions block needed — default restricted scope is sufficient for check/fmt/clippy/test/grep |
| T-01-14 | Tampering | Guardrail bypass via `--no-verify` | mitigate | CI runs on push (post-receive hook equivalent) — developer cannot skip it by bypassing local pre-commit hooks. D-06 explicitly chose GitHub Actions over local pre-commit precisely for this property |
</threat_model>

<verification>
Overall phase checks after Plan 03:

```bash
# Workflow file exists and is valid YAML
test -f .github/workflows/ci.yml
python3 -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))"

# All six D-09 steps present in the correct conceptual order (by grep line number)
grep -n 'cargo check --workspace' .github/workflows/ci.yml
grep -n 'cargo fmt --all -- --check' .github/workflows/ci.yml
grep -n 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml
grep -n 'cargo test --workspace' .github/workflows/ci.yml
grep -n 'git ls-files' .github/workflows/ci.yml

# Developer has exercised Task 2 Part A (happy path) and Part B (asset-byte rejection)
# — confirmed via the human-verify checkpoint resume signal
```
</verification>

<success_criteria>
Plan 03 completes when:
1. `.github/workflows/ci.yml` exists with valid YAML (FND-05)
2. Workflow triggers on push (any branch) + PR (→ master) per D-07
3. Runs on ubuntu-latest with Rust 1.89.0 per D-08, D-11
4. All 6 pipeline steps present and in order per D-09: cache → check → fmt → clippy → test → asset-byte grep
5. Asset-byte grep uses `git ls-files` (not working-tree scan) per D-10, targeting `*.CC`, `MAZE*`, `*.TIL`, `*.PAL` patterns
6. Regex verified correct via inline positive/negative test cases (Task 1 automated)
7. Developer has pushed to GitHub and observed CI pass on a clean workspace (Task 2 Part A)
8. Developer has pushed a test branch with `TEST_XEEN.CC` and observed CI reject with "WoX asset bytes detected" error (Task 2 Part B, FND-06)
9. Test branches cleaned up; no WoX asset names remain anywhere in the repo
</success_criteria>

<output>
After completion, create `.planning/phases/01-foundations/01-03-ci-pipeline-SUMMARY.md` using the standard summary template. The summary must record:
- Pinned action versions actually used (checkout, rust-cache, rust-toolchain)
- First-run CI duration (cold cache) and subsequent-run duration (warm cache)
- Screenshot or quoted log excerpt of the asset-byte rejection from Task 2 Part B
- Decisions folded: D-06, D-07, D-08, D-09, D-10, D-14
- Requirements satisfied: FND-05 (CI pipeline), FND-06 (asset-byte guardrail)
- Any divergences from the plan (e.g., if ubuntu-latest pointed to a different Ubuntu version than expected and caused Bevy dep install issues)
</output>
