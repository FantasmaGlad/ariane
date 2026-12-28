#![no_main]

use ariane_model::{GameVersion, ServerName};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    if let Ok(version) = text.parse::<GameVersion>() {
        assert_eq!(version.to_string(), text);
    }
    if let Ok(name) = text.parse::<ServerName>() {
        assert_eq!(name.as_str(), text);
        assert!(!text.contains(['/', '\\', '.', ':']));
    }
});
