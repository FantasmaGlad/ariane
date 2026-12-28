use ariane_model::{GameVersion, GameVersionError, ServerName, ServerNameError};

const RELEASES: &str = include_str!("releases.txt");

fn version(text: &str) -> Result<GameVersion, GameVersionError> {
    text.parse()
}

#[test]
fn every_published_release_keeps_its_text() {
    let releases: Vec<&str> = RELEASES.lines().collect();
    assert_eq!(releases.len(), 105);
    for release in releases {
        assert_eq!(
            version(release).map(|read| read.to_string()).as_deref(),
            Ok(release)
        );
    }
}

#[test]
fn the_order_follows_the_numbers_and_not_the_text() {
    let ordered = [
        "1.0", "1.8.9", "1.16.5", "1.21", "1.21.1", "1.21.11", "26.1", "26.1.2", "26.3", "26.4.1",
    ];
    let read: Result<Vec<GameVersion>, _> = ordered.iter().map(|text| version(text)).collect();
    assert!(read.is_ok_and(|versions| versions.is_sorted_by(|left, right| left < right)));
}

#[test]
fn the_parts_are_read_in_their_place() {
    let read = version("1.21.11").map(|read| (read.major(), read.minor(), read.patch()));
    assert_eq!(read, Ok((1, 21, Some(11))));
    assert_eq!(version("26.3").map(GameVersion::patch), Ok(None));
    assert!(version("11111.11111.1111").is_ok());
}

#[test]
fn a_malformed_version_is_refused_for_its_cause() {
    for (text, cause) in [
        ("", GameVersionError::PartCount),
        ("26", GameVersionError::PartCount),
        ("1.21.1.1", GameVersionError::PartCount),
        ("1.", GameVersionError::InvalidPart),
        ("1..1", GameVersionError::InvalidPart),
        ("0.1", GameVersionError::InvalidPart),
        ("1.21.0", GameVersionError::InvalidPart),
        ("1.021", GameVersionError::InvalidPart),
        ("1.+2", GameVersionError::InvalidPart),
        ("1.65536", GameVersionError::InvalidPart),
        ("26.4-rc-1", GameVersionError::InvalidPart),
        ("1.21.\u{0661}", GameVersionError::InvalidPart),
        ("11111.11111.11111", GameVersionError::TooLong),
    ] {
        assert_eq!(version(text), Err(cause), "{text}");
    }
}

#[test]
fn a_server_name_is_safe_as_a_folder_on_every_system() {
    let longest = "a".repeat(32);
    for name in [
        "survival",
        "a",
        "lobby-2",
        "com",
        "com10",
        "console",
        longest.as_str(),
    ] {
        assert_eq!(
            name.parse::<ServerName>()
                .map(|read| read.to_string())
                .as_deref(),
            Ok(name)
        );
    }
    let too_long = "a".repeat(33);
    for (name, cause) in [
        ("", ServerNameError::Length),
        (too_long.as_str(), ServerNameError::Length),
        ("Survival", ServerNameError::Character),
        ("../world", ServerNameError::Character),
        ("a b", ServerNameError::Character),
        ("a_b", ServerNameError::Character),
        ("a~1", ServerNameError::Character),
        ("\u{e9}t\u{e9}", ServerNameError::Character),
        ("-a", ServerNameError::Hyphen),
        ("a-", ServerNameError::Hyphen),
        ("nul", ServerNameError::Reserved),
        ("con", ServerNameError::Reserved),
        ("prn", ServerNameError::Reserved),
        ("aux", ServerNameError::Reserved),
        ("com0", ServerNameError::Reserved),
        ("com1", ServerNameError::Reserved),
        ("lpt9", ServerNameError::Reserved),
    ] {
        assert_eq!(name.parse::<ServerName>(), Err(cause), "{name}");
    }
}
