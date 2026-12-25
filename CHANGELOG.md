# Changelog

All notable changes to `cargo-grip4rust` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Changed (library paths)
The library's modules follow its folders as one DAG, as cargo-mudball4rust
asks. Breaking for a dependent of `grip4rust-core`; no score moves.
- `MethodPurityRegistry::build(files, struct_registry)` is
  `MethodPurityRegistryBuilder::new().build(files, struct_registry)`, in
  `analysis::method_purity_registry_builder`: the builder runs
  `HiddenDepFinder` over each method, and the finder reads the registry, so
  the registry no longer builds itself. `MethodPurityRegistry` keeps
  `is_known_pure_method` and gains `new(pure_methods)`, which the builder
  calls. The builder's tests are the registry's former build tests, moved.
- `detection::hidden_dep_finder::HiddenDepFinder` moves to
  `analysis::hidden_dep_finder::HiddenDepFinder`, beside the struct and
  method-purity registries it reads.
- The records the seams speak move into `traits/`, beside `Scorer` and
  `ReportRenderer`: `reporting::grip_report::GripReport` ->
  `traits::grip_report::GripReport`, `reporting::render_failure::RenderFailure`
  -> `traits::render_failure::RenderFailure`, `reporting::module_stats::ModuleStats`
  -> `traits::module_stats::ModuleStats`, `reporting::overall_stats::OverallStats`
  -> `traits::overall_stats::OverallStats`, `reporting::offender::Offender` ->
  `traits::offender::Offender`, `reporting::scores::Scores` ->
  `traits::scores::Scores`.

### Changed (development)
- Stage 2 runs on serge4rust 0.3.6 and gates cargo-mudball4rust, right after
  cargo-shear and before dry4rust: every import between a crate's files and
  every dependency between the workspace's crates follows the folder tree as
  one DAG, against `mudball4rust-baseline.json`, which holds no offence, only
  the figures. CI installs cargo-mudball4rust.
- Stage 2 runs on serge4rust 0.3.7 and gates cargo-octopus4rust, right after
  cargo-shear and before mudball4rust: no struct holding injected
  collaborators writes two of them on one path in too many methods, or
  tangles them too much. No struct reaches a threshold, so there is no
  baseline. CI installs cargo-octopus4rust.
- `just sync` and `cargo xtask sync` are gone: stage 1 no longer starts with
  `cargo update`. `just ripe` plans each compatible move and the round applies
  it under both stages; a blind sync inside them moved more than the upgrade
  being checked.

## [0.12.0] — 2026-11-28

Breaking, three ways: `grip4rust-core`'s public API takes syn 3's syntax types
where it took syn 2's; unstable syntax parses as syn 3 reads it, so a file with
default field values or a `const impl` is now scored and one with an
`impl const` or a `static ||` coroutine closure no longer is; and a receiver
written out with its type is scored by what the type says, so
`self: &mut Self` is impure, as `&mut self` is. Across both scoring changes no
score measured moves: beggar, faction, cartel and this repository print
byte-identical output. This crate's own score holds at 64.

### Fixed
- A scoring change: a method whose receiver is written out with its type is
  scored by what the type says. `self: &mut Self` takes `&mut`, exactly as
  `&mut self` does, so the method is impure and never trusted as a pure
  accessor; `self: &Self` is `&self`, and a by-value type -- `self: Box<Self>`,
  `self: Rc<Self>` -- is by value, as `self` is. `FunctionPurity::has_mut_param`,
  which `ItemClassifier`'s purity checks and `MethodPurityRegistry` read,
  matched the `&mut self` shorthand only and took every typed receiver as by
  value, as it did under syn 2, so `fn next(self: &mut Self) -> u32` scored
  pure. The type is read as a typed parameter's is: a `&mut` reference, in
  parentheses or not, so `self: Pin<&mut Self>` stays by value, as `x: Pin<&mut
  T>` does. No score measured moves: release builds before and after, run with
  `--json` over beggar, faction, cartel and this repository, printed
  byte-identical output -- none of them writes a typed receiver.

### Changed
- `grip4rust-core` parses with syn 3 (`3.0.10`) in place of syn 2, so the tree
  carries one copy of syn. No score measured moves: release builds before and
  after, run over beggar, faction, cartel and this repository, in text,
  `--verbose` and `--json`, printed byte-identical output. Where syn 3 reads
  differently is unstable syntax, and a file syn cannot parse is left out of
  the score whole, as it always was: a file with default field values
  (`struct S { a: u32 = 1 }`) or a `const impl` is now scored, and one with an
  `impl const` or a `static ||` coroutine closure no longer is. For a library
  caller it breaks: every `pub` function of core that takes a syntax node --
  `FunctionPurity`, `ItemClassifier`, `StructRegistry`, `TypePathSegments`,
  `InlineModule`, `DepWeightLadder` -- takes syn 3's, and `HiddenDepFinder`,
  `IoCallFinder` and `UnsafeFinder` implement syn 3's `Visit`.
- `EntryPoint::run` is no longer marked `#[must_use]`: from Rust 1.100 the
  `ExitCode` it returns is, and clippy's `double_must_use` refuses the second
  mark. Ignoring the exit code still warns, on 1.100 and later.

### Changed (development)
- `xtask` takes its gates from serge4rust 0.3.2, the house's gate library, on
  crates.io: every stage 2 gate but the self-analysis one, the stage that runs
  them, the `CommandRunner` they are constructed against, their failures,
  crap4rust's report, stage 1's lock sync and the commit scoring. `xtask` keeps
  `main.rs`, which configures them with this repository's constants, and what
  is this tool's alone: the self-analysis gate and the grip4rust report it
  reads, on serge4rust's `Gate` and `CommandRunner`, with their twenty tests.
  The rest of `xtask/src` goes, and its tests with it: serge4rust carries
  them. A green run reads as it did; a tool that fails to run is reported in
  serge4rust's words. `xtask` no longer declares `syn` or `tempfile`.
- An unsafe method is tested as impure, and as never a trusted accessor:
  `ItemClassifier::is_impl_method_impure` and `MethodPurityRegistry` each gain
  the test their unsafe check lacked, which the move to syn 3's `Safety`
  touched.
- `[workspace.metadata.ripe4rust]` names the gates, `just stage1` and `just
  stage2`, so every move `cargo ripe4rust plan` (`just ripe`) proposes is held
  to the bar every change is.
