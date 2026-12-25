// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::traits::support::in_memory_walk::InMemoryWalk;
use crate::traits::support::recording_report_renderer::RecordingReportRenderer;
use grip::invocation::app::App;
use grip::invocation::config::Config;
use grip::invocation::run_outcome::RunOutcome;
use grip::reporting::default_scorer::DefaultScorer;
use grip::traits::grip_report::GripReport;
use std::cell::RefCell;
use std::rc::Rc;

const FIFTY: &str =
    "pub fn idle() {}\nfn shout() { println!(\"x\"); }\nfn count() -> u32 { println!(\"x\"); 1 }\n";
const GREET: &str = "pub fn greet() -> &'static str { \"hello\" }\n";
const HIDDEN: &str = "fn hidden() { println!(\"x\"); }\n";
const IMPURE: &str = "pub struct S;\npub trait T { fn shout(&self); }\nimpl S {\n    fn talk(&self) {}\n    fn yell(&self) {}\n    fn name(&self) -> u8 { 1 }\n}\nimpl T for S { fn shout(&self) {} }\n";

fn app(walk: InMemoryWalk, handed: &Rc<RefCell<Vec<GripReport>>>, threshold: Option<u32>) -> App {
    App::new(
        Box::new(walk),
        Box::new(DefaultScorer::new()),
        Box::new(RecordingReportRenderer::new(Rc::clone(handed))),
        config(threshold),
    )
}

fn config(threshold: Option<u32>) -> Config {
    Config {
        path: String::from("some/root"),
        target: String::from("root"),
        threshold,
    }
}

#[test]
fn new_builds_an_app_that_runs_on_the_injected_dependencies() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/lib.rs", GREET);

    // Act
    let app = app(walk, &handed, None);

    // Assert
    assert_eq!(
        app.run().unwrap(),
        RunOutcome {
            output: String::from("rendered\n"),
            below_threshold: false,
        }
    );
}

#[test]
fn run_averages_the_hidden_deps_over_every_function_in_the_overall_figures() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new()
        .with_file("src/clean/lib.rs", GREET)
        .with_file("src/dirty/lib.rs", HIDDEN);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    assert_eq!(handed.borrow()[0].overall.avg_hidden_deps, 0.5);
}

#[test]
fn run_counts_the_impure_methods_of_each_kind_in_the_overall_figures() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/lib.rs", IMPURE);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    let overall = &handed.borrow()[0].overall;
    assert_eq!(
        (overall.inherent_impure, overall.local_trait_impure),
        (2, 1)
    );
}

#[test]
fn run_lists_no_module_scoring_exactly_fifty_as_an_offender_when_no_threshold_is_given() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/even/lib.rs", FIFTY);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    let report = &handed.borrow()[0];
    assert_eq!(report.modules[0].grip_score, Some(50));
    assert!(report.offenders.is_empty());
}

#[test]
fn run_lists_the_modules_below_fifty_as_offenders_when_no_threshold_is_given() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new()
        .with_file("src/clean/lib.rs", GREET)
        .with_file("src/dirty/lib.rs", HIDDEN);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    let report = &handed.borrow()[0];
    let offenders: Vec<(&str, u32)> = report
        .offenders
        .iter()
        .map(|offender| (offender.path.as_str(), offender.grip_score))
        .collect();
    assert_eq!(report.offender_threshold, 50);
    assert_eq!(offenders, [("dirty", 28)]);
}

#[test]
fn run_names_each_module_by_its_directory_beneath_src() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new()
        .with_file("src/lib.rs", GREET)
        .with_file("src/a/b/c.rs", GREET)
        .with_file("src\\d\\e.rs", GREET)
        .with_file("other/f.rs", GREET);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    let report = &handed.borrow()[0];
    let modules: Vec<&str> = report.modules.iter().map(|m| m.path.as_str()).collect();
    assert_eq!(modules, [".", "a/b", "d", "other"]);
}

#[test]
fn run_records_each_function_under_its_path_with_forward_slashes() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src\\lib.rs", GREET);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    assert_eq!(handed.borrow()[0].functions[0].file, "root/src/lib.rs");
}

#[test]
fn run_stamps_the_report_with_the_configured_target_and_the_version() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/lib.rs", GREET);

    // Act
    app(walk, &handed, None).run().unwrap();

    // Assert
    let report = &handed.borrow()[0];
    assert_eq!(report.target, "root");
    assert_eq!(report.version, env!("CARGO_PKG_VERSION"));
}

#[test]
fn run_with_a_failing_renderer_fails_with_its_failure() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let app = App::new(
        Box::new(InMemoryWalk::new().with_file("src/lib.rs", GREET)),
        Box::new(DefaultScorer::new()),
        Box::new(RecordingReportRenderer::failing(Rc::clone(&handed))),
        config(None),
    );

    // Act
    let failure = app.run().unwrap_err();

    // Assert
    assert_eq!(failure.to_string(), "failed to render the report");
}

#[test]
fn run_with_a_threshold_above_the_score_returns_a_failing_verdict() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/lib.rs", HIDDEN);

    // Act
    let outcome = app(walk, &handed, Some(29)).run().unwrap();

    // Assert
    assert_eq!(
        outcome,
        RunOutcome {
            output: String::from("rendered\n"),
            below_threshold: true,
        }
    );
}

#[test]
fn run_with_a_threshold_and_no_functions_returns_a_passing_verdict() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/lib.rs", "pub struct Data;\n");

    // Act
    let outcome = app(walk, &handed, Some(100)).run().unwrap();

    // Assert
    assert_eq!(
        outcome,
        RunOutcome {
            output: String::from("rendered\n"),
            below_threshold: false,
        }
    );
}

#[test]
fn run_with_a_threshold_equal_to_the_score_returns_a_passing_verdict_with_the_report() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_file("src/lib.rs", HIDDEN);

    // Act
    let outcome = app(walk, &handed, Some(28)).run().unwrap();

    // Assert
    assert_eq!(
        outcome,
        RunOutcome {
            output: String::from("rendered\n"),
            below_threshold: false,
        }
    );
    assert_eq!(handed.borrow().len(), 1);
}

#[test]
fn run_with_a_threshold_renders_the_report_listing_the_modules_below_it_as_offenders() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new()
        .with_file("src/clean/lib.rs", GREET)
        .with_file("src/dirty/lib.rs", HIDDEN);

    // Act
    let outcome = app(walk, &handed, Some(60)).run().unwrap();

    // Assert
    let report = &handed.borrow()[0];
    let offenders: Vec<(&str, u32)> = report
        .offenders
        .iter()
        .map(|offender| (offender.path.as_str(), offender.grip_score))
        .collect();
    assert_eq!(
        outcome,
        RunOutcome {
            output: String::from("rendered\n"),
            below_threshold: false,
        }
    );
    assert_eq!(report.offender_threshold, 60);
    assert_eq!(offenders, [("dirty", 28)]);
}

#[test]
fn run_with_an_unreadable_file_fails_naming_it() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));
    let walk = InMemoryWalk::new().with_unreadable_file("root/src/lib.rs");

    // Act
    let failure = app(walk, &handed, None).run().unwrap_err();

    // Assert
    assert_eq!(failure.to_string(), "failed to read root/src/lib.rs");
}

#[test]
fn run_with_no_source_files_fails_naming_the_root() {
    // Arrange
    let handed = Rc::new(RefCell::new(Vec::new()));

    // Act
    let failure = app(InMemoryWalk::new(), &handed, None).run().unwrap_err();

    // Assert
    assert_eq!(
        failure.to_string(),
        "no Rust source files found in some/root"
    );
}
