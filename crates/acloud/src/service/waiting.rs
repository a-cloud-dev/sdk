use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use super::hall;
use crate::error::ErrorKind;
use crate::{Error, Result, host};

type Work<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + 'a>>;

/// Something a connection waits for. Await it, with
/// [`within`](Self::within) for at most some time.
#[must_use = "nothing happens until this is awaited"]
pub struct Waiting<'a, T> {
    work: Work<'a, T>,
    longest: Option<Duration>,
    timer: Option<(u64, u64)>,
}

impl<'a, T> Waiting<'a, T> {
    pub(super) fn new(work: impl Future<Output = Result<T>> + 'a) -> Self {
        Self {
            work: Box::pin(work),
            longest: None,
            timer: None,
        }
    }

    /// Fails with [`ErrorKind::Limit`] after this time.
    pub fn within(mut self, longest: Duration) -> Self {
        self.longest = Some(longest);
        self
    }

    fn forget_timer(&mut self) {
        if let Some(timer) = self.timer.take() {
            hall::drop_timer(timer);
        }
    }
}

/// Gives several waits together at most this time.
pub fn within<'a, T>(
    longest: Duration,
    work: impl Future<Output = Result<T>> + 'a,
) -> Waiting<'a, T> {
    Waiting::new(work).within(longest)
}

impl<T> Future for Waiting<'_, T> {
    type Output = Result<T>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(found) = self.work.as_mut().poll(context) {
            self.forget_timer();
            return Poll::Ready(found);
        }
        let Some(longest) = self.longest else {
            return Poll::Pending;
        };
        let now = host::part_clock();
        let until = match self.timer {
            Some((until, _)) if until <= now => {
                self.forget_timer();
                return Poll::Ready(Err(Error::new(ErrorKind::Limit, "this took too long")));
            }
            Some((until, _)) => until,
            None => now.saturating_add(u64::try_from(longest.as_millis()).unwrap_or(u64::MAX)),
        };
        self.forget_timer();
        self.timer = Some(hall::set_timer(until, context.waker()));
        Poll::Pending
    }
}

impl<T> Drop for Waiting<'_, T> {
    fn drop(&mut self) {
        self.forget_timer();
    }
}
