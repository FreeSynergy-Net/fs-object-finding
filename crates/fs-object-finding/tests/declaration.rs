//! The golden declaration rows of the three kinds: a weakening (a lower marking, a wider sight, a higher ceiling) turns this red and forces
//! the `VERSION` step of the kind in the same head.
//!
//! Pattern: Golden rows.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Sight, declaration_of};
use fs_object_finding::{FindingLevel, FindingPlace, FindingRule};

#[test]
fn the_golden_declaration_rows_of_the_finding_kinds() {
    let open = Declaration::new(Marking::Open, Sight::Everyone, AiCeiling::ReadWrite);
    assert_eq!(declaration_of::<FindingPlace>(), open);
    assert_eq!(declaration_of::<FindingLevel>(), open);
    assert_eq!(declaration_of::<FindingRule>(), open);
    assert_eq!(FindingPlace::NAME, "finding-place");
    assert_eq!(FindingLevel::NAME, "finding-level");
    assert_eq!(FindingRule::NAME, "finding-rule");
    assert_eq!(
        FindingPlace::VERSION + FindingLevel::VERSION + FindingRule::VERSION,
        3
    );
}
