// Controller regression tests for overlapping display and system idle events.

use super::*;
use crate::power::{Change, Event, Trigger};

fn settings(trigger: Trigger) -> preferences::SleepSettings {
    preferences::SleepSettings {
        enabled: true,
        brightness_pct: 0,
        trigger,
    }
}

#[test]
fn display_mode_restores_only_after_both_wake_events_in_either_order() {
    for kind in [LightKind::FrontLed, LightKind::RearLogo] {
        for wake in [
            [Event::SystemWake, Event::DisplaysWake],
            [Event::DisplaysWake, Event::SystemWake],
        ] {
            let mut state =
                LightState::with_output(Box::new(probe(kind)), Persistence::SessionOnly);
            state.set_brightness(153);
            let settings = settings(Trigger::DisplaySleep);
            assert_eq!(
                state.handle_power_event(Event::DisplaysSleep, settings, None),
                Some(Change::Applied(true))
            );
            assert_eq!(state.brightness, 0);
            assert_eq!(
                state.handle_power_event(Event::SystemSleep, settings, None),
                None
            );
            let _ = state.handle_power_event(wake[0], settings, None);
            assert!(state.is_sleeping());
            assert_eq!(state.brightness, 0);
            assert_eq!(state.capture_preset().brightness, 153);
            assert_eq!(
                state.handle_power_event(wake[1], settings, None),
                Some(Change::Restored(true))
            );
            assert!(!state.is_sleeping());
            assert_eq!(state.brightness, 153);
            assert_eq!(
                state.handle_power_event(Event::SystemWake, settings, None),
                None
            );
            assert_eq!(
                state.handle_power_event(Event::DisplaysWake, settings, None),
                None
            );
        }
    }
}

#[test]
fn system_mode_ignores_display_events_and_restores_on_system_wake() {
    for kind in [LightKind::FrontLed, LightKind::RearLogo] {
        let mut state = LightState::with_output(Box::new(probe(kind)), Persistence::SessionOnly);
        state.set_brightness(153);
        let settings = settings(Trigger::SystemSleep);
        assert_eq!(
            state.handle_power_event(Event::DisplaysSleep, settings, None),
            None
        );
        assert_eq!(state.brightness, 153);
        assert_eq!(
            state.handle_power_event(Event::SystemSleep, settings, None),
            Some(Change::Applied(true))
        );
        assert_eq!(state.brightness, 0);
        assert_eq!(
            state.handle_power_event(Event::SystemWake, settings, Some(51)),
            Some(Change::Restored(true))
        );
        assert_eq!(state.brightness, 51);
        assert!(!state.is_sleeping());
        assert_eq!(
            state.handle_power_event(Event::DisplaysWake, settings, None),
            None
        );
        assert_eq!(state.brightness, 51);
    }
}

#[test]
fn wake_reasserts_display_brightness_without_releasing_the_override() -> io::Result<()> {
    let output = probe(LightKind::FrontLed);
    let writes = output.writes.clone();
    let mut state = LightState::with_output(Box::new(output), Persistence::SessionOnly);
    state.set_brightness(153);
    let settings = settings(Trigger::DisplaySleep);
    let _ = state.handle_power_event(Event::SystemSleep, settings, None);
    assert_eq!(
        state.handle_power_event(Event::SystemWake, settings, None),
        Some(Change::Applied(true))
    );
    assert!(state.is_sleeping());
    assert_eq!(
        *writes.lock().map_err(|_| io::Error::other("probe lock"))?,
        vec![153, 0, 0]
    );
    let _ = state.handle_power_event(Event::DisplaysWake, settings, None);
    assert_eq!(state.brightness, 153);
    Ok(())
}

#[test]
fn awake_settings_edits_do_not_preview_brightness_on_hardware() -> io::Result<()> {
    let output = probe(LightKind::FrontLed);
    let writes = output.writes.clone();
    let mut state = LightState::with_output(Box::new(output), Persistence::SessionOnly);
    assert_eq!(
        state.update_sleep_settings(settings(Trigger::DisplaySleep), None),
        None
    );
    assert_eq!(
        state.update_sleep_settings(settings(Trigger::SystemSleep), None),
        None
    );
    assert!(writes
        .lock()
        .map_err(|_| io::Error::other("probe lock"))?
        .is_empty());
    Ok(())
}

