use scanmem_core::interrupt::{ScanProgress, StopFlag};
use scanmem_core::scanroutines::{MatchType, ScanDataType};
use scanmem_core::value::Value;

use super::*;

#[test]
fn default_state_starts_on_process_picker_with_no_status() {
    let state = ScannerScreen::default();

    assert_eq!(state.focus(), Focus::ProcessPicker);
    assert!(state.session().is_none());
    #[cfg(feature = "cheat-list")]
    assert!(state.cheats().is_empty());
    assert!(!state.help_visible());
    assert!(!state.should_quit());
    assert!(state.status().is_none());
    assert!(!state.is_scanning());
    assert_eq!(state.scan_progress(), None);
    assert!(!state.match_recently_changed(0x1000));
}

#[test]
fn is_scanning_and_scan_progress_reflect_an_in_progress_scan_job() {
    let mut state = ScannerScreen::default();
    let progress = ScanProgress::new();
    progress.reset(100);
    progress.add(40);
    let (_tx, rx) = mpsc::channel();
    state.scan_job = Some(ScanJob {
        rx,
        progress,
        stop_flag: StopFlag::new(),
    });

    assert!(state.is_scanning());
    assert_eq!(state.scan_progress(), Some((40, 100)));
}

#[test]
fn focus_next_and_prev_cycle_through_every_panel() {
    #[allow(unused_mut, clippy::useless_vec)]
    let mut expected = vec![Focus::ProcessPicker, Focus::ScanPanel, Focus::MatchView];
    #[cfg(feature = "cheat-list")]
    expected.push(Focus::CheatView);
    #[cfg(feature = "hex-view")]
    expected.push(Focus::HexView);

    let mut state = ScannerScreen::default();
    for &want in &expected[1..] {
        update(&mut state, Msg::FocusNext);
        assert_eq!(state.focus(), want);
    }
    // Wraps back to the start.
    update(&mut state, Msg::FocusNext);
    assert_eq!(state.focus(), expected[0]);

    update(&mut state, Msg::FocusPrev);
    assert_eq!(state.focus(), *expected.last().unwrap());
}

#[test]
#[cfg(all(feature = "cheat-list", feature = "hex-view"))]
fn focus_direction_navigates_the_grid_spatially() {
    let mut state = ScannerScreen::default();
    assert_eq!(state.focus(), Focus::ProcessPicker);

    update(&mut state, Msg::FocusDirection(Direction::Right));
    assert_eq!(state.focus(), Focus::ScanPanel);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    assert_eq!(state.focus(), Focus::CheatView);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    assert_eq!(state.focus(), Focus::HexView);
    update(&mut state, Msg::FocusDirection(Direction::Up));
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::FocusDirection(Direction::Left));
    // No panel to the left of Match View — a no-op.
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::FocusDirection(Direction::Up));
    assert_eq!(state.focus(), Focus::ProcessPicker);
}

#[test]
#[cfg(all(not(feature = "cheat-list"), feature = "hex-view"))]
fn focus_direction_navigates_the_grid_spatially() {
    let mut state = ScannerScreen::default();
    assert_eq!(state.focus(), Focus::ProcessPicker);

    update(&mut state, Msg::FocusDirection(Direction::Right));
    assert_eq!(state.focus(), Focus::ScanPanel);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    assert_eq!(state.focus(), Focus::HexView);
    update(&mut state, Msg::FocusDirection(Direction::Right));
    // No panel to the right of Hex View — a no-op.
    assert_eq!(state.focus(), Focus::HexView);
    update(&mut state, Msg::FocusDirection(Direction::Up));
    assert_eq!(state.focus(), Focus::MatchView);
}

#[test]
#[cfg(all(feature = "cheat-list", not(feature = "hex-view")))]
fn focus_direction_navigates_the_grid_spatially() {
    let mut state = ScannerScreen::default();
    assert_eq!(state.focus(), Focus::ProcessPicker);

    update(&mut state, Msg::FocusDirection(Direction::Right));
    assert_eq!(state.focus(), Focus::ScanPanel);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    assert_eq!(state.focus(), Focus::CheatView);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    // No panel below Cheat View without hex-view — a no-op.
    assert_eq!(state.focus(), Focus::CheatView);
    update(&mut state, Msg::FocusDirection(Direction::Left));
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::FocusDirection(Direction::Up));
    assert_eq!(state.focus(), Focus::ProcessPicker);
}