- serge4rust moves to 0.3.3, which says how a run ended plainly: `could not
  run, exit code 2` or `could not run, terminated by signal` where it said
  `exit code Some(2)` or `exit code None`, and the same in a report crap4rust
  did not produce. The self-analysis gate says it the same way, with
  serge4rust's `ProcessEnd`: a failed run reads `could not run, exit code 101`,
  its stderr below, where it read `exit code Some(101)`. `published` in
  `[workspace.metadata.ripe4rust]` names `grip4rust-core`, so ripe4rust asks
  about a breaking dependency in its public API as a breaking change of ours.
- The documents say what is: stern4rust's 39 rules, stage 1's `sync` and stage
  2's `cargo deny` in the README, and the source paths and names under
  `core/src` in `docs/`.

## [0.11.0] - 2026-11-25

Seven defects, reported by sentinel4rust's first mutation round over `core`
(its survivors answered under Changed (development)), fixed test first. Minor
rather than patch: scores move -- a hidden dependency passed into a method
called on `self` is now counted -- `--threshold` prints the report it used to
withhold, two lines of the summary print what they always claimed to, and
`OverallStats`, `ModuleStats`, `Scores` and `ItemCounts` change shape. This
crate's own score holds at 64.

### Fixed
- A hidden dependency in the arguments of a method called on `self` is
  counted. `HiddenDepFinder` returned before visiting anything beneath a call
  whose receiver was a bare `self`, so `self.save(Database::connect())` counted
  no dependency where `store.save(Database::connect())` counted one. The call
  on `self` itself is still none: `self.helper()` counts nothing.
  `HiddenDepFinder::is_bare_self`, private, goes. Scores of code passing a
  constructor or a std module call straight into a method of its own fall;
  this crate's own absolute total falls from 86.49 to 85.89, its score holding
  at 64.
- `--verbose` prints each function's `contr:` from the `grip_absolute` its
  `FunctionInfo` carries, the figure JSON reports and the totals sum.
  `VerboseFunctionsRenderer` worked it out again from `is_pure`,
  `has_trait_seam` and `dep_weight` through its own `ContributionSchedule`: one
  figure with two sources, which agreed only while nothing set one apart from
  the other. No output changes, the collector setting both from one schedule.
- `MethodPurityRegistry` leaves test code out, as `Collector` does: a module,
  an inherent impl or a method marked for tests is not walked, so an accessor
  defined only for tests no longer vouches for a production call of the same
  name. It walks an inline module through the shared `InlineModule`, as
  `Collector` does, rather than its own copy of the walk.
