use std::fmt;
use std::str::FromStr;

const MAX_LENGTH: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GameVersion {
    major: u16,
    minor: u16,
    patch: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameVersionError {
    TooLong,
    PartCount,
    InvalidPart,
}

impl GameVersion {
    pub const fn major(self) -> u16 {
        self.major
    }

    pub const fn minor(self) -> u16 {
        self.minor
    }

    pub const fn patch(self) -> Option<u16> {
        self.patch
    }
}

impl FromStr for GameVersion {
    type Err = GameVersionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.len() > MAX_LENGTH {
            return Err(GameVersionError::TooLong);
        }
        let mut parts = text.split('.');
        let (Some(major), Some(minor), patch, None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(GameVersionError::PartCount);
        };
        let major = part(major)?;
        if major == 0 {
            return Err(GameVersionError::InvalidPart);
        }
        let patch = patch.map(part).transpose()?;
        if patch == Some(0) {
            return Err(GameVersionError::InvalidPart);
        }
        Ok(Self {
            major,
            minor: part(minor)?,
            patch,
        })
    }
}

fn part(text: &str) -> Result<u16, GameVersionError> {
    let padded = text.len() > 1 && text.starts_with('0');
    if padded || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(GameVersionError::InvalidPart);
    }
    text.parse().map_err(|_| GameVersionError::InvalidPart)
}

impl fmt::Display for GameVersion {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{}.{}", self.major, self.minor)?;
        match self.patch {
            Some(patch) => write!(output, ".{patch}"),
            None => Ok(()),
        }
    }
}

impl fmt::Display for GameVersionError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::TooLong => "a game version has 16 characters at most",
            Self::PartCount => "a game version has two or three numbers, such as 1.21.1 or 26.3",
            Self::InvalidPart => {
                "each part of a game version is a number without a leading zero, and a third part is not zero"
            }
        })
    }
}

impl std::error::Error for GameVersionError {}