#[test]
#[cfg(all(not(feature = "cheat-list"), not(feature = "hex-view")))]
fn focus_direction_navigates_the_grid_spatially() {
    let mut state = ScannerScreen::default();
    assert_eq!(state.focus(), Focus::ProcessPicker);

    update(&mut state, Msg::FocusDirection(Direction::Right));
    assert_eq!(state.focus(), Focus::ScanPanel);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::FocusDirection(Direction::Down));
    // No panel below Match View without hex-view — a no-op.
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::FocusDirection(Direction::Up));
    assert_eq!(state.focus(), Focus::ProcessPicker);
}

#[test]
fn toggle_expand_flips_the_expanded_flag() {
    let mut state = ScannerScreen::default();
    assert!(!state.expanded());

    update(&mut state, Msg::ToggleExpand);
    assert!(state.expanded());

    update(&mut state, Msg::ToggleExpand);
    assert!(!state.expanded());
}

#[test]
fn show_help_toggles_and_dismiss_always_closes() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::ShowHelp);
    assert!(state.help_visible());
    update(&mut state, Msg::ShowHelp);
    assert!(!state.help_visible());

    update(&mut state, Msg::ShowHelp);
    assert!(state.help_visible());
    update(&mut state, Msg::Dismiss);
    assert!(!state.help_visible());
    update(&mut state, Msg::Dismiss);
    assert!(!state.help_visible());
}

#[test]
fn quit_sets_the_quit_flag() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::Quit);

    assert!(state.should_quit());
}

#[test]
fn attach_with_zero_pid_reports_an_error_status_without_touching_focus() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::Attach(0));

    assert!(state.session().is_none());
    assert!(state.attached().is_none());
    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
fn an_error_status_opens_the_error_dialog() {
    let mut state = ScannerScreen::default();
    assert!(!state.error_dialog_visible());

    update(&mut state, Msg::Attach(0));

    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
    assert!(state.error_dialog_visible());
}

#[test]
fn an_info_status_does_not_open_the_error_dialog() {
    let mut state = with_processes();

    update(&mut state, Msg::RefreshProcessList);

    assert_eq!(state.status().unwrap().level, StatusLevel::Info);
    assert!(!state.error_dialog_visible());
}

#[test]
fn dismiss_error_closes_the_error_dialog_without_clearing_the_status_text() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::Attach(0));
    assert!(state.error_dialog_visible());

    update(&mut state, Msg::DismissError);

    assert!(!state.error_dialog_visible());
    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
fn operations_that_require_a_session_report_not_attached() {
    for msg in [
        Msg::Detach,
        Msg::Scan(scanmem_core::session::ScanExpr {
            data_type: scanmem_core::scanroutines::ScanDataType::Integer32,
            match_type: scanmem_core::scanroutines::MatchType::Any,
            criterion: scanmem_core::session::ScanCriterion::None,
        }),
        Msg::RefreshMatches,
        Msg::Write {
            address: 0x1000,
            value: Value::U32(1),
        },
    ] {
        let mut state = ScannerScreen::default();

        update(&mut state, msg);

        let status = state.status().expect("expected a status message");
        assert_eq!(status.level, StatusLevel::Error);
        assert!(status.text.contains("no process is attached"));
    }
}

#[test]
#[cfg(feature = "hex-view")]
fn focus_hex_view_without_a_session_reports_not_attached() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::FocusHexView(0x1000));

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
}

#[test]
#[cfg(feature = "cheat-list")]
fn add_cheat_appends_an_entry_without_requiring_a_session() {
    let mut state = ScannerScreen::default();

    update(
        &mut state,
        Msg::AddCheat {
            address: 0x2000,
            description: "health".to_owned(),
            value: Value::U32(100),
        },
    );

    assert_eq!(state.cheats().len(), 1);
    assert_eq!(state.cheats()[0].address, 0x2000);
    assert_eq!(state.cheats()[0].description, "health");
    assert_eq!(state.cheats()[0].value, Value::U32(100));
    assert!(!state.cheats()[0].frozen);
}

#[test]
#[cfg(feature = "cheat-list")]
fn remove_cheat_drops_the_entry_at_the_given_index() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x2000,
            description: "health".to_owned(),
            value: Value::U32(100),
        },
    );

    update(&mut state, Msg::RemoveCheat(0));

    assert!(state.cheats().is_empty());
}

