//! The code review's comment box reports its opening and closing to the event loop, which
//! runs the configured `[hooks]` command between events.

use ratatui::crossterm::event::KeyCode;

use super::{Fixture, at, press};
use crate::hooks::InputHook;

#[test]
fn the_comment_box_reports_entering_and_leaving_once_each() {
    let fixture = Fixture::new("comment-hooks");
    let mut screen = fixture.open();
    assert!(screen.take_input_hooks().is_empty(), "nothing opened yet");

    at(&mut screen, 3);
    press(&mut screen, KeyCode::Char('c'));
    assert_eq!(screen.take_input_hooks(), vec![InputHook::CommentEntered]);

    press(&mut screen, KeyCode::Char('x'));
    assert!(screen.take_input_hooks().is_empty(), "typing is not a transition");

    // Saving the note closes the box, as discarding it does.
    press(&mut screen, KeyCode::Enter);
    assert_eq!(screen.take_input_hooks(), vec![InputHook::CommentExited]);
    press(&mut screen, KeyCode::Char('c'));
    assert_eq!(screen.take_input_hooks(), vec![InputHook::CommentEntered]);
    press(&mut screen, KeyCode::Esc);
    assert_eq!(screen.take_input_hooks(), vec![InputHook::CommentExited]);
}
