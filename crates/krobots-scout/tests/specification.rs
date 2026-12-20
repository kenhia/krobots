//! The published specification beside the source is the council's text
//! (scout-1 §11 *Publication*: "One authoritative published copy beside the
//! source"): below its own header, word for word what the council agreed.

use std::path::Path;

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

#[test]
fn the_published_copy_is_the_councils_text() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let published = read(&here.join("SPECIFICATION.md"));
    let council = read(&here.join("../../sprints/planning/scout-controller/scout-controller.md"));
    let start = "This is the \"scout controller specification\"";
    let body = |text: &str| -> String {
        let i = text
            .find(start)
            .expect("the specification's first paragraph");
        text[i..].to_string()
    };
    assert_eq!(body(&published), body(&council));
    // The publication header names the released version.
    let header = &published[..published.find(start).expect("the body")];
    assert!(header.starts_with(&format!(
        "# XS spec scout controller: specification ({})",
        krobots_scout::VERSION
    )));
    assert!(header.contains(&format!("`{}`", krobots_scout::VERSION)));
}