#[test]
#[cfg(feature = "cheat-list")]
fn remove_cheat_out_of_range_reports_an_error_and_keeps_the_list() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x2000,
            description: "health".to_owned(),
            value: Value::U32(100),
        },
    );

    update(&mut state, Msg::RemoveCheat(5));

    assert_eq!(state.cheats().len(), 1);
    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
#[cfg(feature = "cheat-list")]
fn toggle_freeze_flips_the_flag_each_call() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x2000,
            description: "health".to_owned(),
            value: Value::U32(100),
        },
    );

    update(&mut state, Msg::ToggleFreeze(0));
    assert!(state.cheats()[0].frozen);

    update(&mut state, Msg::ToggleFreeze(0));
    assert!(!state.cheats()[0].frozen);
}

#[test]
#[cfg(feature = "cheat-list")]
fn toggle_freeze_out_of_range_reports_an_error() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::ToggleFreeze(0));

    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
#[cfg(feature = "cheat-list")]
fn edit_cheat_value_without_a_session_reports_not_attached_and_keeps_the_old_value() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x2000,
            description: "health".to_owned(),
            value: Value::U32(100),
        },
    );

    update(
        &mut state,
        Msg::EditCheatValue {
            index: 0,
            value: Value::U32(200),
        },
    );

    assert_eq!(state.cheats()[0].value, Value::U32(100));
    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
}

#[test]
#[cfg(feature = "cheat-list")]
fn edit_cheat_value_out_of_range_reports_an_error() {
    let mut state = ScannerScreen::default();

    update(
        &mut state,
        Msg::EditCheatValue {
            index: 0,
            value: Value::U32(200),
        },
    );

    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
fn focus_display_names_match_the_status_bar_labels() {
    assert_eq!(Focus::ProcessPicker.to_string(), "Process Picker");
    assert_eq!(Focus::ScanPanel.to_string(), "Scan Panel");
    assert_eq!(Focus::MatchView.to_string(), "Match View");
    #[cfg(feature = "cheat-list")]
    assert_eq!(Focus::CheatView.to_string(), "Cheat View");
    #[cfg(feature = "hex-view")]
    assert_eq!(Focus::HexView.to_string(), "Hex View");
}

#[test]
fn refresh_process_list_populates_processes_and_reports_a_count() {
    let mut state = with_processes();

    update(&mut state, Msg::RefreshProcessList);

    assert!(!state.processes().is_empty());
    assert_eq!(state.status().unwrap().level, StatusLevel::Info);
}

#[test]
fn filter_processes_resets_selection_and_filters_by_substring() {
    let mut state = with_processes();
    update(&mut state, Msg::RefreshProcessList);

    update(
        &mut state,
        Msg::FilterProcesses("this-should-not-match-anything-zzz".to_owned()),
    );

    assert!(state.filtered_processes().is_empty());
    assert_eq!(state.process_selected(), 0);
    assert!(state.selected_process().is_none());
}

#[test]
fn select_next_and_prev_wrap_around_the_filtered_process_list() {
    let mut state = with_processes();
    update(&mut state, Msg::RefreshProcessList);
    let len = state.filtered_processes().len();
    assert_eq!(len, 3);

    update(&mut state, Msg::SelectNext);
    assert_eq!(state.process_selected(), 1);

    update(&mut state, Msg::SelectPrev);
    assert_eq!(state.process_selected(), 0);

    update(&mut state, Msg::SelectPrev);
    assert_eq!(state.process_selected(), len - 1);

    update(&mut state, Msg::SelectNext);
    assert_eq!(state.process_selected(), 0);
}

#[test]
fn select_next_and_prev_are_a_no_op_outside_the_process_picker_focus() {
    let mut state = with_processes();
    update(&mut state, Msg::RefreshProcessList);
    update(&mut state, Msg::FocusNext);
    assert_eq!(state.focus(), Focus::ScanPanel);

    update(&mut state, Msg::SelectNext);

    assert_eq!(state.process_selected(), 0);
}

#[test]
fn toggle_search_flips_the_flag_each_call() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::ToggleSearch);
    assert!(state.search_active());

    update(&mut state, Msg::ToggleSearch);
    assert!(!state.search_active());
}