- The summary's trait line counts impure methods, as the percentage beside it
  and `docs/FORMULA.md`'s `trait_ratio` always have: `Trait methods: N / M
  impure impl methods are trait-bound (X%)`, N and M the trait-bound and all
  impure impl methods. It counted N and M over every impl method, pure ones
  included, so the fraction and its percentage disagreed -- this crate's own
  report read `12 / 134 impl methods are trait-bound (22.9%)`, and now reads
  `8 / 35 impure impl methods are trait-bound (22.9%)`. Where there is no
  impure impl method the line reads `N/A (no impure impl methods)`, and a
  module's `traits:` column reads `N/A`, as both did only where there was no
  impl method at all; the ratio is then vacuous, 1.0 in the score. Scores do
  not change.
- `Hidden deps: avg` prints the mean number of hidden dependencies per
  function. It printed a total, `total_functions - avg_contribution *
  total_functions` -- the contribution every function fell short of 1.0 by,
  summed -- which grew with the size of the crate and counted impurity and
  missing seams as well as hidden dependencies: this crate's own report read
  `avg 47.69`, and now reads `avg 0.58`. `docs/FORMULA.md` defines the figure,
  `total_hidden_deps / total_functions`, `0.0` without functions, beside
  `clean_fn_ratio`, the other figure the summary prints without weighing it in
  the score. Scores do not change.
- `--threshold N` prints the report, its offenders the modules below N. The
  run worked the offenders out against N and then printed nothing at all,
  only exiting non-zero below it, so a failing run never said which score
  failed or where; a run without `--threshold` printed its offenders against
  50 all along. The report is the one the run would print without
  `--threshold`, text or `--json`, and the exit code is unchanged. A script
  that ran `--threshold` for its silence now gets the report on stdout.
- The README's samples are the tool's output. The verbose header read
  `grip 0.9.1 -- my-crate — verbose` where the tool prints `grip {version} —
  {target} — verbose`, and the per-function lines were laid out as the tool
  never lays them out; the self-analysis sample carried the two figures fixed
  above, `20 / 121 impl methods are trait-bound (34.9%)` and `avg 54.32`. Both
  samples are now copied from runs of this release: over `core/`, and
  `--verbose` over a crate of one file.

### Changed
- `OverallStats` and `ModuleStats` gain `inherent_impure` and
  `local_trait_impure`, the counts `trait_ratio` is the ratio of, filled by
  `App` and `DefaultScorer::module_stats` from `ItemCounts`. The JSON document
  is unchanged.
- `ItemCounts` counts the hidden dependencies of the functions it records:
  `record_function` takes the function's hidden-dependency count as a third
  argument, summed into `total_hidden_deps` (with `with_total_hidden_deps`) and
  merged like every other count. `Scores`, `OverallStats` and `ModuleStats`
  gain `avg_hidden_deps`. The JSON document is unchanged.

### Changed (development)
- sentinel4rust's mutation round over `core` at `dc57c97` is answered: the
  survivors in `analysis/`, `detection/`, `reporting/` and `invocation/` are
  killed by tests, each seen failing under its mutant; the ones that pointed
  at defects are the Fixed entries above. `has_test_attr` matching `test`
  anywhere in a `cfg` is deferred by the owner as one check shared by five
  tools, recorded in `docs/OPEN_POINTS.md`.
- Every commit message carries `core`'s grip and braintax and their ratio,
  scored as the commit stages it: `.githooks/commit-msg` runs `cargo xtask
  grip-braintax`, enabled once a clone by `just hooks`.
- Stage 1 starts with `just sync`, `cargo update` in the lock file only, what
  it moves committed on its own; anyhow moves to 1.0.104, past
  RUSTSEC-2026-0190.
- Stage 2 gains a last gate, `cargo deny`, against the `deny.toml` every
  *4rust repository shares: advisories, licences MIT, Apache-2.0 and
  Unicode-3.0, crates.io as the only source.
- `scores_tests` goes, its one test comparing two `Scores` literals; its check,
  that the pure and public ratios are not swapped, moves to `DefaultScorer`'s
  tests.

## [0.10.0] - 2026-10-27

The tool's command line and output are unchanged -- its stdout, stderr and exit
codes are compared byte for byte against 0.9.1 -- but it no longer writes
`.grip_cache/` into the directory it analyses (see Removed). The repository
splits into a technology-free core and a cli crate
(`docs/history/[IMPLEMENTED] CORE_CLI_SPLIT.md`), which changes how the library
is packaged and much of its API.

### Changed (packages)
- `cargo-grip4rust` is now the command-line crate (`cli/`): the
  `cargo-grip4rust` binary and a library, `grip_cli`. The analysis library
  `grip` is published by a new package, `grip4rust-core` (`core/`); a dependent
  replaces `cargo-grip4rust` with `grip4rust-core`, and paths under `grip::`
  stay for what remains there. Both crates share the workspace's version.
- `invocation::args::Args` moves to `grip_cli::invocation::args::Args` and
  gains `config()`; `invocation::entry_point::EntryPoint` moves to
  `grip_cli::invocation::entry_point::EntryPoint`, unchanged.
- `Config::from_args` is gone: `Args::config()` builds the `Config`, which
  keeps its `pub` fields and is otherwise built by literal.
- `traits::walk::Walk::rust_files()` returns `Result<Vec<SourceFile>,
  WalkFailure>` -- the new `analysis::source_file::SourceFile { path,
  relative, source }` and `analysis::walk_failure::WalkFailure { path, cause }`
  -- instead of `anyhow::Result<Vec<(PathBuf, String)>>`.
  `analysis::fs_walk::FsWalk` moves to `grip_cli::system::fs_walk::FsWalk`.
  `StructRegistry::build` and `MethodPurityRegistry::build` take
  `&[SourceFile]`; `Collector::collect` takes the path as `&str`.
- `Config.path` is the analysed root as text and `Config` gains `target`, the
  name the report gives it; `EntryPoint::compose` takes `&Args`.
- `ItemCounts` no longer implements `Serialize` or `Deserialize`.
- `traits::reporter::Reporter { render, write }` is
  `traits::report_renderer::ReportRenderer`, which only renders:
  `render(&self, &GripReport) -> Result<String, RenderFailure>`, with the new
  `reporting::render_failure::RenderFailure`.
  `reporting::stdout_reporter::StdoutReporter::new(json, verbose)` is
  `reporting::text_report_renderer::TextReportRenderer::new(verbose)`, the text
  report only; the JSON report is
  `grip_cli::system::json_report_renderer::JsonReportRenderer`.
- `App::new` takes a `Box<dyn ReportRenderer>`, and `App::run` returns the new
  `invocation::run_outcome::RunOutcome { output, below_threshold }` instead of
  an `ExitCode`; writing the output and the exit code are `EntryPoint`'s, whose
  new `finish` does both.
- `Config` loses `json` and `verbose`: `EntryPoint::compose` reads them from
  `Args` to choose the renderer.
- `FunctionInfo`, `GripReport`, `ModuleStats`, `OverallStats` and `Offender`
  no longer implement `Serialize` or `Deserialize`; the JSON document keeps its
  shape, written down in cli.
- `grip` is `#![no_std]` (with `alloc`) and depends on `libm`, `quote` and
  `syn` only -- no anyhow. `App::run` fails with the new
  `invocation::run_failure::RunFailure` instead of `anyhow::Error`. The maps
  `StructRegistry::concrete_fields_of` returns and
  `HiddenDepFinder::set_concrete_fields` and `TransitiveValueTypeResolver::new`
  take are `BTreeMap`s instead of `HashMap`s. Scores round with `libm::round`,
  which agrees with the standard library's to the bit.

### Changed (development)
- Stage 2 gains a first gate, "Technology-free core": `grip4rust-core`'s
  manifest may name only `libm`, `quote` and `syn` in any section, its crate
  root must carry `#![no_std]` and `#![forbid(unsafe_code)]`, and no file under
  `core/src` or `core/tests` may reach `std::{env,fs,io,net,os,process}`, the
  printing macros or the file-system methods. dry4rust runs once from the root
  over both published crates; the measuring gates cover both.

### Removed
- The on-disk cache. A run no longer reads `.grip_cache/cache.json` in the
  analysed directory, nor writes it there: the cache never served a hit -- the
  run parsed every file every time and only asked the cache whether to store
  it -- so nothing it held ever changed a result. `invocation::cache::Cache`
  goes with it, and so do the port it implemented,
  `traits::cache_store::CacheStore`, and its always-miss stand-in,
  `invocation::no_op_cache_store::NoOpCacheStore`: `App::new` takes the walk,
  the scorer, the renderer and the `Config`, without a cache.

The command line, output and exit codes are unchanged. The library is not:
four `pub` free functions became associated functions, for stern4rust 0.17.0's
new `owned-functions` rule -- a file with a subject holds no free function --
`Scorer::score_counts` returns a struct where it returned a tuple, `App` is
built from parts composed outside it, and five types with behaviour keep their
fields private behind getters.

### Changed
- `analysis::struct_registry`'s `field_type_head`, `self_ty_name` and
  `is_trait_object_type` are associated functions of `StructRegistry`;
  `HiddenDepFinder` and `IoCallFinder` own their private helpers.
- `App::new(config)`, which built its own parts, is gone: `App::with_deps` is
  renamed `App::new` and is the only constructor, taking every dependency, for
  stern4rust's coming `injected-dependencies` rule -- a field declared as a
  trait holds only what the caller passed in. The concrete parts are built by
  the new composition root `invocation::entry_point::EntryPoint` (`compose`,
  `run`, `run_from_args`); `invocation::app::run_from_args` is
  `EntryPoint::run_from_args`, and `main.rs` calls `EntryPoint::run`.
- The free `invocation::app::run` is gone: `main.rs` hands the process's
  arguments to `EntryPoint::run`, which strips the cargo subcommand.
  `Args::parse_cargo`, which only `run` used, goes with it.
