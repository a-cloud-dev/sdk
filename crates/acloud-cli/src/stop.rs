use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use crate::{Result, messages};

const PAUSE: Duration = Duration::from_millis(50);

static REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn listen() -> Result<()> {
    ctrlc::set_handler(|| REQUESTED.store(true, Ordering::SeqCst))
        .map_err(|e| messages::cannot_run("the stop signal", e))
}

pub fn requested() -> bool {
    REQUESTED.load(Ordering::SeqCst)
}

/// Waits, and says whether it was asked to stop meanwhile.
pub fn within(pause: Duration) -> bool {
    let until = Instant::now() + pause;
    while !requested() && Instant::now() < until {
        std::thread::sleep(PAUSE.min(pause));
    }
    requested()
}

/// Does the work beside, so that nobody waits for it once it `is_over`. Nothing
/// comes back then; what was begun ends with the command.
pub fn beside<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    is_over: impl Fn() -> bool,
) -> Option<T> {
    let (sender, results) = channel();
    let working = std::thread::spawn(move || sender.send(work()).is_ok());
    loop {
        match results.recv_timeout(PAUSE) {
            Ok(result) => return Some(result),
            Err(RecvTimeoutError::Timeout) if is_over() => return None,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => match working.join() {
                Ok(_) => return None,
                Err(panic) => std::panic::resume_unwind(panic),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::beside;

    #[test]
    fn work_that_is_over_is_not_waited_for() {
        let since = Instant::now();

        let left = beside(|| std::thread::sleep(Duration::from_secs(60)), || true);

        assert_eq!(left, None);
        assert!(since.elapsed() < Duration::from_secs(30));
        assert_eq!(beside(|| 7, || false), Some(7));
    }
}
