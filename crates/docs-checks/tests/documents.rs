use mara_engine::document;
use mara_engine::work::WorkCounts;

const SOURCE: &str = include_str!("fixtures/items.md");

#[test]
fn reads_unfenced_items_and_link_spans_with_lf_crlf_and_cr() {
    for ending in ["\n", "\r\n", "\r"] {
        let source = SOURCE.lines().collect::<Vec<_>>().join(ending);
        let mut work = WorkCounts::default();
        let parsed = document::parse(source.as_bytes(), &mut work);
        assert_eq!(work.parses, 1);
        assert_eq!(
            parsed.diagnostics("items.mara.md").collect::<Vec<_>>(),
            [],
            "{ending:?}"
        );
        assert!(parsed.mentions.is_empty());
        let [requirement, decision] = &parsed.items[..] else {
            panic!("expected two items for {ending:?}, got {:?}", parsed.items);
        };

        assert_eq!((requirement.line, decision.line), (16, 30));
        assert_eq!(requirement.mid, "01M1PXP2KGVW5ZF2JGP9K4XE9B");
        assert_eq!(requirement.title, "Sign in");
        assert_eq!(requirement.value("id"), Some("REQ-LOGIN"));
        assert_eq!(requirement.value("status"), Some("Accepted"));
        assert_eq!(&source[requirement.body.clone()], "Support passkeys.");
        let span = &source[requirement.span.clone()];
        assert!(span.starts_with(r#"<a id="01M1PXP2KGVW5ZF2JGP9K4XE9B"></a>"#));
        assert!(span.ends_with("Support passkeys."));

        let row = &requirement.rows[3];
        assert_eq!(row.name, "satisfies");
        let link = row.link.as_ref().unwrap();
        assert_eq!(link.line, 24);
        assert_eq!(link.text, "NEED-ACCESS");
        assert_eq!(link.path, "../needs.mara.md");
        assert_eq!(link.fragment.as_deref(), Some("01M1PXQ0R8T4D2VW6YH3KJ5N7A"));
        assert_eq!(&source[link.span.clone()], row.value);

        assert_eq!(decision.value("id"), Some("ADR-WEBAUTHN"));
        let link = decision.rows[3].link.as_ref().unwrap();
        assert_eq!(link.path, "");
        assert_eq!(link.fragment.as_deref(), Some(requirement.mid.as_str()));
        assert_eq!(&source[decision.body.clone()], "Use WebAuthn for sign-in.");
    }
}

#[test]
fn reports_a_malformed_row_and_keeps_both_items() {
    let source = SOURCE.replacen("| Status | Accepted |", "| Status |", 1);
    let parsed = document::parse(source.as_bytes(), &mut WorkCounts::default());
    let errors: Vec<_> = parsed
        .diagnostics("items.mara.md")
        .map(|error| (error.line, error.code))
        .collect();
    assert_eq!(errors, [(23, "malformed-row".into())]);
    assert_eq!(parsed.items.len(), 2);
    assert_eq!(parsed.items[0].value("status"), None);
}