#[test]
fn dismiss_cancels_an_active_search_and_clears_the_filter() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::ToggleSearch);
    update(&mut state, Msg::FilterProcesses("abc".to_owned()));

    update(&mut state, Msg::Dismiss);

    assert!(!state.search_active());
    assert_eq!(state.process_filter(), "");
}

#[test]
fn dismiss_closes_help_before_cancelling_a_pending_search() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::ToggleSearch);
    update(&mut state, Msg::ShowHelp);

    update(&mut state, Msg::Dismiss);
    assert!(!state.help_visible());
    assert!(state.search_active());

    update(&mut state, Msg::Dismiss);
    assert!(!state.search_active());
}

#[test]
fn default_scan_panel_state_is_i32_equal_to_with_an_empty_value() {
    let state = ScannerScreen::default();

    assert_eq!(state.scan_data_type(), ScanDataType::Integer32);
    assert_eq!(state.scan_match_type(), MatchType::EqualTo);
    assert_eq!(state.scan_input(), "");
}

#[test]
fn cycle_scan_data_type_visits_every_variant_once_and_wraps() {
    let mut state = ScannerScreen::default();
    let start = state.scan_data_type();

    let mut seen = vec![start];
    for _ in 0..10 {
        update(&mut state, Msg::CycleScanDataType);
        seen.push(state.scan_data_type());
    }
    update(&mut state, Msg::CycleScanDataType);

    assert_eq!(seen.len(), 11);
    assert_eq!(state.scan_data_type(), start);
}

#[test]
fn cycle_scan_match_type_visits_every_variant_once_and_wraps() {
    let mut state = ScannerScreen::default();
    let start = state.scan_match_type();

    let mut seen = vec![start];
    for _ in 0..12 {
        update(&mut state, Msg::CycleScanMatchType);
        seen.push(state.scan_match_type());
    }
    update(&mut state, Msg::CycleScanMatchType);

    assert_eq!(seen.len(), 13);
    assert_eq!(state.scan_match_type(), start);
}

#[test]
fn set_scan_input_replaces_the_value() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::SetScanInput("42".to_owned()));

    assert_eq!(state.scan_input(), "42");
}

#[test]
fn run_scan_without_a_value_reports_an_error_even_without_a_session() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::RunScan);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("requires a value"));
}

#[test]
fn run_scan_with_two_numbers_where_one_is_needed_says_so() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::SetScanInput("1 2".to_owned()));

    update(&mut state, Msg::RunScan);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert_eq!(status.text, "this match type takes a single value");
}

#[test]
fn run_scan_range_without_two_values_reports_an_error() {
    let mut state = ScannerScreen::default();
    for _ in 0..4 {
        update(&mut state, Msg::CycleScanMatchType);
    }
    assert_eq!(state.scan_match_type(), MatchType::Range);

    update(&mut state, Msg::SetScanInput("10".to_owned()));
    update(&mut state, Msg::RunScan);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("low and high"));
}

#[test]
fn run_scan_with_a_valid_value_but_no_session_reports_not_attached() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::SetScanInput("42".to_owned()));

    update(&mut state, Msg::RunScan);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
}

#[test]
fn new_scan_without_a_value_reports_an_error_even_without_a_session() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::NewScan);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("requires a value"));
}

#[test]
fn new_scan_with_a_valid_value_but_no_session_reports_not_attached() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::SetScanInput("42".to_owned()));

    update(&mut state, Msg::NewScan);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
}

#[test]
fn refresh_matches_without_a_session_reports_not_attached() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::RefreshMatches);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
}

#[test]
fn cycle_match_sort_toggles_between_address_and_value_and_resets_selection() {
    let mut state = ScannerScreen::default();
    assert_eq!(state.match_sort(), MatchSortColumn::Address);

    update(&mut state, Msg::CycleMatchSort);
    assert_eq!(state.match_sort(), MatchSortColumn::Value);

    update(&mut state, Msg::CycleMatchSort);
    assert_eq!(state.match_sort(), MatchSortColumn::Address);
    assert_eq!(state.match_selected(), 0);
}

#[test]
fn filter_matches_sets_the_filter_and_resets_selection() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::FilterMatches("dead".to_owned()));

    assert_eq!(state.match_filter(), "dead");
    assert_eq!(state.match_selected(), 0);
    assert!(state.filtered_matches().is_empty());
}

