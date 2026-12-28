//! Card model: lossless round trip and validation (RFC 9553).

mod common;

use common::{DEMO, person};
use fs_format_jscontact::{Card, validate};
use serde_json::{Value, json};

#[test]
fn demo_cards_roundtrip_losslessly_and_validate() {
    let raw = std::fs::read_to_string(DEMO).unwrap();
    let items: Vec<Value> = serde_json::from_str(&raw).unwrap();
    assert_eq!(items.len(), 20);
    for item in items {
        let card: Card = serde_json::from_value(item.clone()).unwrap();
        validate::validate(&card).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(card.to_value(), item, "lossless: {}", card.uid);
        assert!(card.extra.contains_key("freesynergy.net:source"));
    }
}

#[test]
fn unknown_and_vendor_properties_survive() {
    let v = json!({"@type":"Card","version":"1.0","uid":"x","name":{"full":"A","future":1},
        "cryptoKeys":{"k":{"uri":"data:..."}},"example.com:thing":{"a":[1,2]},
        "emails":{"e":{"address":"a@b.c","example.com:x":true}}});
    let c: Card = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(c.to_value(), v);
}

#[test]
fn validation_rules() {
    let ok = person("Amara", "amara@example.org");
    assert!(validate::validate(&ok).is_ok());
    let mut c = ok.clone();
    c.uid = String::new();
    c.version = "2.0".into();
    c.kind = Some("robot".into());
    c.emails.get_mut("e1").unwrap().address = String::new();
    c.created = Some("yesterday".into());
    let paths: Vec<_> = validate::issues(&c).into_iter().map(|i| i.path).collect();
    for p in ["/uid", "/version", "/kind", "/emails/e1", "/created"] {
        assert!(paths.contains(&p.to_string()), "{p} in {paths:?}");
    }
    let mut c = ok.clone();
    c.kind = Some("example.com:robot".into());
    assert!(validate::validate(&c).is_ok(), "vendor kind allowed");
    let mut c = ok.clone();
    c.members.insert("u".into(), true);
    assert!(validate::validate(&c).is_err(), "members only for groups");
    for k in validate::KINDS {
        let mut c = ok.clone();
        c.kind = Some(k.into());
        assert!(validate::validate(&c).is_ok());
    }
}

#[test]
fn the_import_limits_are_checked_before_the_parser_and_stay_one_failure_per_item() {
    use fs_format_jscontact::{Importer, JsContactFormat, ReadLimits};
    let card =
        r#"{"@type":"Card","version":"1.0","uid":"urn:uuid:11111111-1111-4111-8111-111111111111"}"#;
    let two = format!("[{card},{card}]");
    // the whole text
    let r = JsContactFormat.import_each_with(&two, &ReadLimits::default().with_max_bytes(10));
    assert!(r.is_err());
    // the number of items: refused as a whole, nothing parsed
    let r = JsContactFormat.import_each_with(&two, &ReadLimits::default().with_max_cards(1));
    assert!(r.is_err());
    // one item too large: only that item fails
    let one_big = format!("[{card}, {}]", " ".repeat(200));
    let items: Vec<_> = JsContactFormat
        .import_each_with(&one_big, &ReadLimits::default().with_max_card_bytes(150))
        .unwrap()
        .collect();
    assert!(items[0].is_ok() && items[1].is_err());
    // the default entry points still read a normal file
    assert_eq!(JsContactFormat.import(&two).unwrap().len(), 2);
}

#[test]
fn one_json_card_is_checked_for_size_before_any_parser_and_may_be_one_long_line() {
    use fs_format_jscontact::{Importer, JsContactFormat, ReadLimits};
    // one single card too large: refused by the size limit although it is not even valid JSON (the parser never ran)
    let junk = "x".repeat(200);
    let refused = JsContactFormat
        .import_each_with(&junk, &ReadLimits::default().with_max_card_bytes(150))
        .err()
        .expect("refused as a whole");
    assert!(
        refused.to_string().contains("over the limit of 150"),
        "{refused}"
    );
    // a minified JSON card on one line longer than the physical line limit is read: the line limit is for line formats
    let note = "n".repeat(80 * 1024);
    let long = format!(
        r#"{{"@type":"Card","version":"1.0","uid":"urn:uuid:11111111-1111-4111-8111-111111111111","notes":{{"a":{{"@type":"Note","note":"{note}"}}}}}}"#
    );
    assert!(long.len() > 64 * 1024 && !long.contains('\n'));
    let items: Vec<_> = JsContactFormat
        .import_each_with(&long, &ReadLimits::default())
        .unwrap()
        .collect();
    assert!(items[0].is_ok());
}
