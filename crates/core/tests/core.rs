use proptest::prelude::*;
use tomito_core::*;

const MINUTE: u64 = 60_000;

fn settings(change: impl FnOnce(&mut Settings)) -> Settings {
    let mut settings = Settings::default();
    change(&mut settings);
    settings
}

/// Runs the current phase to its end and returns the time.
fn finish(timer: &mut Timer, now: u64, s: &Settings) -> u64 {
    timer.start(now);
    let end = now + timer.remaining_ms(now);
    assert!(timer.tick(end, s).is_some());
    end
}

#[test]
fn every_fourth_completed_session_earns_a_long_break() {
    let s = Settings::default();
    let (mut timer, mut now) = (Timer::new(&s), 0);
    for n in 1..=8 {
        now = finish(&mut timer, now, &s);
        let expected = if n % 4 == 0 { Phase::LongBreak } else { Phase::ShortBreak };
        assert_eq!((timer.phase(), timer.completed()), (expected, n));
        now = finish(&mut timer, now, &s);
        assert_eq!(timer.phase(), Phase::Session);
    }
}

#[test]
fn skipping_a_session_never_gives_a_long_break() {
    let s = Settings::default();
    let mut timer = Timer::new(&s);
    timer.skip(0, &s);
    assert_eq!((timer.phase(), timer.completed()), (Phase::ShortBreak, 0));
    let mut now = 0;
    timer.skip(now, &s);
    for _ in 0..4 {
        now = finish(&mut timer, now, &s);
        timer.skip(now, &s);
    }
    assert_eq!((timer.phase(), timer.completed()), (Phase::Session, 4));
    timer.skip(now, &s);
    assert_eq!(timer.phase(), Phase::ShortBreak);
}

#[test]
fn a_change_of_duration_keeps_the_progress_of_a_paused_phase() {
    let mut s = Settings::default();
    let mut timer = Timer::new(&s);
    timer.start(0);
    timer.pause(5 * MINUTE);
    s.set_quantity(Quantity::SessionMinutes, 50);
    timer.settings_changed(&s);
    assert_eq!(timer.remaining_ms(0), 20 * MINUTE);
    assert_eq!(timer.snapshot(0).total_ms, 25 * MINUTE);
    timer.stop(&s);
    assert_eq!(timer.remaining_ms(0), 50 * MINUTE);
    s.set_quantity(Quantity::SessionMinutes, 10);
    timer.settings_changed(&s);
    assert_eq!(timer.remaining_ms(0), 10 * MINUTE);
}

#[test]
fn late_ticks_do_not_delay_the_end() {
    let s = Settings::default();
    let mut timer = Timer::new(&s);
    timer.start(0);
    assert_eq!(timer.tick(10 * MINUTE + 700, &s), None);
    assert_eq!(timer.seconds_left(10 * MINUTE + 700), 15 * 60);
    assert_eq!(timer.tick(90 * MINUTE, &s), Some(Phase::Session));
    assert_eq!(timer.tick(91 * MINUTE, &s), None);
}

#[test]
fn restart_keeps_running_and_stop_does_not() {
    let s = Settings::default();
    let mut timer = Timer::new(&s);
    timer.start(0);
    timer.restart(MINUTE, &s);
    assert!(timer.is_running());
    assert_eq!(timer.remaining_ms(MINUTE), 25 * MINUTE);
    timer.stop(&s);
    assert!(!timer.is_running() && !timer.snapshot(0).started);
}

#[test]
fn phases_start_by_themselves_only_when_asked() {
    let s = settings(|s| s.set_toggle(Toggle::AutoStartBreak, true));
    let mut timer = Timer::new(&s);
    let now = finish(&mut timer, 0, &s);
    assert!(timer.is_running());
    timer.tick(now + 5 * MINUTE, &s);
    assert_eq!((timer.phase(), timer.is_running()), (Phase::Session, false));
    let s = settings(|s| s.set_toggle(Toggle::BreaksEnabled, false));
    timer.skip(0, &s);
    assert_eq!(timer.phase(), Phase::Session);
}

#[test]
fn showing_the_window_wins_over_hiding_it() {
    let both = settings(|s| s.set_toggle(Toggle::HideWhenRunning, true));
    assert_eq!(WindowEffect::on_start(&both), WindowEffect::Hide);
    assert_eq!(WindowEffect::on_finish(&both, true), WindowEffect::Show);
    let hide = settings(|s| {
        s.set_toggle(Toggle::HideWhenRunning, true);
        s.set_toggle(Toggle::ShowWhenFinished, false);
    });
    assert_eq!(WindowEffect::on_finish(&hide, true), WindowEffect::Hide);
    assert_eq!(WindowEffect::on_finish(&hide, false), WindowEffect::None);
    assert_eq!(WindowEffect::on_start(&Settings::default()), WindowEffect::None);
}

#[test]
fn names_survive_a_round_trip() {
    for t in Toggle::ALL {
        assert_eq!(Toggle::from_key(t.key()), Some(t));
    }
    for q in Quantity::ALL {
        assert_eq!(Quantity::from_key(q.key()), Some(q));
    }
    for t in Theme::ALL {
        assert_eq!(Theme::from_raw(t.raw_value()), Some(t));
    }
    for a in Accent::ALL {
        assert_eq!(Accent::from_raw(a.raw_value()), Some(a));
    }
    for l in Language::ALL {
        assert_eq!(Language::from_raw(l.raw_value()), Some(l));
    }
}

#[test]
fn messages_survive_a_round_trip() {
    let snapshot = Timer::new(&Settings::default()).snapshot(0);
    for m in [ToWindows::Show(Page::About), ToWindows::HideTimer, ToWindows::Timer(snapshot)] {
        assert_eq!(decode(&encode(&m)), Some(m));
    }
    for m in [ToAgent::Act(Action::Toggle), ToAgent::SettingsChanged, ToAgent::Quit] {
        assert_eq!(decode(&encode(&m)), Some(m));
    }
}

#[test]
fn the_interface_has_the_current_texts() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/lib/texts.json");
    assert_eq!(std::fs::read_to_string(path).unwrap(), texts_json(), "see docs/commands.md");
}

proptest! {
    #[test]
    fn the_timer_never_exceeds_its_phase(steps in prop::collection::vec((0u8..7, 0u64..4_000_000), 1..80)) {
        let mut s = settings(|s| s.set_toggle(Toggle::AutoStartBreak, true));
        let (mut timer, mut now) = (Timer::new(&s), 0);
        for (action, wait) in steps {
            now += wait;
            match action {
                0 => timer.toggle(now),
                1 => timer.stop(&s),
                2 => timer.restart(now, &s),
                3 => timer.skip(now, &s),
                4 => { s.set_quantity(Quantity::SessionMinutes, (wait % 300) as i64); timer.settings_changed(&s) }
                _ => { timer.tick(now, &s); }
            }
            let snapshot = timer.snapshot(now);
            prop_assert!(snapshot.remaining_ms <= snapshot.total_ms);
            prop_assert!(snapshot.total_ms > 0);
            prop_assert_eq!(snapshot.running, timer.is_running());
        }
    }

    #[test]
    fn quantities_stay_in_range(value in any::<i64>()) {
        for q in Quantity::ALL {
            let (low, high) = q.range();
            prop_assert!((low..=high).contains(&q.clamp(value)));
        }
    }
}
