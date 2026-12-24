use super::*;

#[test]
fn splits_and_rejoins_byte_stable() {
    let doc = "---\nid: x\nname: A\n---\n# A\n\n正文段落。\n";
    let s = split_document(doc).unwrap();
    assert_eq!(s.frontmatter, "id: x\nname: A\n");
    assert_eq!(s.body, "# A\n\n正文段落。\n");
    // Reassemble with the same frontmatter -> original bytes.
    let rejoined = join_document(&s.frontmatter, &s.body);
    assert_eq!(rejoined, doc);
}

#[test]
fn empty_body() {
    let doc = "---\nid: x\n---\n";
    let s = split_document(doc).unwrap();
    assert_eq!(s.frontmatter, "id: x\n");
    assert_eq!(s.body, "");
    assert_eq!(join_document(&s.frontmatter, &s.body), doc);
}

#[test]
fn body_with_dashes_inside_preserved() {
    // A `---` rule inside the body must not be taken as a fence (the closing fence is the
    // first one).
    let doc = "---\nid: x\n---\nbody line\n\n---\n\nmore\n";
    let s = split_document(doc).unwrap();
    assert_eq!(s.frontmatter, "id: x\n");
    assert_eq!(s.body, "body line\n\n---\n\nmore\n");
    assert_eq!(join_document(&s.frontmatter, &s.body), doc);
}

#[test]
fn missing_fences_error() {
    assert_eq!(split_document("no fence"), Err(SplitError::NoOpen));
    assert_eq!(
        split_document("---\nid: x\nno close"),
        Err(SplitError::NoClose)
    );
}