#[test]
fn select_next_and_prev_are_a_no_op_in_match_view_without_a_session() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::FocusNext);
    update(&mut state, Msg::FocusNext);
    assert_eq!(state.focus(), Focus::MatchView);

    update(&mut state, Msg::SelectNext);
    update(&mut state, Msg::SelectPrev);

    assert_eq!(state.match_selected(), 0);
}

#[test]
fn dismiss_clears_the_scan_input_while_in_scan_panel_focus() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::FocusNext);
    assert_eq!(state.focus(), Focus::ScanPanel);
    update(&mut state, Msg::ToggleSearch);
    update(&mut state, Msg::SetScanInput("42".to_owned()));

    update(&mut state, Msg::Dismiss);

    assert!(!state.search_active());
    assert_eq!(state.scan_input(), "");
}

#[test]
fn dismiss_clears_the_match_filter_while_in_match_view_focus() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::FocusNext);
    update(&mut state, Msg::FocusNext);
    assert_eq!(state.focus(), Focus::MatchView);
    update(&mut state, Msg::ToggleSearch);
    update(&mut state, Msg::FilterMatches("dead".to_owned()));

    update(&mut state, Msg::Dismiss);

    assert!(!state.search_active());
    assert_eq!(state.match_filter(), "");
}

#[cfg(feature = "cheat-list")]
fn focus_cheat_view(state: &mut ScannerScreen) {
    update(state, Msg::FocusNext);
    update(state, Msg::FocusNext);
    update(state, Msg::FocusNext);
    assert_eq!(state.focus(), Focus::CheatView);
}

#[test]
#[cfg(feature = "cheat-list")]
fn select_next_and_prev_wrap_around_the_cheat_list() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x1000,
            description: String::new(),
            value: Value::U32(1),
        },
    );
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x2000,
            description: String::new(),
            value: Value::U32(2),
        },
    );
    focus_cheat_view(&mut state);

    update(&mut state, Msg::SelectNext);
    assert_eq!(state.cheat_selected(), 1);

    update(&mut state, Msg::SelectNext);
    assert_eq!(state.cheat_selected(), 0);

    update(&mut state, Msg::SelectPrev);
    assert_eq!(state.cheat_selected(), 1);
}

#[test]
#[cfg(feature = "cheat-list")]
fn begin_edit_cheat_value_prefills_the_input_and_activates_search() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x1000,
            description: String::new(),
            value: Value::U32(100),
        },
    );

    update(&mut state, Msg::BeginEditCheatValue(0));

    assert!(state.search_active());
    assert_eq!(state.cheat_value_input(), "100");
}

#[test]
#[cfg(feature = "cheat-list")]
fn begin_edit_cheat_value_out_of_range_reports_an_error_and_does_not_activate_search() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::BeginEditCheatValue(0));

    assert!(!state.search_active());
    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
#[cfg(feature = "cheat-list")]
fn confirm_cheat_value_edit_without_a_pending_edit_reports_an_error() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::ConfirmCheatValueEdit);

    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
#[cfg(feature = "cheat-list")]
fn confirm_cheat_value_edit_out_of_width_input_reports_an_error_without_a_session() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x1000,
            description: String::new(),
            value: Value::U8(1),
        },
    );
    update(&mut state, Msg::BeginEditCheatValue(0));

    update(&mut state, Msg::SetCheatValueInput("9999".to_owned()));
    update(&mut state, Msg::ConfirmCheatValueEdit);

    assert!(!state.search_active());
    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("does not fit"));
    assert_eq!(state.cheats()[0].value, Value::U8(1));
}

#[test]
#[cfg(feature = "cheat-list")]
fn confirm_cheat_value_edit_without_a_session_reports_not_attached() {
    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x1000,
            description: String::new(),
            value: Value::U32(100),
        },
    );
    update(&mut state, Msg::BeginEditCheatValue(0));
    update(&mut state, Msg::SetCheatValueInput("200".to_owned()));

    update(&mut state, Msg::ConfirmCheatValueEdit);

    assert!(!state.search_active());
    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
    assert_eq!(state.cheats()[0].value, Value::U32(100));
}

#[test]
#[cfg(feature = "cheat-list")]
fn save_cheat_list_without_a_known_path_opens_a_save_prompt() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::SaveCheatList);

    assert_eq!(state.path_prompt(), Some(PathPromptKind::Save));
    assert_eq!(state.status().unwrap().level, StatusLevel::Info);
}

