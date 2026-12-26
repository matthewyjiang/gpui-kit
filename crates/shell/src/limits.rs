//! What a script may spend before its runtime is stopped.

use std::{fmt, time::Duration};

/// How much memory and time the scripts of one runtime may use.
///
/// Nothing is limited here until a host calls
/// [`ShellRuntime::set_limits`](crate::ShellRuntime::set_limits). The defaults
/// are the time limits every runtime has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuntimeLimits {
    pub(crate) memory: Option<usize>,
    pub(crate) render: Duration,
    pub(crate) event: Duration,
    pub(crate) detached: Duration,
    pub(crate) share: Option<Share>,
    pub(crate) elements: Option<usize>,
    pub(crate) text: Option<usize>,
}

/// Script time allowed within any stretch of `window`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Share {
    pub(crate) spent: Duration,
    pub(crate) window: Duration,
}

impl Default for RuntimeLimits {
    fn default() -> Self {
        Self {
            memory: None,
            render: Duration::from_secs(2),
            event: Duration::from_secs(5),
            detached: Duration::from_secs(10),
            share: None,
            elements: None,
            text: None,
        }
    }
}

impl RuntimeLimits {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bytes of JavaScript heap, the runtime's own modules included.
    pub fn memory(mut self, bytes: usize) -> Self {
        self.memory = Some(bytes);
        self
    }

    /// One call of `render`, or of a virtual list's item renderer.
    pub fn render(mut self, limit: Duration) -> Self {
        self.render = limit;
        self
    }

    /// One event handler, or one stretch of a task between two awaits.
    pub fn event(mut self, limit: Duration) -> Self {
        self.event = limit;
        self
    }

    /// Script that runs outside any view: evaluating the application's modules.
    pub fn detached(mut self, limit: Duration) -> Self {
        self.detached = limit;
        self
    }

    /// All calls together: at most `spent` within any stretch of `window`.
    ///
    /// The other limits bound one call. This one bounds many short ones.
    pub fn share(mut self, spent: Duration, window: Duration) -> Self {
        self.share = Some(Share { spent, window });
        self
    }

    /// Elements one call may describe.
    ///
    /// Script describes elements faster than the window can lay them out and
    /// draw them, and that time is not the script's own.
    pub fn elements(mut self, count: usize) -> Self {
        self.elements = Some(count);
        self
    }

    /// Bytes of text one call may put in elements. They are copied out of the
    /// JavaScript heap, so `memory` doesn't count them.
    pub fn text(mut self, bytes: usize) -> Self {
        self.text = Some(bytes);
        self
    }
}

/// The limit a stopped runtime ran past.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LimitReached {
    /// The heap, of this many bytes, was full.
    Memory(usize),
    /// One `render` or list item took longer than this.
    Render(Duration),
    /// One event handler or stretch of a task took longer than this.
    Event(Duration),
    /// Evaluating the application's modules took longer than this.
    Detached(Duration),
    /// All calls together took longer than `spent` within `window`.
    Share { spent: Duration, window: Duration },
    /// One call described more elements than this.
    Elements(usize),
    /// One call put more bytes of text than this in elements.
    Text(usize),
    /// Promises kept queueing work faster than it completed.
    Jobs,
}

impl fmt::Display for LimitReached {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(bytes) => write!(f, "the script used more than {bytes} bytes of memory"),
            Self::Render(limit) => write!(f, "drawing took longer than {limit:?}"),
            Self::Event(limit) => write!(f, "an event or task took longer than {limit:?}"),
            Self::Detached(limit) => write!(f, "loading took longer than {limit:?}"),
            Self::Share { spent, window } => {
                write!(
                    f,
                    "the script ran for more than {spent:?} within {window:?}"
                )
            }
            Self::Elements(count) => write!(f, "one call made more than {count} elements"),
            Self::Jobs => f.write_str("promises kept queueing work faster than it completed"),
            Self::Text(bytes) => write!(f, "one call drew more than {bytes} bytes of text"),
        }
    }
}
