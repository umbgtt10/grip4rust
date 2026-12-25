# Architecture

How a `cargo grip4rust` invocation actually flows through the code. This
is a map of what exists today, not a decision record — see `docs/ADRs/`
for the "why" behind the shapes described here, and `docs/FORMULA.md` for
how the scores themselves are computed.

---

## Pipeline

```
cli/src/main.rs -> EntryPoint::run(args) -- strips the repeated cargo subcommand
  -> Args (clap) -> EntryPoint::compose(&args) -- builds the parts, hands them to App::new
    -> App (core)
        walker:   Box<dyn Walk>           -- FsWalk (cli): every .rs file, read
        scorer:   Box<dyn Scorer>         -- DefaultScorer (core)
        renderer: Box<dyn ReportRenderer> -- TextReportRenderer (core) or JsonReportRenderer (cli)
        config:   Config                  -- Args::config(): root, target, threshold
      -> App::run() -> Result<RunOutcome, RunFailure>
          1. collect_files():
             a. the walk returns every file as a SourceFile -- its path, its
                path beneath the root, its text
             b. StructRegistry::build(&files) -- project-wide, struct-only
                pass: which types are transitively plain data?
             c. MethodPurityRegistryBuilder::new().build(&files, &registry) -- second
                project-wide pass, over every inherent impl this time:
                which (type, method) accessors are provably pure?
             d. Collector::collect(source, path, &registry, &method_purity)
                per file, into (ItemCounts, Vec<FunctionInfo>)
          2. compute_report(): scorer aggregates every file's ItemCounts
             into OverallStats + per-module ModuleStats, assembles a
             GripReport
          3. handle_output(): the renderer's text and its line ending, and,
             if --threshold is set, whether the score fell below it
  -> EntryPoint::finish(outcome) -- writes the output, maps the verdict to the exit code
```

Steps (b) and (c) are why `collect_files` reads every file into memory
before scoring any of them, rather than streaming one file at a time: a
field's type, or a method's purity, can only be resolved once every file
in scope has been seen — an object commonly gets its own file (`one object
per file`) while its `impl` block sits in the same file, but nothing
requires that, and the two registries exist specifically to not depend on
it. See `docs/ADRs/ADR-TwoPassProjectWideRegistries.md` for why this is
two lightweight project-wide passes rather than one deeper one, and why
neither pass follows a call chain across type boundaries.

`EntryPoint::compose` (`cli/src/invocation/entry_point.rs`) is the only place
that wires concrete types to trait objects: it builds `FsWalk`,
`DefaultScorer` and the renderer `--json` asks for, and hands them to
`App::new`, `App`'s only constructor, which takes every dependency and builds
none. Everywhere else in the codebase depends on the `traits/` interfaces,
never on those parts directly. See `docs/ADRs/ADR-DynDispatchAppOverGenerics.md` for why these
are `Box<dyn Trait>` fields rather than generic parameters.

## The three injected seams (`traits/`)

| Trait | Concrete impl | Responsibility |
|---|---|---|
| `Walk` | `FsWalk` (cli) | Recursively find `.rs` files under the target path, excluding `build.rs`, `target/`, `.git/`, `tests/`, `examples/`, `benches/` by path component, and read each into a `SourceFile`. |
| `Scorer` | `DefaultScorer` (core) | Turn `ItemCounts` into ratios and a `grip_score`; aggregate per-file counts into per-module and overall stats. |
| `ReportRenderer` | `TextReportRenderer` (core) / `JsonReportRenderer` (cli) | Render a `GripReport` as human-readable text or JSON. |

The traits live in the technology-free `core/` (`grip4rust-core`, `no_std`),
in `core/src/traits/`, beside the records they speak: `GripReport` and
`RenderFailure`, `ModuleStats`, `OverallStats`, `Offender` and `Scores`;
the adapters that touch the disk, serde and stdout live in `cli/`
(`cargo-grip4rust`). Core's own tests use in-memory fakes from
`core/tests/traits/support/`.

Every fixture tree under `fixture/` exercises `App::new()`
with a mix of real and fake implementations of these three traits — that's
the seam the whole test suite is built around.

## Two project-wide pre-passes: `StructRegistry`, `MethodPurityRegistry`

Before any file is scored, two lightweight passes run over every source
file in scope — struct-only and impl-only AST walks, far cheaper than the
full `Collector` visit:

| Registry | Built from | Answers |
|---|---|---|
| `StructRegistry` | every `struct` field's type, recursively | Is `type_name` transitively plain data — every field resolves down to a known std value type (`Vec`, `HashMap`, `String`, …)? |
| `MethodPurityRegistry` | every inherent (non-trait) `&self` method, re-running `FunctionPurity` + `HiddenDepFinder` on each one ahead of time | Is `(type_name, method_name)` a provably pure, zero-hidden-dep accessor? |

