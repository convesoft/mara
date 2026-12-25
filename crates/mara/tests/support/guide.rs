//! The check of the full guide, which `mara prime` prints and the MCP server gives as its instructions.

/// The heading that opens the full guide in both renderings.
pub const HEADING: &str = "# Mara workflow\n";
/// Its sections, in order.
const SECTIONS: [&str; 5] = [
    "## Find and read",
    "## Author",
    "## Repair after hand edits",
    "## Link code",
    "## Validate",
];

/// Requires `text` to start with the heading and to hold every section in order.
pub fn full_guide(text: &str) {
    assert!(text.starts_with(HEADING), "{text}");
    let mut at = 0;
    for section in SECTIONS {
        let found = text[at..].find(&format!("\n{section}\n"));
        at += found.unwrap_or_else(|| panic!("no section {section:?} in order:\n{text}"));
    }
}