- `ItemCounts`, `HiddenDepFinder`, `IoCallFinder`, `UnsafeFinder` and `Args`
  keep their fields private behind getters: they have behaviour, and
  stern4rust's coming `records-and-objects` rule asks an object to hide its
  fields. Every field that was `pub` is read through a getter named after it --
  `ItemCounts`' ten, `HiddenDepFinder`'s `count`, `weight` and `labels`, the
  two finders' `found`, and `Args`' `path`, `json`, `threshold` and `verbose`.
  An `ItemCounts` is built from `ItemCounts::default()` by a `with_<field>`
  step per field, and records a function and an item itself,
  `record_function` and `record_item` beside `record_impl_method`.
- All twenty-four stern4rust rules apply to every workspace member.
- `Scorer::score_counts` returns a `reporting::scores::Scores` instead of
  `(Option<u32>, f64, f64, f64, f64, f64)`, whose five ratios only their
  position told apart; stern4rust's coming `distinct-tuple-elements` rule asks
  for the names. The fields are named as in `OverallStats` and `ModuleStats`.
- `StructRegistry::self_ty_name` and `is_trait_object_type` are `pub`, with tests
  of their own, where they were `pub(crate)`: `collector.rs` and
  `method_purity_registry.rs` call them, and stern4rust's coming
  `public-or-private` rule asks that a method be `pub` or private.

## [0.9.1] — 2026-10-10

Patch rather than minor: no public item of the `grip` library changed its
signature or went away. Three public types were added --
`TransitiveValueTypeResolver`, `TypePathSegments` and `InlineModule` -- and
additions do not break a caller. The tool itself is unchanged: same CLI, same
output, same exit codes. That was checked rather than assumed, by running
release binaries built before and after over fifteen source trees in five
output modes and diffing the results, which were byte-identical. The
self-analysis score holds at 61; the surface it counts grew to 40 items from
37, the three new types.

Everything else is how this repository is held to the family's rules.

### Added
- A dry4rust gate, second in stage 2 behind the house rules. It runs
  `cargo dry4rust` over `core/src` at a floor of 25 AST nodes, with zero
  ceilings, against `dry4rust-baseline.json`, so it fails on duplication a
  change adds rather than on what was already there. It found three exact
  groups and nothing near; all three were shared (see Changed), so the
  baseline is recorded empty. `DryGate` is built against `CommandRunner` like
  the other gates and has eight tests of its own. CI installs
  `cargo-dry4rust` beside the other stage 2 tools.
- `validation/src/`: the harness the eight end-to-end suites share
  (`FixtureAnalysis`, `CaptureReporter`), which every one of them used to carry
  a copy of, and one `<fixture>_analysis.rs` per scenario naming the fixture
  tree it analyses. Four tests cover the harness itself.

### Changed
- All twenty-two stern4rust rules (0.14) apply to every workspace member,
  `validation` included, with nothing skipped, selected, excluded or
  unconfigured, and no baseline. `validation` had skipped `paired-test-file`
  because it had no `src/`; each of its test files now pairs with the scenario
  file in `src/` it exercises. No test was removed and no assertion changed.
- The stern4rust gate scans `validation` as well as `cargo-grip4rust` and
  `xtask`, so it checks what a hand-run of `cargo stern4rust` checks.
- `StructRegistry::is_transitive_value_type` resolves through
  `TransitiveValueTypeResolver`, which owns the set of types being visited
  instead of having it passed in as `&mut HashSet` -- stern4rust 0.14's
  `returned-mutations`. Each call starts from an empty set, as before.
- The three duplicate groups are shared: `field_type_head` and
  `self_ty_name` delegate to `TypePathSegments` (last and first path segment),
  the two inline-module walks read `InlineModule::items`, and `Collector`
  counts structs, traits and enums through one method.

### Fixed
- Nine `imported-paths` offences in `validation/tests/`, each returning
  `serde_json::Value` by path. A bare `cargo stern4rust` reported them; stage 2
  could not, because its gate did not scan `validation`.

## [0.9.0] — 2026-08-24

Minor rather than patch on two counts: `UnsafeFinder` becomes public API, and
the published tarball no longer carries the fixture trees. Nothing about
scoring changed, so no crate's score moves — but this crate's own does, from
59 to 61, because its public surface grew to 37 items from 34.

The rest is how the gates are run. They were two PowerShell scripts, which
meant a contributor on Linux or macOS could not run the gates their change was
required to pass.

### Added
- `xtask/`, a real crate replacing the stage 2 PowerShell script. Each of the
  five gates is a `Gate` implementation constructed against a `CommandRunner`
  trait, so the argument lists and failure messages are covered by 82
  integration tests rather than being unobservable shell.
- `UnsafeFinder` is public API, with the mirrored test file it never had.
  It is the visitor behind the `unsafe` term in `FunctionPurity`, and it was
  `pub(crate)`, so no integration test could reach it -- which is why the
  mirror was missing rather than merely overdue. Six tests, the sharpest being
  that an `unsafe fn` is **not** an unsafe block: `visit_expr_unsafe` fires on
  the expression, so a function merely declared unsafe must not register. A
  rewrite that reached for the keyword instead of the AST node would pass every
  other test and fail that one.
- Grip self-analysis as a first-class stage 2 gate, between the house rules and
  CRAP. It builds `cargo-grip4rust` from the working tree, points it at `core/`
  and fails below a floor of 59 -- a floor, not a ceiling, unlike every other
  threshold in stage 2.
- `.github/workflows/ci.yml`: both stages on Ubuntu, Windows and macOS, for
  every pull request and every push to `main`. CI runs `just stage1` /
  `just stage2` -- the same two commands a developer runs -- so there is no
  second definition of the gates to drift out of step.

### Changed
- Gates run through `just stage1` / `just stage2` on all three platforms.
- Stage 1 now lints test targets too (`cargo clippy --workspace --all-targets`),
  which the PowerShell script never did. That surfaced five pre-existing
  offences in `core/tests/` and `validation/tests/`, all fixed.
- CI checks formatting instead of applying it (`cargo fmt --check` when `CI` is
  set), so drift fails the build rather than being silently rewritten where
  nobody is there to review it. A local `just stage1` still formats in place.
