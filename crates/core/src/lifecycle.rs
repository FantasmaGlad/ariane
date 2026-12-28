use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Stopped,
    Starting,
    Running,
    Stopping,
    Crashed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    StartRequested,
    Ready,
    StopRequested,
    ExitedCleanly,
    ExitedWithError,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub state: State,
    pub event: Event,
}

impl State {
    pub const ALL: [Self; 5] = [
        Self::Stopped,
        Self::Starting,
        Self::Running,
        Self::Stopping,
        Self::Crashed,
    ];

    pub const fn has_process(self) -> bool {
        matches!(self, Self::Starting | Self::Running | Self::Stopping)
    }

    pub const fn after(self, event: Event) -> Result<Self, Refused> {
        match (self, event) {
            (Self::Stopped | Self::Crashed, Event::StartRequested) => Ok(Self::Starting),
            (Self::Starting, Event::Ready) => Ok(Self::Running),
            (Self::Starting | Self::Running, Event::StopRequested) => Ok(Self::Stopping),
            (Self::Crashed, Event::StopRequested)
            | (Self::Running, Event::ExitedCleanly)
            | (Self::Stopping, Event::ExitedCleanly | Event::ExitedWithError) => Ok(Self::Stopped),
            (Self::Starting, Event::ExitedCleanly | Event::ExitedWithError)
            | (Self::Running, Event::ExitedWithError) => Ok(Self::Crashed),
            (state, event) => Err(Refused { state, event }),
        }
    }
}

impl Event {
    pub const ALL: [Self; 5] = [
        Self::StartRequested,
        Self::Ready,
        Self::StopRequested,
        Self::ExitedCleanly,
        Self::ExitedWithError,
    ];
}

impl fmt::Display for Refused {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{:?} does not accept {:?}", self.state, self.event)
    }
}

impl std::error::Error for Refused {}
