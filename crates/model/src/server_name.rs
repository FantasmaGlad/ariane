use std::fmt;
use std::str::FromStr;

const MAX_LENGTH: usize = 32;
const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
const RESERVED_PORTS: [&str; 2] = ["com", "lpt"];

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ServerName(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerNameError {
    Length,
    Character,
    Hyphen,
    Reserved,
}

impl ServerName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for ServerName {
    type Err = ServerNameError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() || text.len() > MAX_LENGTH {
            return Err(ServerNameError::Length);
        }
        let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        if !text.bytes().all(allowed) {
            return Err(ServerNameError::Character);
        }
        if text.starts_with('-') || text.ends_with('-') {
            return Err(ServerNameError::Hyphen);
        }
        if is_reserved(text) {
            return Err(ServerNameError::Reserved);
        }
        Ok(Self(text.to_owned()))
    }
}

fn is_reserved(text: &str) -> bool {
    let is_port = RESERVED_PORTS.iter().any(|prefix| {
        text.strip_prefix(prefix)
            .is_some_and(|rest| rest.len() == 1 && rest.bytes().all(|byte| byte.is_ascii_digit()))
    });
    is_port || RESERVED.contains(&text)
}

impl fmt::Display for ServerName {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(&self.0)
    }
}

impl fmt::Display for ServerNameError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::Length => "a server name has 1 to 32 characters",
            Self::Character => "a server name holds lowercase letters, digits and hyphens only",
            Self::Hyphen => "a server name neither starts nor ends with a hyphen",
            Self::Reserved => "Windows keeps this name for a device",
        })
    }
}

impl std::error::Error for ServerNameError {}
