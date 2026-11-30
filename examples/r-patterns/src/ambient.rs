//! The counterexample: R kept in a thread-local, tokio's approach to its
//! runtime (`tokio/src/runtime/context.rs`: `static CONTEXT`;
//! `Handle::current()` panics with "there is no reactor running, must be
//! called from the context of a Tokio 1.x runtime").
//!
//! The signature of [`archive_stale`] doesn't mention the clock at all, so
//! nothing checks for it until the program runs.

use std::cell::RefCell;
use std::rc::Rc;

use crate::domain::{Clock, MAX_AGE, NoteRepo, RepoError};

thread_local! {
    static CLOCK: RefCell<Option<Rc<dyn Clock>>> = const { RefCell::new(None) };
}

/// Like `Handle::enter`: set the ambient clock for the duration of `f`,
/// restoring the previous one afterwards, even on panic.
pub fn with_clock<R>(clock: Rc<dyn Clock>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Rc<dyn Clock>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            CLOCK.with(|c| *c.borrow_mut() = previous);
        }
    }
    let _restore = Restore(CLOCK.with(|c| c.borrow_mut().replace(clock)));
    f()
}

pub fn now() -> u64 {
    CLOCK.with(|c| c.borrow().as_ref().expect("no clock set: call this inside `with_clock`").now())
}

/// Reads like it only needs a repo. It also needs an ambient clock.
pub fn archive_stale(repo: &impl NoteRepo) -> Result<usize, RepoError> {
    let cutoff = now().saturating_sub(MAX_AGE);
    let stale = repo.updated_before(cutoff)?;
    for note in &stale {
        repo.archive(note.id)?;
    }
    Ok(stale.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::fixture;

    #[test]
    fn works_inside_the_context() {
        let (repo, clock) = fixture();
        assert_eq!(with_clock(Rc::new(clock), || archive_stale(&repo)), Ok(1));
    }

    #[test]
    #[should_panic(expected = "no clock set")]
    fn compiles_but_panics_outside_it() {
        let (repo, _) = fixture();
        let _ = archive_stale(&repo);
    }
}
