//! What the playground shows on each terminal support tier.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use pearl_keys_playground::app::App;
use pearl_keys_playground::cli;
use pearl_keys_playground::keys::{Action, decode};
use pearl_keys_playground::terminal::{self, Encoding, Platform, Support, Terminal};

#[test]
fn the_top_line_names_the_three_support_tiers() {
    let full = App::with_terminal(Terminal::new("Ghostty", Encoding::Enhanced));
    assert_eq!(
        full.advice().join("\n"),
        "terminal: Ghostty   encoding: enhanced   support: full"
    );
    let degraded = App::with_terminal(Terminal::new("WezTerm", Encoding::Plain));
    assert_eq!(
        degraded.advice().join("\n"),
        "terminal: WezTerm   encoding: plain   support: degraded"
    );
    let legacy = App::with_terminal(Terminal::unknown());
    assert_eq!(
        legacy.advice().join("\n"),
        "terminal: unknown terminal   encoding: plain   support: legacy"
    );
}

#[test]
fn folded_keys_are_marked_on_degraded_but_not_on_full() {
    let mut degraded = App::with_terminal(Terminal::new("WezTerm", Encoding::Plain));
    degraded.toggle_style();
    let marks = degraded.key_marks();
    assert!(
        marks.iter().any(Option::is_some),
        "the degraded help page marked no folded key"
    );
    assert!(marks.iter().flatten().any(|mark| mark.contains("Tab")));
    let full = App::with_terminal(Terminal::new("Ghostty", Encoding::Enhanced));
    assert!(
        full.key_marks().iter().all(Option::is_none),
        "a full terminal still marked folded keys"
    );
}

#[test]
fn a_support_tier_can_be_simulated_without_a_real_terminal() {
    let mut app = App::new();
    app.simulate(Some(Support::Full));
    assert_eq!(app.terminal().support(), Support::Full);
    app.simulate(Some(Support::Degraded));
    assert_eq!(app.terminal().support(), Support::Degraded);
    app.simulate(Some(Support::Legacy));
    assert_eq!(app.terminal().support(), Support::Legacy);
    app.simulate(None);
    assert_eq!(app.terminal().support(), Support::Legacy);
}

#[test]
fn the_legacy_notice_is_inspectable_and_names_an_install() {
    let mac = terminal::notice(&Terminal::unknown(), Platform::MacOs).expect("macOS notice");
    assert!(mac.contains("Ghostty"), "{mac}");
    assert!(mac.contains("brew install --cask ghostty"), "{mac}");
    assert!(terminal::suggest(Platform::Linux).is_some());

    let mut app = App::with_terminal(Terminal::unknown());
    assert!(app.notice_message().is_some());
    app.toggle_notice();
    assert!(app.notice_preview());
    let wez = App::with_terminal(Terminal::new("WezTerm", Encoding::Plain));
    assert!(wez.notice_message().is_none());
}

#[test]
fn the_tier_argument_and_f4_f5_keys_are_wired() {
    assert_eq!(
        cli::requested_tier(["pearl-keys", "--tier", "degraded"]),
        Some(Support::Degraded)
    );
    assert_eq!(
        cli::requested_tier(["pearl-keys", "--tier=legacy"]),
        Some(Support::Legacy)
    );
    assert_eq!(
        decode(KeyEvent::new(KeyCode::F(4), KeyModifiers::NONE)),
        Some(Action::Tier)
    );
    assert_eq!(
        decode(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)),
        Some(Action::Notice)
    );
}
