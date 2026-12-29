//! Conformance tests for `tusi::about_tusi`.

use tusi::about_tusi;

#[test]
fn returns_a_nonempty_static_str() {
    let text: &'static str = about_tusi();
    assert!(text.len() > 2000, "biography is too short: {}", text.len());
}

#[test]
fn covers_required_topics() {
    let text = about_tusi();
    for expected in [
        "Nasir al-Din al-Tusi",
        "Tus",
        "Khorasan",
        "1201",
        "1274",
        "Nishapur",
        "Alamut",
        "Hulagu",
        "1259",
        "Maragha Observatory",
        "Zij-i Ilkhani",
        "Tusi couple",
        "al-Tadhkira",
        "trigonometry",
        "parallel postulate",
        "Ibn Sina",
        "Akhlaq-i Nasiri",
        "Copernicus",
        "Encyclopaedia Iranica",
    ] {
        assert!(text.contains(expected), "missing topic: {expected}");
    }
}

#[test]
fn marks_historical_uncertainties() {
    let text = about_tusi();
    assert!(text.contains("17 or 18 February 1201"));
    assert!(text.contains("25 or 26 June 1274"));
    assert!(text.contains("debate remains open") || text.contains("matter of historical argument"));
    // The biography must not repeat the popular myth about non-Euclidean geometry.
    assert!(text.contains("did not create non-Euclidean geometry"));
}

#[test]
fn is_stable_across_calls() {
    assert_eq!(about_tusi(), about_tusi());
    assert!(std::ptr::eq(about_tusi(), about_tusi()));
}