- Restructured to a workspace: `core/` is the published package and the eight
  fixture trees moved to a sibling `fixture/`, out of the package entirely.
  Package name and lib name are unchanged (`cargo-grip4rust`, `grip`) and
  `cargo package` still verifies. The eight `analysis_tests.rs` moved with them
  into `core/tests/`, where they belong -- they use `grip::app::App` and are
  this crate's tests, not the fixtures'.

  Fixture source is no longer in the published tarball, which is the deliberate
  trade: a fixture is either inside the package or outside it, and inside was
  what made convention linters judge input data as though this repository had
  written it.
- Test files across `core/tests/` reordered to the house standard: imports in
  one sorted group, then constants, helpers and tests, each alphabetical, with
  spacing normalised. Four section-banner comments in
  `hidden_dep_finder_tests.rs` were removed -- alphabetical ordering had already
  scattered the tests they headed, leaving each banner sitting above something
  it did not describe.

### Removed
- `scripts/run_stage_1.ps1` and `scripts/run_stage_2.ps1`. A Windows-only gate
  is not a gate contributors on Linux or macOS can run.

### Fixed
- `twin4rust` had been reporting `src/unsafe_finder.rs -> tests/unsafe_finder_tests.rs`
  as a gap since `ae4b93c`, so stage 2 was red on `main`. It is green again.

## [0.8.0] — 2026-08-17

Two scoring defects, both surfaced by the first tests these files ever had.
Minor rather than patch: `IoCallFinder` becomes public API, and crates using
`print!` or a bare `write!` statement will see their scores move.

### Fixed

- `print!` and `eprint!` are scored at 0.2 like `println!`/`eprintln!`, instead
  of falling through to the 0.6 unknown-dependency weight. `dep_weight` matched
  on the prefixes `print!` and `eprint!` — with a `!` — but labels come from
  `path_label`, which joins macro **path segments** and so yields the bare name
  `print`. Both arms were unreachable and every `print!` was scored as if it
  were an unrecognised reach-out. `docs/FORMULA.md` documented the intended 0.2
  all along; the code never implemented it.
- `IoCallFinder` detects `write!`/`writeln!` in statement position. It only
  overrode `visit_expr`, and a macro used as a statement is a `Stmt::Macro`
  that the default visitor never routes through `visit_expr`. A bare
  `write!(w, "x");` discarding its `Result` went unseen, while the same call
  written `write!(w, "x")?` was caught, because the `?` makes it an expression.
  `HiddenDepFinder` already reached print macros via `visit_stmt`; this brings
  `IoCallFinder` into line, and both macro paths now share one predicate so
  they cannot drift apart again.

Neither defect changes this crate's own score: its sources contain no `print!`
or `eprint!` calls and no bare `write!` statements. Self-analysis stays at 59.

### Added

- Mirrored test files for `hidden_dep_finder`, `io_call_finder` and
  `no_op_cache_store`, the three sources that had none. 24 tests covering the
  whole weight ladder and its ordering, all ten I/O method names, all seven
  flagged path roots, macros in both statement and expression position, and the
  concrete-field purity paths. Both defects above were found by these tests.
- `Invoke-Grip4RustSelfGate` in `scripts/run_stage_2.ps1` — stage 2 now holds
  `grip` to its own score, with a floor of 59 that ratchets upward. Previously
  the self-analysis step ran `cargo run -- --json | Out-Null`, which discarded
  the report and so caught only an outright panic; the score could have fallen
  to zero without turning the gate red. This is the same defect, in the same
  file, as the one fixed for the CRAP gate in 0.7.0. The gate reads
  `overall.grip_score` from the JSON rather than passing `--threshold`, because
  `App::handle_output` returns before the reporter runs, so a `--threshold`
  failure exits non-zero having printed no score to explain itself.
- `Invoke-Twin4RustGate` in `scripts/run_stage_2.ps1` — the mirrored-test rule
  is now enforced here, as it already was in `crap4rust`, `slotgate` and both
  `etheram` protocol repos. Requires `cargo-twin4rust` 0.2.0 or later; 0.1.0
  reports two false gaps on this crate's const-only files.

### Changed

- `IoCallFinder` is `pub` rather than `pub(crate)`, so it is reachable from the
  integration tests this crate requires, with a `Default` impl alongside `new`.
- `OPEN_POINTS.md` and `ROADMAP.md` moved to `docs/`, alongside the other
  long-form documentation.

## [0.7.0] — 2026-07-26

### Fixed
- `has_mut_param` treated `mut self` (by-value, locally-mutable, no observable
  side effect — the standard consuming-builder idiom) identically to `&mut self`
  (a real mutable reference), because `syn::Receiver::mutability` is set for
  both. A method like `fn with_x(mut self, x: T) -> Self` was misclassified
  impure purely from the `mut` keyword. Now checks `reference.is_some() &&
  mutability.is_some()`, matching what `docs/FORMULA.md` already documented as
  the intended rule. Found via empirical analysis of Faction's commit history —
  verified against the actual flagged source before fixing, not assumed.

- `handle_method_call_expr` flagged `self.concrete_field.method(...)` as a hidden
  dependency whenever `concrete_field` wasn't behind `Box`/`Arc`/`&dyn Trait`,
  regardless of what `method` actually was — so `self.plain_vec.clone()`/`.get(i)`/
  `.len()` cost exactly as much as `self.db.query(...)`. This was the single most
  common driver of false-positive hidden-dep flags found in the same analysis
  (roughly half of the persisting ratio drops after the two fixes above).
  `Collector::visit_struct` now records each concrete field's type head alongside
  its name, and `handle_method_call_expr` exempts calls where the field's type is
  a known value-type constructor (`Vec`, `HashMap`, `HashSet`, `BTreeMap`,
  `BTreeSet`, `VecDeque`, `String`, `Option`, `Cell`, `RefCell`) *and* the method
  is a known-pure value-type method (`clone`, `len`, `get`, `is_empty`, `contains`,
  `iter`). A project's own data-only wrapper structs were intentionally still
  flagged at this point — see the next entry.

