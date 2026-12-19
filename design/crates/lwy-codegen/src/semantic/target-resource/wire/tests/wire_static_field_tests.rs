//! Static schema-key and legacy byte-codec compatibility regressions.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::codec::wire_write::{Writer, encode};
use super::super::codec::{
    wire_parse::{self, Kind},
    wire_read::Reader,
};
use super::super::wire_materialize::materialize;
use super::wire_materialization_tests::{Guard, Value, control, value};
use crate::semantic::render_control::RenderWorkV1;
#[test]
fn typed_materialization_static_schema_keys_do_not_borrow_payload_and_keep_byte_reader_compatible()
{
    let mut input = value();
    input.text = "text".into();
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    let expected = encode(&input, 1_000_000, &mut work).unwrap();
    let document = materialize(&input, 1_000_000, &mut work).unwrap();
    assert!(
        document
            .tokens
            .iter()
            .any(|t| matches!(&t.kind, Kind::StaticField("text")))
    );
    assert!(
        document
            .tokens
            .iter()
            .any(|t| matches!(&t.kind, Kind::Text(text) if text == "text"))
    );
    input.text.push_str(" changed");
    let mut reader = Reader::new(document, &mut work).unwrap();
    let copied = reader.decode::<Value>().unwrap();
    let copied = Guard(Some(copied), reader.take_cleanup());
    drop(reader);
    assert_eq!(copied.0.as_ref().unwrap().text, "text");
    assert_eq!(
        encode(copied.0.as_ref().unwrap(), 1_000_000, &mut work).unwrap(),
        expected
    );
    let parsed = wire_parse::parse(&expected, &mut work).unwrap();
    assert!(
        !parsed
            .tokens
            .iter()
            .any(|t| matches!(t.kind, Kind::StaticField(_)))
    );
    let mut reader = Reader::new(parsed, &mut work).unwrap();
    let legacy = reader.decode::<Value>().unwrap();
    let legacy = Guard(Some(legacy), reader.take_cleanup());
    drop(reader);
    assert_eq!(copied.0.as_ref(), legacy.0.as_ref());
}
#[test]
fn typed_materialization_static_keys_retain_exact_escaped_byte_bounds_and_reject_wrong_names() {
    let mut work = RenderWorkV1::new(control(), 1_000_000).unwrap();
    for (name, bytes) in [
        ("plain", const { Writer::field_bytes("plain") }),
        ("r#type", const { Writer::field_bytes("r#type") }),
        ("\0\"\\漢", const { Writer::field_bytes("\0\"\\漢") }),
    ] {
        let actual = encode(
            &name.strip_prefix("r#").unwrap_or(name).to_string(),
            1_000_000,
            &mut work,
        )
        .unwrap();
        assert_eq!(actual.len() as u64, bytes);
    }
    let input = value();
    let expected = encode(&input, 1_000_000, &mut work).unwrap();
    assert!(matches!(
        materialize(&input, expected.len() as u64 - 1, &mut work),
        Err(E::Limit)
    ));
    let mut doc = materialize(&input, expected.len() as u64, &mut work).unwrap();
    doc.tokens
        .iter_mut()
        .find(|t| matches!(t.kind, Kind::StaticField(_)))
        .unwrap()
        .kind = Kind::StaticField("wrong");
    let mut reader = Reader::new(doc, &mut work).unwrap();
    assert!(matches!(reader.decode::<Value>(), Err(E::Encoding)));
}
