#![cfg(target_os = "linux")]

use gtk::glib::{variant::ToVariant, Variant};

// RUSTSEC-2024-0429 affected reads in both directions, especially with optimization.
#[test]
fn variant_strings_are_read_in_both_directions() {
    let values = Variant::array_from_iter::<String>(["Ä".to_variant(), "B".to_variant()]);
    let mut strings = values.array_iter_str().unwrap();
    assert_eq!(strings.next(), Some("Ä"));
    assert_eq!(strings.next_back(), Some("B"));
    assert_eq!(strings.next(), None);
}