- A project's *own* data-only wrapper structs (a `Members`-style type wrapping
  a `Vec` internally, possibly nested) are now also exempted, but only for
  `.clone()`. New `StructRegistry` (`src/struct_registry.rs`) does a
  project-wide, struct-only AST pass ahead of the normal per-file
  `Collector::collect` pass — something the tool had never done before, since
  every prior pass scored one file in isolation — and
  `is_transitive_value_type` recursively proves a type is plain data: every
  field must resolve down to a known std value type, with a cycle guard for
  mutually-recursive structs. `Collector::collect` and `HiddenDepFinder::new`
  now take the registry through their constructors. Deliberately scoped to
  `clone` only: proving a type's *fields* are plain data does not prove its
  *methods* are pure — a `DiskCache { path: String }` clears the field-shape
  check but `DiskCache::get()` can still hit disk, so `get`/`len`/`is_empty`/
  `contains`/`iter` stay std-types-only. See `OPEN_POINTS.md` for what's still
  open.

- `len`/`get`/`is_empty`/`contains`/`iter` on a project's own custom types are
  now also exempted, when provably safe. New `MethodPurityRegistry`
  (`src/method_purity_registry.rs`) does a project-wide pass over every
  inherent (non-trait) `&self` method, re-running the same signature-purity
  and hidden-dep checks `Collector` already uses for scoring, and records
  which `(type, method)` pairs come back pure with zero hidden deps.
  `HiddenDepFinder` now consults it for any non-`clone` value method on a
  type that isn't a known std type. This is deliberately narrower than full
  resolution: only inherent methods are considered (a method reached through
  a local trait impl is still flagged), and the registry build is a single
  non-recursive pass, so a custom accessor whose own body calls *another*
  custom accessor won't have that inner call trusted yet. Both are documented
  scope calls, not oversights — see `OPEN_POINTS.md`.
  Extracted `FunctionPurity` (`src/function_purity.rs`) out of `Collector` so
  the signature/unsafe/io-call purity checks aren't duplicated between
  `Collector` and the new registry; `Collector`'s own behavior is unchanged.

### Added
- Six tests added before the previous fix, verified red against the unfixed
  code with a clean build: `Vec::get`/`Vec::clone` now correctly pure; a
  second collection type (`HashMap::len`) confirmed to work, not just `Vec`;
  `Vec::push` (not on the pure-methods list) still correctly flagged, proving
  the fix isn't a blanket exemption; and a custom type's own `.get()` method —
  the riskiest name to get wrong — still correctly flagged, since nothing
  distinguishes it from `Vec::get()` without type resolution.
- `tests/struct_registry_tests.rs` (8 tests) for the new registry's recursive
  resolution directly: known std types, an unknown type, a plain wrapper, a
  wrapper of a wrapper, a struct with one non-value field (must poison the
  whole struct), a mutual cycle (must terminate, not overflow the stack), and
  cross-source resolution (the registry must see a struct defined in a
  different source entry than the one being queried — the entire reason it
  exists as a project-wide pass rather than living inside `Collector`).
- Two new `collector_tests.rs` cases proving the registry is actually wired
  in end to end: `self.members.clone()` clears when the registry resolves
  `Members` as transitively a value type, and `self.cache.get(...)` stays
  flagged even when the registry resolves `DiskCache` — the regression guard
  for the clone-only scoping decision above.
- `tests/method_purity_registry_tests.rs` (7 tests) for the new registry
  directly: a genuinely pure delegating accessor registers; a body that
  actually performs I/O does not, regardless of name; a `&mut self` method
  does not; a method reached only through a local trait impl does not
  (inherent-only scope); an unknown type/method pair does not; a struct
  declared in one source with its impl in another still resolves (the reason
  this is a project-wide pass and not something `Collector` could do alone);
  and a pure-signature method whose body calls an unresolved third-party
  constructor does not register, proving the zero-hidden-deps check is real
  and not just a signature check in disguise.