Both exist to answer one question `HiddenDepFinder` can't answer from a
single file alone: is `self.field.clone()`/`.len()`/`.get()`/`.is_empty()`/
`.contains()`/`.iter()` on a project's *own* type safe to treat as pure, or
is it a live collaborator call in disguise? `.clone()` is trusted whenever
`StructRegistry` can prove the field's type is plain data; the other five
methods are trusted only when `MethodPurityRegistry` can prove that
*specific method's own body* is clean — proving a type's fields are plain
data does not prove its methods are pure. `MethodPurityRegistryBuilder`
builds the method registry, running `HiddenDepFinder` with no nested trust;
the finder reads the registry it builds, so the two sit apart and import one
way. Both registries are built once
in `App::collect_files` and threaded into every `Collector`/
`HiddenDepFinder` through their constructors — see
`docs/ADRs/ADR-TwoPassProjectWideRegistries.md` for the scope boundaries
(inherent-only, non-recursive, no enums/generics/cross-crate) and why they
were drawn there.

## Per-file analysis: `Collector`

`Collector::collect(source, path, registry, method_purity)` parses one
file's source with `syn::parse_file` and walks the resulting AST
(`syn::visit::Visit`), producing an `ItemCounts` (aggregate counts for
that file) and a `Vec<FunctionInfo>` (one entry per function/method
found). It delegates to five smaller, single-purpose helpers as it walks:

| Helper | Question it answers |
|---|---|
| `ContributionSchedule` | Given a function's purity, trait-seam status, and hidden-dep weight, what's its absolute contribution `[0.0, 1.0]`? |
| `HiddenDepFinder` | Which calls in this function body are hidden dependencies, and how severe is each one? Consults `StructRegistry`/`MethodPurityRegistry` for `self.field.method()` calls. |
| `FunctionPurity` | Does this signature/body disqualify a function from being pure — a `&mut` param or receiver, a unit return, an `unsafe` fn or block, an I/O call? Shared by `Collector` and `MethodPurityRegistry`, so the same rule applies whether a function is being scored or being checked as a candidate accessor. |
| `IoCallFinder` | Does this method body perform I/O (the piece of `FunctionPurity`'s check that needs a real AST walk)? Walks statements as well as expressions, so a `write!(w, "x");` that discards its `Result` is seen alongside the `write!(w, "x")?` form. |
| `UnsafeFinder` | Does this function body contain an `unsafe` block (ditto)? |

`Collector` itself decides trait-boundary classification, asking
`ItemClassifier::is_foreign_trait` (against its `KNOWN_FOREIGN_TRAITS`), and
owns the per-file `struct_concrete_fields` map that `HiddenDepFinder` uses to
resolve a *receiver's* type — a separate, narrower thing from what the two
registries above resolve (a receiver's *type name* is always this-file-local;
whether that type is safe to trust is project-wide).

## Data model

| Type | Scope | Carries |
|---|---|---|
| `ItemCounts` | per file, merged to per-module/overall | raw counts (public items, pure functions, trait methods, `total_contribution`, …) that `Scorer` turns into ratios |
| `FunctionInfo` | per function | `grip_absolute`/`grip_normalized` (this function's own score), `is_pure`, `has_trait_seam`, `dep_weight`, `hidden_dep_labels` |
| `OverallStats` / `ModuleStats` | repo / module | `grip_score: Option<u32>`, the four scoring ratios, the impure method counts `trait_ratio` divides, `clean_fn_ratio` and `avg_hidden_deps`, `grip_absolute_total` (sum of every in-scope function's `grip_absolute`) |
| `GripReport` | one CLI invocation | `overall`, `modules: Vec<ModuleStats>`, `functions: Vec<FunctionInfo>`, `offenders` (modules below `--threshold`, or below 50 without one) |
| `Offender` | modules below threshold | just enough to list them |
| `SourceFile` | one walked file | its path as walked, its path beneath the root, its text |
| `RunOutcome` | one run | the output to write and whether the score fell below the threshold, if one was given |

`GripReport` is what `ReportRenderer::render` turns into either the
human-readable summary or the `--json` output — it's the single shape
both output modes are projections of.

## CLI layer

`cli/` holds everything that talks to the machine. `Args` (`args.rs`,
`clap::Parser`) parses argv into flags and builds the `Config` core consumes
(`Args::config`: the root as text, the name the report gives it, the
threshold). `main.rs` is one call to `EntryPoint::run`, and `EntryPoint`
(`entry_point.rs`) is the composition root: `run` strips the repeated cargo
subcommand and turns an error into `error: ...` on stderr and a failing exit
code, `run_from_args` parses the arguments, `compose` wires the concrete parts
into an `App`, and `finish` writes the outcome's output and maps its verdict to
the exit code. `system/` holds the adapters: `FsWalk` and
`JsonReportRenderer`, whose private records write the JSON document down field
for field. All real logic lives in `App` and below, in core.

## Related

- `docs/FORMULA.md` — how `grip_score`, `grip_absolute`, and
  `grip_absolute_total` are actually computed.
- `docs/ADRs/` — why `App` is shaped this way, why classification is
  name/structure-based rather than type-resolved, and why the two
  registries are project-wide passes with the specific scope they have.
- `docs/ROADMAP.md` — what's shipped and what's planned next.
