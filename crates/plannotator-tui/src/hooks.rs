//! A `[hooks]` command run when the comment box opens and closes.
//!
//! Both screens have one box: the document viewer's `Compose`/`Edit` and the code review's
//! `Compose`. Each only records the transition; running a program belongs to the event loop
//! that owns the terminal, so the box never blocks on one.

use std::process::{Command, Stdio};

use anyhow::{Context as _, Result};

use crate::config::HooksConfig;

/// The comment box opening or closing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputHook {
    CommentEntered,
    CommentExited,
}

impl InputHook {
    /// The `[hooks]` setting this transition runs, and its name for a failure.
    fn command(self, hooks: &HooksConfig) -> (&'static str, &[String]) {
        match self {
            Self::CommentEntered => ("comment_input_enter", &hooks.comment_input_enter),
            Self::CommentExited => ("comment_input_exit", &hooks.comment_input_exit),
        }
    }
}

/// The comment-box transitions the event loop has not run a hook for yet, oldest first.
#[derive(Debug, Default)]
pub(crate) struct InputHooks {
    pending: Vec<InputHook>,
}

impl InputHooks {
    /// Record a change of the box from `was_open` to `open`, if it changed.
    pub(crate) fn observe(&mut self, was_open: bool, open: bool) {
        match (was_open, open) {
            (false, true) => self.pending.push(InputHook::CommentEntered),
            (true, false) => self.pending.push(InputHook::CommentExited),
            _ => {}
        }
    }

    /// The transitions handled since the last call, oldest first. The event loop drains them
    /// between events, which keeps a fast enter-and-leave burst from losing the exit.
    pub(crate) fn take(&mut self) -> Vec<InputHook> {
        std::mem::take(&mut self.pending)
    }
}

/// Run the command one transition names. An empty command is nothing to run, not an error.
/// The command runs directly, without a shell, with its standard streams hidden so nothing
/// it does reaches the screen; a failure names the setting for the footer, as a missing
/// input-method helper must not cost the person their notes.
pub(crate) fn run(hook: InputHook, hooks: &HooksConfig) -> Result<()> {
    let (name, command) = hook.command(hooks);
    let Some((program, arguments)) = command.split_first() else { return Ok(()) };
    let status = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .with_context(|| format!("{name} failed: running {program:?}"))?;
    if !status.success() {
        anyhow::bail!("{name} failed: {program:?} exited with {status}");
    }
    Ok(())
}