- Rewrote the existing `collector_tests.rs` DiskCache regression case so its
  `get()` body actually performs I/O — previously it was pure by accident
  (`key.to_string()`, never touching `self.path`), so under the new
  body-verifying logic it would have wrongly cleared. Same assertion value
  (`hidden_deps == 1`), now testing the real remaining boundary (a method
  that's actually impure) instead of a coincidence of the old fixture.
  Added a matching positive/negative pair for the new logic itself: a custom
  wrapper's genuinely pure `len()` clears when called from another struct;
  the same shape with an impure `len()` body stays flagged.
- `tests/function_purity_tests.rs` (14 tests) — `FunctionPurity` had no
  dedicated test file despite carrying real recursive logic, an
  inconsistency with `struct_registry_tests.rs`/`method_purity_registry_tests.rs`
  from the same round of work. All pass unchanged against the existing,
  already-shipped logic; this is a coverage backfill, not a behavior change.

### Changed
- **Breaking (library surface only, not the CLI):** `Collector::collect`
  and `HiddenDepFinder::new` each gained two new required parameters,
  `&StructRegistry` and `&MethodPurityRegistry`. Both types implement
  `Default`, so `&StructRegistry::default()`/`&MethodPurityRegistry::default()`
  reproduce the exact pre-0.7.0 behavior for any caller that doesn't want
  project-wide resolution. CLI flags, human/JSON output shape, and
  `grip_score`/`grip_absolute_total` semantics are all unchanged.
- All of `src/` and `tests/` swept for inline fully-qualified paths
  (`grip::`, `crate::`, `syn::`, plus `tempfile::`/`anyhow::` call sites)
  in favor of `use` imports, per this repo's own "no fully qualified
  paths" coding standard. Deliberately left `serde_json::to_string`/
  `from_str`/`Value` qualified everywhere — importing those bare would
  shadow `ToString::to_string`/`FromStr::from_str`, a real collision
  hazard, not a style nit. Zero behavior change; verified by identical
  test counts and gate results at every step.

## [0.6.0] — 2026-07-25

### Added
- `docs/ADRs/` (index, `ADR-AstOnlyNoTypeResolution.md`,
  `ADR-DynDispatchAppOverGenerics.md`), `docs/ARCHITECTURE.md`, and
  `docs/FORMULA.md` — the authoritative formula and architecture
  reference, verified line-by-line against `src/` rather than
  transcribed from memory.
- `OverallSummaryRenderer`, `OffendersRenderer`, `VerboseFunctionsRenderer`
  — three structs extracted from `StdoutReporter::render_human`, each
  owning one report section and independently testable.
- Direct test coverage for the `--verbose` output path, previously
  reachable only end-to-end through `StdoutReporter` and never actually
  exercised by any test.
- `Invoke-Crap4RustGate` in `scripts/run_stage_2.ps1` — stage 2 now
  actually enforces CRAP score 0, matching the hard rule already stated
  in `CLAUDE.md`/`ROADMAP.md`. Previously it only ran the binary once
  and discarded the output, so the rule was asserted but never checked.

### Changed
- `README.md`: formula section trimmed to the headline equation plus a
  link to `docs/FORMULA.md`; the duplicate "Roadmap" section (already
  diverged from `ROADMAP.md`) removed in favor of a Documentation nav
  table; the stale "Output" example (missing the `Absolute grip total`
  line) replaced with real captured output.
- `ROADMAP.md` reconciled with shipped reality: removed the unbuilt
  "Testability Index" (old Phase 3) and "git history / QI trend / cost
  projection" (old Phase 4) phases, neither of which this repo has any
  current plan to build. The two versions that actually shipped in
  their place — v0.4.0 (weighted hidden dependencies) and v0.5.0
  (per-function absolute scores, the `CacheStore` seam, dyn dispatch) —
  were never recorded as roadmap phases before now.
- `docs/FORMULA.md`: the `grip / braintax` testability-index ratio,
  previously flagged as an open question, is now decided —
  `TI = grip_absolute_total / total_braintax` (raw sums, not the
  normalized `grip_score`/`braintax_normalized`). Still not implemented
  by any released code.
- `StdoutReporter::render_human`, `HiddenDepFinder::visit_expr`,
  `Collector::visit_impl`, and `IoCallFinder::visit_expr` decomposed
  into smaller, single-purpose methods — all four were CRAP violations
  (up to 42.9 against a threshold of 15) invisible until the stage 2
  gate above was fixed to actually check. All behavior-preserving,
  verified by the full pre-existing test suite passing unchanged
  throughout.
- The overall-summary trait-methods line's three-branch conditional
  collapsed to two: the `total_impl > 0 && trait_ratio == 0.0` branch
  produced output byte-identical to the general case, so it was
  incidental complexity rather than a real distinction.

## [0.5.0] — 2026-07-25

### Added
- Per-function `grip_absolute: f64` and `grip_normalized: u32` on `FunctionInfo` —
  every function reports its own contribution as both a raw value and a 0–100
  normalized score, not just the repo-level `grip_score`.
- `grip_absolute_total: f64` on `OverallStats` and `ModuleStats` — summed
  absolute contribution across all functions, so a repo's grip index can
  always be computed even where `grip_score` alone would need a non-empty
  function set.
- `CacheStore` trait (`traits/cache_store.rs`) — `Cache`'s `get`/`set`/`flush`
  is now a swappable seam; `NoOpCacheStore` is a real always-miss fake used
  by fixture tests.
- `data_only` fixture — zero-function module regression coverage.
- `contribution_schedule_tests.rs`, `offender_tests.rs`, `function_info_tests.rs`
  — closed three source files that had no dedicated test file.
- "Absolute grip total" line in human-readable stdout output.

### Changed
- **Breaking:** `App<W: Walk, S: Scorer, R: Reporter, C: CacheStore>` is now
  a non-generic `App` holding `Box<dyn Walk>` / `Box<dyn Scorer>` /
  `Box<dyn Reporter>` / `Box<dyn CacheStore>` fields. `with_deps()` takes
  those boxes directly instead of `impl Trait`. `App::reporter()` and
  `#[derive(Debug)]` removed — both were only reachable through the now-erased
  generics.
- `Cache` rewritten with interior mutability (`RefCell`/`Cell`) so every
  `CacheStore` method takes `&self`, matching how `Reporter::write` already
  does stateful I/O.
- `contribution_schedule::contribution()` is now a `ContributionSchedule`
  struct method instead of a free function.
- `grip_score` is `Option<u32>` — `None` for zero-function modules instead
  of a misleading deterministic 20.
- `trait_ratio`'s zero-impure guard now returns `1.0` (vacuously satisfied)
  instead of `0.0`.
- Internal `crate::` fully-qualified paths replaced with `use` imports
  throughout.
- Removed dead `ItemCounts` fields (`public_functions`, `pubcrate_functions`,
  `public_structs`, `public_traits`, `public_enums`) — collected but never
  consumed downstream.
- Removed unreachable `.max(0.0)` in `contribution_schedule.rs`.

### Fixed
- CLI `--version` was hardcoded instead of reading `CARGO_PKG_VERSION`.
- `#[cfg(test)]` structs/traits/enums/impls outside a `mod tests {}` block
  were counted as production code.
- `fs_walk.rs` excluded `/target/`, `tests/`, `examples/`, `benches/` via
  unanchored substring match, false-positiving on paths like
  `src/target/mod.rs`; now anchored to path components.
- 6 fixture crates (`trait_check`, `dep_clean`, `dep_mixed`, `dep_monolith`,
  `dep_injected`, `data_only`) carried a stray `Cargo.toml` that made
  `cargo package` treat them as nested packages and silently drop their
  `[[test]]` targets from the published crate's verification build.

## [0.4.0] — 2026-05-17

### Added
- Weighted hidden dependency contributions: each dep has a weight (0.2–0.6)
  instead of binary count. `dep_weight >= 1.0` → zero contribution.
- Dependency labels in `--verbose` output: shows each hidden dep source
  (e.g. `[Database::new, println]`) alongside per-function detail.
- Continuous contribution formula: `contr = base × (1.0 − dep_weight)`
  — smooth gradient instead of binary 0/1 dep tiers.
- `dep_injected` fixture: gold standard with all deps behind `Box<dyn Trait>`.
- Cross-fixture comparison test: verifies injected (≥70) ≫ monolith (<50).

### Changed
- `contribution_schedule::contribution()` takes `dep_weight: f64` not
  `hidden_deps: usize`. Same call signature, different semantics.
- `FunctionInfo` has `dep_weight: f64` and `hidden_dep_labels: Vec<String>`.
- Verbose output shows labels in `[brackets]` after contribution.

## [0.3.0] — 2026-05-17

### Added
- Phase 2: Hidden dependency detection
- `HiddenDepFinder` — scans function bodies for time, randomness, filesystem,
  environment, process, output, and network hidden dependencies
- 8-case contribution matrix: `contribution_schedule::contribution(pure, seam, deps)`
  maps every function to a 0.0–1.0 contribution value
- Per-function `hidden_deps: usize` and `has_trait_seam: bool` in JSON output
- `avg_contribution` and `clean_fn_ratio` in ModuleStats and OverallStats
- Updated grip formula: `(pure * 0.30 + public * 0.20 + trait * 0.25 + avg_contribution * 0.25) * 100`
- `--verbose` flag with per-function detail table (hidden deps, seam status, contribution)
- Four fixture crates: `dep_clean` (all clean), `dep_mixed` (all 8 cases),
  `dep_monolith` (5 case-8 functions), `dep_injected` (trait-injected, zero hidden deps)

### Changed
- `FunctionInfo` now tracks `hidden_deps` and `has_trait_seam`
- `StdoutReporter::new()` takes `(json, verbose)` instead of `(json)`
- `Config.verbose` and `Args.verbose` added
- `Scorer::score_counts` returns 6-tuple (added `avg_contribution`, `clean_fn_ratio`)
- Impl methods now include FunctionInfo entries in report
- `ItemCounts` tracks `total_contribution: f64` for per-function contribution aggregation

### Fixed
- `pure_functions` counter was not incremented for impl block methods
- Foreign trait impls no longer fall through to inherent counting
- HiddenDepFinder handles multi-segment paths (`std::env::var`, `std::process::exit`)

## [0.2.0] — 2026-05-17

### Added
- Phase 1: Trait boundary ratio metric
- Method-level collection: `inherent_methods`, `local_trait_methods`, `trait_ratio`
  in `ItemCounts`, `ModuleStats`, `OverallStats`
- `IoCallFinder` — scans method bodies for I/O calls (TcpStream::connect,
  fs::write, writeln!, etc.) to detect impure methods lacking `&mut self`
- Known foreign trait exclusion list — `Display`, `Clone`, `Debug`, `Serialize`
  and 40+ other std/crate traits excluded from counting
- `#[test]` attribute skipping in both inherent and trait impl methods
- N/A display for modules with zero impl methods (clarifies vs 0.0%)
- `trait_check` fixture with 6 integration tests covering pure-inherent,
  impure-inherent, well-seamed, foreign-only, and mixed modules

### Changed
- Grip formula: `(pure_ratio * 0.6 + public_ratio * 0.4) * 100` →
  `(pure_ratio * 0.4 + public_ratio * 0.3 + trait_ratio * 0.3) * 100`
- `Scorer::score_counts` returns `(u32, f64, f64, f64)` — includes trait_ratio
- Human-readable output adds `Trait methods:` line and `traits:` column
- ModuleStats and OverallStats serialization includes new trait fields

### Fixed
- `has_mut_param` now detects `&mut self` receiver (was only checking typed
  parameters)
- Foreign trait detection covers multi-segment paths like `serde::Serialize`
  via last-segment check against known list
- Pure-function heuristic expanded with I/O call detection

## [0.1.4] - 2026-05-08

### Added
- Per-function tracking: `FunctionInfo` struct with `name`, `file`, `is_pure`, `is_public`
- `Collector::collect` returns `(ItemCounts, Vec<FunctionInfo>)` — per-function data alongside aggregates
- `GripReport.functions` field — all functions with file paths in JSON output
- `type CollectedFiles` alias for cleaner return types
- Private functions visible in JSON output (`is_public` field on each function entry)

### Changed
- Grip score simplified to `grip = pure_ratio × 100` (no public_ratio weighting)

---

## [0.1.3] — 2026-05-08

### Added
- `FunctionInfo` first version with per-function tracking
- Grip score formula refined

---

## [0.1.2] — 2026-05-08

### Added
- `Walk`, `Scorer`, `Reporter` traits in `src/traits/` — protocol dependency seams
- `FsWalk`, `DefaultScorer`, `StdoutReporter` concrete implementations behind traits
- `App::with_deps()` constructor for dependency injection (testing, alternate impls)
- Incremental file cache in `.grip_cache/cache.json` — re-parses only changed files
- `Cache` struct with mtime+size-based cache keys
- `cache_tests.rs` — hit and miss coverage

### Changed
- `visit_item` decomposed: 50-line match → 7-line dispatcher dispatching to `visit_fn`,
  `visit_struct`, `visit_trait`, `visit_enum`, `visit_mod`
- `App::run` decomposed: `collect_files`, `compute_report`, `handle_output` extracted
- `ItemCounts` derives `Serialize`, `Deserialize` for cache serialization

---

## [0.1.1] — 2026-05-08

### Added
- Phase 0: public surface + pure function ratio analysis
- CLI: `cargo grip [PATH]`, `--json`, `--threshold N`
- `#[cfg(test)]` and `#[cfg_attr(..., test)]` detection — test code excluded from analysis
- Purity heuristic: no `&mut` params, non-`()` return, no `unsafe` blocks
- JSON output with `--json` flag
- 46 integration tests across 13 source files, AAA-compliant
- `scripts/run_stage_1.ps1` and `scripts/run_stage_2.ps1` CI gates
- README with formula, score table, roadmap, and limitations
- ROADMAP with 4-phase plan

### Changed
- Struct consolidation: `Scorer`, `Reporter`, `App` as structs with methods
- `UnsafeFinder` extracted to own file
- Shortened qualifying paths (`args::Args` → `Args`, etc.)
- Crate renamed from `grip` to `cargo-grip`

### Fixed
- `cfg_attr` false positive — now checks `test` in token payload
- AAA blank-line separation across all tests

---

## [0.1.0] — 2026-05-08

### Added
- Initial publish on crates.io as `cargo-grip`
- Hello-world binary with cargo subcommand support
- `Cargo.toml` metadata, MIT license, README placeholder

[0.9.1]: https://github.com/umbgtt10/grip4rust/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/umbgtt10/grip4rust/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/umbgtt10/grip4rust/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/umbgtt10/grip4rust/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/umbgtt10/grip4rust/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/umbgtt10/grip4rust/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/umbgtt10/grip4rust/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/umbgtt10/grip4rust/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/umbgtt10/grip4rust/compare/v0.1.4...v0.2.0
[0.1.3]: https://github.com/umbgtt10/grip4rust/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/umbgtt10/grip4rust/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/umbgtt10/grip4rust/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/umbgtt10/grip4rust/releases/tag/v0.1.0