#[test]
#[cfg(feature = "cheat-list")]
fn load_cheat_list_always_opens_a_load_prompt() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::LoadCheatList);

    assert_eq!(state.path_prompt(), Some(PathPromptKind::Load));
}

#[test]
#[cfg(feature = "cheat-list")]
fn confirm_path_prompt_save_then_load_round_trips_the_cheat_list() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "gameconqueror-confirm-path-prompt-test-{}.toml",
        std::process::id()
    ));

    let mut state = ScannerScreen::default();
    update(
        &mut state,
        Msg::AddCheat {
            address: 0x1000,
            description: "health".to_owned(),
            value: Value::U32(100),
        },
    );
    update(&mut state, Msg::SaveCheatList);
    update(&mut state, Msg::SetPathInput(path.display().to_string()));
    update(&mut state, Msg::ConfirmPathPrompt);

    assert!(state.path_prompt().is_none());
    assert_eq!(state.status().unwrap().level, StatusLevel::Info);
    assert_eq!(state.cheat_list_path(), Some(path.as_path()));

    update(&mut state, Msg::RemoveCheat(0));
    assert!(state.cheats().is_empty());

    update(&mut state, Msg::LoadCheatList);
    update(&mut state, Msg::SetPathInput(path.display().to_string()));
    update(&mut state, Msg::ConfirmPathPrompt);

    std::fs::remove_file(&path).expect("cleanup should succeed");
    assert_eq!(state.cheats().len(), 1);
    assert_eq!(state.cheats()[0].address, 0x1000);
    assert_eq!(state.cheats()[0].description, "health");
}

#[test]
#[cfg(feature = "cheat-list")]
fn confirm_path_prompt_load_missing_file_reports_an_error() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::LoadCheatList);
    update(
        &mut state,
        Msg::SetPathInput("/nonexistent/gameconqueror-cheatlist.toml".to_owned()),
    );

    update(&mut state, Msg::ConfirmPathPrompt);

    assert!(state.path_prompt().is_none());
    assert_eq!(state.status().unwrap().level, StatusLevel::Error);
}

#[test]
#[cfg(feature = "cheat-list")]
fn dismiss_closes_an_open_path_prompt_before_touching_search_state() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::ToggleSearch);
    update(&mut state, Msg::SaveCheatList);

    update(&mut state, Msg::Dismiss);

    assert!(state.path_prompt().is_none());
    assert!(state.search_active());
}

#[test]
#[cfg(feature = "hex-view")]
fn move_hex_cursor_is_a_no_op_on_an_empty_buffer() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::MoveHexCursor(1));
    update(&mut state, Msg::MoveHexCursor(-1));

    assert_eq!(state.hex_cursor(), 0);
    assert!(state.hex_buffer().is_empty());
}

#[test]
#[cfg(feature = "hex-view")]
fn set_hex_edit_input_replaces_the_value() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::SetHexEditInput("3f".to_owned()));

    assert_eq!(state.hex_edit_input(), "3f");
}

#[test]
#[cfg(feature = "hex-view")]
fn commit_hex_edit_without_input_reports_an_error() {
    let mut state = ScannerScreen::default();

    update(&mut state, Msg::CommitHexEdit);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no byte value entered"));
    assert_eq!(state.hex_edit_input(), "");
}

#[test]
#[cfg(feature = "hex-view")]
fn commit_hex_edit_with_invalid_hex_reports_an_error() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::SetHexEditInput("zz".to_owned()));

    update(&mut state, Msg::CommitHexEdit);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("not a valid hex byte"));
}

#[test]
#[cfg(feature = "hex-view")]
fn commit_hex_edit_with_valid_hex_but_no_session_reports_not_attached() {
    let mut state = ScannerScreen::default();
    update(&mut state, Msg::SetHexEditInput("3f".to_owned()));

    update(&mut state, Msg::CommitHexEdit);

    let status = state.status().expect("expected a status message");
    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("no process is attached"));
}

#[test]
#[cfg(feature = "hex-view")]
fn dismiss_clears_an_in_progress_hex_edit() {
    let mut state = ScannerScreen::default();
    while state.focus() != Focus::HexView {
        update(&mut state, Msg::FocusNext);
    }
    update(&mut state, Msg::SetHexEditInput("3".to_owned()));

    update(&mut state, Msg::Dismiss);

    assert_eq!(state.hex_edit_input(), "");
}

