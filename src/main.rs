//! `LuxMini` menu-bar app entry point: detect the Mac model, build the `AppKit` tray UI, restore last state, run the `NSApplication` loop.

mod api;
mod auth;
mod compat;
mod effects;
mod helper;
mod helper_protocol;
mod i18n;
mod journey;
mod launch_at_login;
mod light;
mod location;
mod onboarding;
mod output;
mod power;
mod preferences;
mod product_metrics;
mod profile;
mod schedule;
#[cfg(feature = "setapp")]
mod setapp;
mod simulator;
#[cfg(all(feature = "direct", not(feature = "field-test")))]
mod sparkle;
mod startup;
mod sun;
mod telemetry;
mod ui;
mod welcome;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

use light::{with_state, LightState, STATE};

#[cfg(all(feature = "direct", feature = "setapp"))]
compile_error!("the direct and setapp distribution features are mutually exclusive");

#[cfg(not(any(feature = "direct", feature = "setapp")))]
compile_error!("enable either the direct or setapp distribution feature");

#[cfg(all(feature = "field-test", not(feature = "direct")))]
compile_error!("the field-test feature requires the direct distribution feature");

const fn should_run_setup(eligible: bool, verified: bool, must_recheck: bool) -> bool {
    eligible && (!verified || must_recheck)
}

