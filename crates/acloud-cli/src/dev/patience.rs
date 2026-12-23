//! A busy server is asked again, so that nobody has to save a file twice.

use std::time::Duration;

use crate::Result;

const WAITS: [u64; 4] = [1, 3, 8, 20];

pub fn until_it_answers<T>(
    mut work: impl FnMut() -> Result<T>,
    mut wait: impl FnMut(Duration) -> bool,
) -> Result<T> {
    let mut waits = WAITS.into_iter();
    loop {
        let outcome = work();
        let Err(failure) = &outcome else {
            return outcome;
        };
        let pause = failure.passing.then(|| waits.next()).flatten();
        let Some(pause) = pause else {
            return outcome;
        };
        if !wait(Duration::from_secs(pause)) {
            return outcome;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::until_it_answers;
    use crate::Failure;

    #[test]
    fn only_what_passes_is_tried_again_and_not_for_ever() {
        let mut tries = 0;
        let busy = || Failure::new("busy").passing(true);

        let third_time = until_it_answers(
            || {
                tries += 1;
                if tries < 3 { Err(busy()) } else { Ok(tries) }
            },
            |_| true,
        );
        let mut wrong = 0;
        let _ = until_it_answers::<()>(
            || {
                wrong += 1;
                Err(Failure::new("no"))
            },
            |_| true,
        );
        let mut always = 0;
        let _ = until_it_answers::<()>(
            || {
                always += 1;
                Err(busy())
            },
            |_| true,
        );

        assert_eq!((third_time, wrong, always), (Ok(3), 1, 5));
    }
}
