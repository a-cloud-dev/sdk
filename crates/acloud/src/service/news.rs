use std::future::poll_fn;
use std::task::Poll;
use std::time::Duration;

use super::hall;
use super::waiting::Waiting;
use crate::error::ErrorKind;
use crate::{Error, Result, host};

/// What wakes a function marked `#[worker]`.
pub struct News {
    number: u64,
    has_begun: bool,
}

impl News {
    pub(super) fn new(number: u64) -> Self {
        Self {
            number,
            has_begun: false,
        }
    }

    /// Wakes this worker whenever somebody tells this name, see `tell`.
    pub fn listen(&mut self, name: &str) -> Result<()> {
        if host::part_listen(self.number, name) {
            Ok(())
        } else {
            let message = "a worker listens to up to 100 names of 200 bytes";
            Err(Error::new(ErrorKind::Limit, message))
        }
    }

    /// Waits until there may be work: at once the first time, then when a name was
    /// told or after `longest`. Answers `false` when the worker has to end.
    pub fn next(&mut self, longest: Duration) -> Waiting<'_, bool> {
        let number = self.number;
        if !std::mem::replace(&mut self.has_begun, true) {
            return Waiting::new(async move { Ok(!hall::is_over(number)) });
        }
        let told = poll_fn(move |context| {
            hall::poll(number, context.waker(), |line| {
                if line.has_ended || line.is_leaving {
                    return Poll::Ready(false);
                }
                let is_told = !line.news.is_empty() || line.has_missed;
                line.news.clear();
                line.has_missed = false;
                if is_told {
                    Poll::Ready(true)
                } else {
                    Poll::Pending
                }
            })
        });
        Waiting::new(async move {
            let told = Waiting::new(async { Ok(told.await) }).within(longest);
            Ok(told.await.unwrap_or(true))
        })
    }

    /// Whether the server stops or the plugin is updated. The worker then has up to
    /// 10 seconds, and after an update its steps are refused.
    pub fn is_ending(&self) -> bool {
        hall::is_over(self.number)
    }
}
