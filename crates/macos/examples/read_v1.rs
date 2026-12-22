//! Checks that version 2 reads what version 1 wrote. Run by `scripts/parity.sh`.

use tomito_core::{Accent, Language, Quantity, Settings, Theme, Toggle};
use tomito_macos::store::Store;

fn main() {
    let domain = std::env::args().nth(1).expect("domain");
    let read = Store::named(&domain).expect("a valid domain").load();
    // The values that `store` writes in `scripts/parity/harness.swift`: all differ from the defaults.
    let mut expected = Settings::default();
    Toggle::ALL.iter().for_each(|t| expected.set_toggle(*t, !Settings::default().is_on(*t)));
    let quantities = [50, 10, 30, 3];
    Quantity::ALL.iter().zip(quantities).for_each(|(q, value)| expected.set_quantity(*q, value));
    (expected.language, expected.theme, expected.accent) =
        (Language::Spanish, Theme::Light, Accent::Forest);
    assert_eq!(read, expected);
    println!("  16 of 16 read correctly");
}
