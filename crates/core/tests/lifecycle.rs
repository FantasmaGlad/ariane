use std::time::Duration;

use ariane_core::{Event, Refused, RestartPolicy, State};

const ACCEPTED: [(State, Event, State); 12] = [
    (State::Stopped, Event::StartRequested, State::Starting),
    (State::Crashed, Event::StartRequested, State::Starting),
    (State::Crashed, Event::StopRequested, State::Stopped),
    (State::Starting, Event::Ready, State::Running),
    (State::Starting, Event::StopRequested, State::Stopping),
    (State::Starting, Event::ExitedCleanly, State::Crashed),
    (State::Starting, Event::ExitedWithError, State::Crashed),
    (State::Running, Event::StopRequested, State::Stopping),
    (State::Running, Event::ExitedCleanly, State::Stopped),
    (State::Running, Event::ExitedWithError, State::Crashed),
    (State::Stopping, Event::ExitedCleanly, State::Stopped),
    (State::Stopping, Event::ExitedWithError, State::Stopped),
];

fn state_position(state: State) -> usize {
    match state {
        State::Stopped => 0,
        State::Starting => 1,
        State::Running => 2,
        State::Stopping => 3,
        State::Crashed => 4,
    }
}

fn event_position(event: Event) -> usize {
    match event {
        Event::StartRequested => 0,
        Event::Ready => 1,
        Event::StopRequested => 2,
        Event::ExitedCleanly => 3,
        Event::ExitedWithError => 4,
    }
}

#[test]
fn the_lists_hold_every_state_and_every_event() {
    assert_eq!(State::ALL.map(state_position), [0, 1, 2, 3, 4]);
    assert_eq!(Event::ALL.map(event_position), [0, 1, 2, 3, 4]);
}

#[test]
fn every_pair_is_either_listed_or_refused() {
    for state in State::ALL {
        for event in Event::ALL {
            let listed = ACCEPTED
                .iter()
                .find(|(from, on, _)| (*from, *on) == (state, event))
                .map(|(_, _, to)| *to);
            assert_eq!(state.after(event), listed.ok_or(Refused { state, event }));
        }
    }
}

#[test]
fn a_process_starts_only_when_none_is_left() {
    for state in State::ALL {
        let starts = state.after(Event::StartRequested).is_ok();
        assert_eq!(starts, !state.has_process(), "{state:?}");
    }
}

#[test]
fn a_refusal_names_the_state_and_the_event() {
    let refused = State::Running
        .after(Event::Ready)
        .map_err(|cause| cause.to_string());
    assert_eq!(refused, Err("Running does not accept Ready".to_owned()));
}

#[test]
fn restarts_wait_longer_each_time_then_stop() {
    let policy = RestartPolicy::default();
    let delays: Vec<_> = (0..=4).map(|crashes| policy.delay_after(crashes)).collect();
    let seconds = |count| Some(Duration::from_secs(count));
    assert_eq!(delays, [None, seconds(10), seconds(20), seconds(40), None]);
}

#[test]
fn a_long_series_of_crashes_never_overflows() {
    let policy = RestartPolicy {
        attempts: u32::MAX,
        ..RestartPolicy::default()
    };
    for crashes in [6, 32, 33, 34, u32::MAX] {
        assert_eq!(
            policy.delay_after(crashes),
            Some(policy.longest_delay),
            "{crashes}"
        );
    }
}
