use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestartPolicy {
    pub attempts: u32,
    pub first_delay: Duration,
    pub longest_delay: Duration,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        Self {
            attempts: 3,
            first_delay: Duration::from_secs(10),
            longest_delay: Duration::from_mins(5),
        }
    }
}

impl RestartPolicy {
    pub fn delay_after(&self, crashes: u32) -> Option<Duration> {
        let doublings = crashes.checked_sub(1)?;
        if crashes > self.attempts {
            return None;
        }
        let factor = 1_u32.checked_shl(doublings).unwrap_or(u32::MAX);
        Some(
            self.first_delay
                .saturating_mul(factor)
                .min(self.longest_delay),
        )
    }
}