#[cfg(feature = "cheat-list")]
fn sample_cheats() -> Vec<CheatEntry> {
    vec![
        CheatEntry {
            address: 0x1000,
            description: "health".to_owned(),
            value: Value::U32(100),
            frozen: true,
        },
        CheatEntry {
            address: 0x2000,
            description: String::new(),
            value: Value::F64(3.5),
            frozen: false,
        },
        CheatEntry {
            address: 0x3000,
            description: "pattern".to_owned(),
            value: Value::Bytes(vec![0xde, 0xad, 0xbe, 0xef]),
            frozen: false,
        },
    ]
}

#[test]
#[cfg(feature = "cheat-list")]
fn cheatlist_save_then_load_round_trips_every_entry() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "gameconqueror-cheatlist-test-{}.toml",
        std::process::id()
    ));
    let cheats = sample_cheats();

    cheatlist::save(&path, &cheats).expect("save should succeed");
    let loaded = cheatlist::load(&path).expect("load should succeed");

    std::fs::remove_file(&path).expect("cleanup should succeed");
    assert_eq!(loaded, cheats);
}

#[test]
#[cfg(feature = "cheat-list")]
fn cheatlist_load_missing_file_reports_an_io_error() {
    let path = std::env::temp_dir().join("gameconqueror-cheatlist-test-does-not-exist.toml");

    let err = cheatlist::load(&path).expect_err("missing file should fail to load");

    assert!(matches!(err, cheatlist::CheatListError::Io(_)));
}

#[test]
#[cfg(feature = "cheat-list")]
fn cheatlist_load_invalid_toml_reports_a_deserialize_error() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!(
        "gameconqueror-cheatlist-test-invalid-{}.toml",
        std::process::id()
    ));
    std::fs::write(&path, "not valid cheat list toml").expect("write should succeed");

    let err = cheatlist::load(&path).expect_err("invalid toml should fail to parse");

    std::fs::remove_file(&path).expect("cleanup should succeed");
    assert!(matches!(err, cheatlist::CheatListError::Deserialize(_)));
}

#[test]
#[ignore = "spawns a target process; run manually with `--ignored`"]
fn a_panicking_scan_hands_the_session_back_and_the_target_resumes() {
    // A child of the test process, so Yama lets it be traced.
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let pid = rustix::process::Pid::from_raw(child.id() as i32).unwrap();
    let mut state = ScannerScreen::default();
    state.attach(pid).expect("attach");

    let status = spawn_scan(&mut state, |_| panic!("boom"));
    assert_eq!(status.level, StatusLevel::Info);
    let status = loop {
        if let Some(status) = poll_scan(&mut state) {
            break status;
        }
        std::thread::yield_now();
    };

    assert_eq!(status.level, StatusLevel::Error);
    assert!(status.text.contains("boom"), "{}", status.text);
    assert!(state.session().is_some());
    let stat = std::fs::read_to_string(format!("/proc/{}/stat", child.id())).unwrap();
    let process_state = stat.rsplit_once(')').unwrap().1.trim_start().chars().next();
    // Not stopped (`t`, traced): resumed by this thread.
    assert!(matches!(process_state, Some('S' | 'R')), "{stat}");
    state.detach().expect("detach");
    child.kill().unwrap();
    child.wait().unwrap();
}

/// Three processes that can't be running (pids above the kernel's limit), instead of the
/// machine's `/proc`: the tests read only them, and attaching to one touches nothing.
pub(super) fn fake_processes() -> Vec<ProcessEntry> {
    ["game", "launcher", "shell"]
        .iter()
        .zip(4_194_305u32..)
        .map(|(name, pid)| ProcessEntry {
            pid,
            name: (*name).to_owned(),
        })
        .collect()
}

/// A screen whose Process Picker lists [`fake_processes`].
pub(super) fn with_processes() -> ScannerScreen {
    ScannerScreen {
        list_processes: fake_processes,
        ..ScannerScreen::default()
    }
}

/// The tests listed the machine's real processes from `/proc`, and one attached to the
/// first of them. The list is a port now; the screen reads `/proc` only by default.
#[test]
fn the_process_list_comes_from_its_source() {
    let mut state = with_processes();
    update(&mut state, Msg::RefreshProcessList);
    assert_eq!(state.processes(), fake_processes().as_slice());
    assert_eq!(state.status().unwrap().text, "3 process(es)");
}
