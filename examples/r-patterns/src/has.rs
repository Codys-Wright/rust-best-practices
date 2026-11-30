//! R as capability bounds: `fn f(env: &(impl HasNotes + HasClock))`.
//!
//! The bounds are the requirement list. The app's environment struct
//! implements each `Has*`; a test's environment implements them with fakes.
//!
//! ```compile_fail
//! use r_patterns::{domain::*, has::*};
//! struct OnlyNotes(MemoryRepo);
//! impl HasNotes for OnlyNotes {
//!     type Notes = MemoryRepo;
//!     fn notes(&self) -> &MemoryRepo { &self.0 }
//! }
//! // error: the trait bound `OnlyNotes: HasClock` is not satisfied
//! archive_stale(&OnlyNotes(MemoryRepo::default()));
//! ```

use crate::domain::{Clock, MAX_AGE, NoteRepo, RepoError};

pub trait HasNotes {
    type Notes: NoteRepo;
    fn notes(&self) -> &Self::Notes;
}

pub trait HasClock {
    type Clock: Clock;
    fn clock(&self) -> &Self::Clock;
}

pub fn archive_stale(env: &(impl HasNotes + HasClock)) -> Result<usize, RepoError> {
    // Hand the pieces down, not `env`, so inner functions stay honest.
    crate::params::archive_stale(env.notes(), env.clock(), MAX_AGE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{FixedClock, MemoryRepo, fixture};

    struct App {
        notes: MemoryRepo,
        clock: FixedClock,
    }
    impl HasNotes for App {
        type Notes = MemoryRepo;
        fn notes(&self) -> &MemoryRepo {
            &self.notes
        }
    }
    impl HasClock for App {
        type Clock = FixedClock;
        fn clock(&self) -> &FixedClock {
            &self.clock
        }
    }

    #[test]
    fn runs_against_the_app_environment() {
        let (notes, clock) = fixture();
        let app = App { notes: notes.clone(), clock };
        assert_eq!(archive_stale(&app), Ok(1));
        assert!(notes.is_archived(1));
    }
}