#[test]
fn disabling_or_changing_the_trigger_releases_an_active_display_override() {
    for disable in [false, true] {
        let mut state = LightState::with_output(
            Box::new(probe(LightKind::FrontLed)),
            Persistence::SessionOnly,
        );
        state.set_brightness(153);
        let _ =
            state.handle_power_event(Event::DisplaysSleep, settings(Trigger::DisplaySleep), None);
        let mut updated = settings(if disable {
            Trigger::DisplaySleep
        } else {
            Trigger::SystemSleep
        });
        updated.enabled = !disable;
        assert_eq!(
            state.update_sleep_settings(updated, None),
            Some(Change::Restored(true))
        );
        assert!(!state.is_sleeping());
        assert_eq!(state.brightness, 153);
    }
}

#[test]
fn updating_the_idle_level_preserves_the_original_manual_setting() {
    let mut state = LightState::with_output(
        Box::new(probe(LightKind::FrontLed)),
        Persistence::SessionOnly,
    );
    state.set_brightness(153);
    let mut settings = settings(Trigger::DisplaySleep);
    let _ = state.handle_power_event(Event::DisplaysSleep, settings, None);
    settings.brightness_pct = 5;
    assert_eq!(
        state.update_sleep_settings(settings, None),
        Some(Change::Applied(true))
    );
    assert_eq!(state.brightness, 13);
    assert_eq!(state.capture_preset().brightness, 153);
    let _ = state.handle_power_event(Event::DisplaysWake, settings, None);
    assert_eq!(state.brightness, 153);
}

#[test]
fn display_write_failure_is_reported_without_inventing_a_success() {
    let output = probe(LightKind::FrontLed);
    let reject = output.reject.clone();
    let mut state = LightState::with_output(Box::new(output), Persistence::SessionOnly);
    state.set_brightness(153);
    reject.store(true, Ordering::Relaxed);
    let settings = settings(Trigger::DisplaySleep);
    assert_eq!(
        state.handle_power_event(Event::DisplaysSleep, settings, None),
        Some(Change::Applied(false))
    );
    assert_eq!(state.brightness, 153);
    assert!(state.is_sleeping());
    assert!(!state.is_ready());
    reject.store(false, Ordering::Relaxed);
    let _ = state.handle_power_event(Event::DisplaysWake, settings, None);
    assert_eq!(state.brightness, 153);
    assert!(state.is_ready());
}


#[test]
fn system_wake_reasserts_current_intent_with_idle_disabled() -> io::Result<()> {
    for kind in [LightKind::FrontLed, LightKind::RearLogo] {
        for target in [None, Some(51)] {
            let output = probe(kind);
            let writes = output.writes.clone();
            let mut state = LightState::with_output(Box::new(output), Persistence::SessionOnly);
            state.set_on(false);
            state.apply_auto(target);
            writes.lock().map_err(|_| io::Error::other("probe lock"))?.clear();
            let settings = preferences::SleepSettings::default();

            for event in [Event::SystemSleep, Event::SystemWake, Event::SystemWake] {
                assert_eq!(state.handle_power_event(event, settings, target), None);
            }

            assert_eq!(
                *writes.lock().map_err(|_| io::Error::other("probe lock"))?,
                [target.unwrap_or(0)]
            );
            assert!(!state.capture_preset().is_on);
        }
    }
    Ok(())
}

#[test]
fn first_run_off_is_reapplied_at_next_launch_without_flashing() -> io::Result<()> {
    for kind in [LightKind::FrontLed, LightKind::RearLogo] {
        let saved = preferences::Preset {
            brightness: 128,
            is_on: true,
            effect: Some(Effect::Pulse),
        };
        let mut initial = LightState::with_output(Box::new(probe(kind)), Persistence::SessionOnly);
        initial.restore_startup(Some(saved), true);
        let saved = initial.capture_preset();
        assert_eq!(saved.brightness, 128);
        assert!(!saved.is_on);
        assert!(saved.effect.is_none());

        let output = probe(kind);
        let writes = output.writes.clone();
        let mut reopened = LightState::with_output(Box::new(output), Persistence::SessionOnly);
        reopened.restore_startup(Some(saved), false);
        assert_eq!(
            *writes.lock().map_err(|_| io::Error::other("probe lock"))?,
            [0]
        );
    }
    Ok(())
}

#[test]
fn system_wake_leaves_an_untouched_output_under_system_control() -> io::Result<()> {
    for kind in [LightKind::FrontLed, LightKind::RearLogo] {
        let output = probe(kind);
        let writes = output.writes.clone();
        let mut state = LightState::with_output(Box::new(output), Persistence::SessionOnly);
        let settings = preferences::SleepSettings::default();

        assert_eq!(state.handle_power_event(Event::SystemSleep, settings, None), None);
        assert_eq!(state.handle_power_event(Event::SystemWake, settings, None), None);
        assert!(writes.lock().map_err(|_| io::Error::other("probe lock"))?.is_empty());
    }
    Ok(())
}
