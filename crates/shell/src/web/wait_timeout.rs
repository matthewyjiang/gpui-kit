//! `wait-timeout` without processes: no `Child` ever starts.

use std::{io, process, time::Duration};

pub(crate) trait ChildExt {
    fn wait_timeout(&mut self, _: Duration) -> io::Result<Option<process::ExitStatus>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

impl ChildExt for process::Child {}
