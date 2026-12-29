//! Rows of the three kinds through the object contract (the only public way in).
//!
//! Pattern: Table of cases – a text in, the canonical text or the problem out.

use fs_core_objects::{Kind, Object, ObjectId};
use fs_object_finding::{
    FindingLevel, FindingPlace, FindingProblem, FindingRule, Level, Place, Position, Rule,
};

fn id() -> ObjectId {
    ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn canonical<K: Kind>(raw: &str) -> String {
    let made = Object::<K>::make(id(), raw).expect("accepted");
    K::text(made.object.value())
}

fn place_problem(raw: &str) -> FindingProblem {
    Place::parse(raw).unwrap_err()
}

#[test]
fn the_contract_keeps_the_canonical_text() {
    assert_eq!(
        canonical::<FindingPlace>("crates/x/src/lib.rs:12:1"),
        "crates/x/src/lib.rs:12:1"
    );
    assert_eq!(
        canonical::<FindingPlace>("a.rs:1:1..3:20"),
        "a.rs:1:1..3:20"
    );
    assert_eq!(canonical::<FindingLevel>("warning"), "warning");
    assert_eq!(canonical::<FindingRule>("file-length"), "file-length");
}

#[test]
fn a_place_is_refused_with_the_first_rule_it_breaks() {
    assert_eq!(place_problem("a.rs"), FindingProblem::BadForm);
    assert_eq!(place_problem("a.rs:1"), FindingProblem::BadForm);
    assert_eq!(place_problem("/a.rs:1:1"), FindingProblem::BadPath);
    assert_eq!(place_problem("../a.rs:1:1"), FindingProblem::BadPath);
    assert_eq!(place_problem("a//b.rs:1:1"), FindingProblem::BadPath);
    assert_eq!(place_problem("a\\b.rs:1:1"), FindingProblem::BadPath);
    assert_eq!(place_problem(":1:1"), FindingProblem::BadPath);
    assert_eq!(place_problem("a.rs:0:1"), FindingProblem::BadPosition);
    assert_eq!(place_problem("a.rs:1:0"), FindingProblem::BadPosition);
    assert_eq!(place_problem("a.rs:01:1"), FindingProblem::BadPosition);
    assert_eq!(place_problem("a.rs:x:1"), FindingProblem::BadPosition);
    assert_eq!(
        place_problem("a.rs:3:1..2:1"),
        FindingProblem::EndBeforeStart
    );
    assert_eq!(
        place_problem("a.rs:1:5..1:2"),
        FindingProblem::EndBeforeStart
    );
    let long = format!("{}:1:1", "a".repeat(600));
    assert_eq!(place_problem(&long), FindingProblem::BadPath);
}

#[test]
fn a_place_keeps_its_parts() {
    let place = Place::new("b.rs", Position::new(2, 3).expect("position"), None).expect("a place");
    assert_eq!(
        (
            place.path(),
            place.start().line(),
            place.start().column(),
            place.end()
        ),
        ("b.rs", 2, 3, None)
    );
}

#[test]
fn a_level_is_one_of_three_exact_words_ordered_by_weight() {
    assert_eq!(Level::parse("error"), Ok(Level::Error));
    assert_eq!(Level::parse("Error"), Err(FindingProblem::UnknownLevel));
    assert_eq!(Level::parse(" note"), Err(FindingProblem::UnknownLevel));
    assert!(Level::Note < Level::Warning && Level::Warning < Level::Error);
}

#[test]
fn a_rule_name_is_lower_case_words_joined_by_one_hyphen() {
    for good in ["file-length", "a", "module-doc2"] {
        assert_eq!(Rule::parse(good).expect("good").as_str(), good);
    }
    for bad in [
        "",
        "File",
        "-a",
        "a-",
        "a--b",
        "a_b",
        "2a",
        "a b",
        &"a".repeat(65),
    ] {
        assert_eq!(Rule::parse(bad), Err(FindingProblem::BadRule), "{bad:?}");
    }
}