#[allow(clippy::too_many_lines)] // Debug preview modes are kept close to app startup.
fn main() {
    let Some(mtm) = MainThreadMarker::new() else {
        eprintln!("LuxMini must start on the main thread");
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    ui::application_menu::install(mtm);
    let handler = ui::handler::Handler::new(mtm);
    // Install before modal setup: a native Quit must also close a setup session.
    // SAFETY: Handler implements the application delegate selectors and remains
    // owned by this function, then by app_handle, for the application's lifetime.
    unsafe {
        let _: () = objc2::msg_send![&app, setDelegate: &*handler];
    }

    if let Some(kind) = simulator::requested_kind() {
        simulator::run(mtm, kind);
        return;
    }

    #[cfg(all(debug_assertions, feature = "direct", not(feature = "field-test")))]
    if std::env::var_os("LUXMINI_CHECK_SPARKLE_LOAD").is_some() {
        println!("sparkle_framework_loads={}", sparkle::framework_loads());
        return;
    }

    #[cfg(debug_assertions)]
    if std::env::var_os("LUXMINI_PREVIEW_WELCOME").is_some() {
        welcome::preview(mtm);
        return;
    }

    if std::env::var_os("LUXMINI_CHECK_IDLE_SETTINGS").is_some() {
        #[cfg(debug_assertions)]
        if let Err(error) = ui::idle_test::run(mtm) {
            eprintln!("idle settings check failed: {error}");
            std::process::exit(2);
        }
        #[cfg(not(debug_assertions))]
        eprintln!("idle settings checks require a debug build");
        return;
    }

    if std::env::var_os("LUXMINI_CHECK_SETTINGS_REOPEN").is_some() {
        #[cfg(debug_assertions)]
        if let Err(error) = ui::settings::check_reopen(mtm) {
            eprintln!("settings reopen check failed: {error}");
            std::process::exit(2);
        }
        #[cfg(not(debug_assertions))]
        eprintln!("settings reopen checks require a debug build");
        return;
    }

    #[cfg(debug_assertions)]
    if std::env::var_os("LUXMINI_CHECK_SAVE_HIT_TEST").is_some() {
        let handler = ui::handler::Handler::new(mtm);
        ui::settings::open(&handler, mtm);
        println!(
            "apply_automation_hit={}",
            ui::settings::save_receives_pointer_hits(&handler, 1)
        );
        return;
    }

    #[cfg(debug_assertions)]
    if let Some(directory) = std::env::var_os("LUXMINI_PREVIEW_SETTINGS_EXPORT") {
        let handler = ui::handler::Handler::new(mtm);
        ui::settings::open(&handler, mtm);
        let directory = std::path::PathBuf::from(directory);
        if let Err(error) = ui::settings::export_previews(&handler, &directory) {
            eprintln!("settings preview export failed: {error}");
        }
        return;
    }

    #[cfg(debug_assertions)]
    if std::env::var_os("LUXMINI_PREVIEW_SETTINGS_SHOW").is_some() {
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        let handler = ui::handler::Handler::new(mtm);
        ui::settings::open(&handler, mtm);
        app.run();
        return;
    }

    #[cfg(debug_assertions)]
    if std::env::var_os("LUXMINI_PREVIEW_DIAGNOSTICS_CONSENT").is_some() {
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        product_metrics::preview_consent(mtm);
        return;
    }

    // Test configurations must fail closed in release builds as well. Never
    // fall through to model discovery or hardware startup from this harness.
    if std::env::var_os("LUXMINI_DIAGNOSTICS_TEST_CONFIG").is_some() {
        #[cfg(debug_assertions)]
        {
            app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
            if let Err(error) = product_metrics::test_support::run(mtm) {
                eprintln!("diagnostics test failed: {error}");
                std::process::exit(2);
            }
            return;
        }
        #[cfg(not(debug_assertions))]
        {
            eprintln!("diagnostics tests require a debug build");
            return;
        }
    }

    #[cfg(debug_assertions)]
    if std::env::var_os("LUXMINI_PREVIEW_STARTUP").is_some() {
        startup::preview(mtm);
        return;
    }

    let model = compat::get_mac_model();
    eprintln!("detected Mac model: {model}");
    let existing_install = preferences::setup_verified_for(&model)
        || preferences::setup_pending_for(&model)
        || preferences::load_last_state().is_some()
        || preferences::product_metrics_state().is_some();
    let pending = compat::is_pending(&model);
    let supported = compat::is_supported(&model);
    let device = output::detect_device();
    let has_logo = device.kind == output::LightKind::RearLogo;
    product_metrics::offer_consent(mtm, existing_install);
    let _metrics_session = product_metrics::begin_session(device);
    if !has_logo && !pending && !supported && !compat::show_unsupported_alert(mtm, &model) {
        product_metrics::record(journey::Stage::UnsupportedCancelled);
        return;
    }
    telemetry::note_launch(&model);

    let needs_validation = pending
        && !(preferences::profile_validated_for(&model)
            && profile::DeviceProfile::load_cached().is_some());
    let initial_state = if has_logo {
        LightState::open(device)
    } else if should_run_setup(
        supported || pending,
        preferences::setup_verified_for(&model),
        preferences::setup_pending_for(&model) || needs_validation,
    ) {
        let Some(state) = welcome::run(mtm, &model, pending) else {
            return;
        };
        state
    } else {
        let state = LightState::open(device);
        if (supported || pending) && !state.is_ready() {
            eprintln!("LED control unavailable; reopening setup");
            let Some(recovered) = welcome::run(mtm, &model, pending) else {
                return;
            };
            recovered
        } else {
            state
        }
    };

    let choices = if initial_state.is_ready() {
        startup::offer_if_needed(mtm, existing_install)
    } else {
        startup::LightChoices::default()
    };

    product_metrics::record(if initial_state.is_ready() {
        journey::Stage::ControlReady
    } else {
        journey::Stage::ControlUnavailable
    });
    match STATE.lock() {
        Ok(mut state) => *state = Some(initial_state),
        Err(err) => {
            eprintln!("LED state lock poisoned at startup: {err}");
            return;
        }
    }
    let app_handle = ui::build_app(mtm, handler);
    let last = preferences::load_last_state();
    if choices.turn_off || last.is_some() {
        let failed = with_state(|state| {
            state.restore_startup(last, choices.turn_off);
            state.control_failed()
        });
        if choices.turn_off && failed == Some(true) {
            product_metrics::record(journey::Stage::StartupLightFailed);
        }
        app_handle.handler.refresh_ui();
    }
    if choices.hide_icon {
        preferences::save_hide_icon(true);
    }
    if preferences::load_hide_icon() {
        app_handle.handler.set_icon_hidden(true);
    }
    app_handle.handler.show_control_error_if_any();

    // Restored last-state is applied first; the scheduler (if a rule is active)
    // then immediately re-asserts the correct value for the current time.
    if preferences::load_autodim().enabled {
        schedule::start();
    }

    let _output_feedback_timer = app_handle.handler.start_output_feedback_timer();
    light::start_output_monitor();

    #[cfg(all(feature = "direct", not(feature = "field-test")))]
    sparkle::init();
    #[cfg(feature = "setapp")]
    setapp::init();

    // Optional local control API (opt-in via `api.enabled`, localhost only).
    api::maybe_start();

    app.run();
    light::shutdown();
}

#[cfg(test)]
mod setup_tests {
    use super::should_run_setup;

    #[test]
    fn existing_install_without_setup_verification_runs_setup() {
        assert!(should_run_setup(true, false, false));
    }

    #[test]
    fn verified_install_starts_normally_unless_setup_was_interrupted() {
        assert!(!should_run_setup(true, true, false));
        assert!(should_run_setup(true, true, true));
    }

    #[test]
    fn pending_model_requires_visual_validation() {
        assert!(should_run_setup(true, true, true));
        assert!(!should_run_setup(false, false, true));
    }
}
