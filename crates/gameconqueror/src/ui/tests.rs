#[test]
fn ticks_stay_on_schedule_and_skip_the_ones_missed() {
    let start = Instant::now();
    let interval = Duration::from_millis(100);
    // On time, or a little late: the next tick keeps the grid.
    assert_eq!(next_tick_after(start, start, interval), start + interval);
    assert_eq!(
        next_tick_after(start, start + Duration::from_millis(30), interval),
        start + interval
    );
    // A frame that took 350 ms: one tick ran, the next is a full interval away.
    assert_eq!(
        next_tick_after(start, start + Duration::from_millis(350), interval),
        start + Duration::from_millis(450)
    );
}

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;
use crate::screens::scanner::Focus;
use crate::testing::{FakeClock, ScriptedTerminal};

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

fn quit() -> KeyEvent {
    key(KeyCode::Char('q'), KeyModifiers::CONTROL)
}

const INTERVAL: Duration = Duration::from_millis(100);

#[test]
fn each_key_is_handled_after_a_draw_and_ctrl_q_ends_the_loop() {
    let clock = FakeClock::new();
    let mut terminal = ScriptedTerminal::new(
        &clock,
        [
            (Duration::ZERO, Some(key(KeyCode::Tab, KeyModifiers::NONE))),
            (Duration::ZERO, Some(quit())),
        ],
    );
    let mut screen = ScannerScreen::default();
    let ports = Ports {
        terminal: &mut terminal,
        clock: &clock,
    };

    run(&mut screen, ports, INTERVAL).unwrap();

    assert_eq!(screen.focus(), Focus::ScanPanel);
    assert!(screen.should_quit());
    assert_eq!(terminal.draws, 2);
    assert!(terminal.script.is_empty());
}

#[test]
fn the_wait_for_a_key_ends_when_the_next_tick_is_due() {
    let clock = FakeClock::new();
    let mut terminal = ScriptedTerminal::new(
        &clock,
        [
            // Nothing pressed: the whole interval passes and a tick runs.
            (INTERVAL, None),
            // A key 30 ms into the next interval: the wait after it is the 70 ms left.
            (
                Duration::from_millis(30),
                Some(key(KeyCode::Tab, KeyModifiers::NONE)),
            ),
            // A slow turn that overshoots two ticks: the next one is a full interval away.
            (Duration::from_millis(250), None),
            (Duration::ZERO, Some(quit())),
        ],
    );
    let mut screen = ScannerScreen::default();
    let ports = Ports {
        terminal: &mut terminal,
        clock: &clock,
    };

    run(&mut screen, ports, INTERVAL).unwrap();

    let ms = |n| Duration::from_millis(n);
    assert_eq!(terminal.timeouts, [ms(100), ms(100), ms(70), ms(100)]);
}

#[test]
fn a_failing_terminal_ends_the_loop_with_its_error() {
    let clock = FakeClock::new();
    let mut terminal = ScriptedTerminal::new(&clock, []);
    terminal.fail_draw = true;
    let mut screen = ScannerScreen::default();
    let ports = Ports {
        terminal: &mut terminal,
        clock: &clock,
    };

    let err = run(&mut screen, ports, INTERVAL).unwrap_err();

    assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
}
