//! R as `where Dep: FromRef<S>` clauses, axum's pattern
//! (`axum-core/src/extract/from_ref.rs`, `axum/src/extract/state.rs`).
//!
//! The function is generic over the whole app state `S` and names only the
//! pieces it needs. Each piece is a concrete handle type with a `dyn` inside,
//! so the feature isn't generic over implementations at all, only over the
//! state. That keeps implementation code out of the feature's codegen
//! (see crate-graph Rule 5).
//!
//! ```compile_fail
//! use r_patterns::from_ref::*;
//! #[derive(Clone)]
//! struct NoClock { notes: Notes }
//! impl FromRef<NoClock> for Notes { fn from_ref(s: &NoClock) -> Notes { s.notes.clone() } }
//! // The cause is the missing `impl FromRef<NoClock> for Time`, but rustc says
//! // "mismatched types: expected `&Time`, found `&NoClock`".
//! fn check(s: &NoClock) { let _ = archive_stale(s); }
//! ```
//!
//! That message is the cost of the blanket impl below. With `Time:
//! FromRef<NoClock>` missing, the compiler settles on `S = Time` (which the
//! blanket impl satisfies) and reports the mismatch that follows. axum ships
//! `#[debug_handler]` largely to turn errors like this back into readable ones.

use std::rc::Rc;

use crate::domain::{Clock, MAX_AGE, NoteRepo, RepoError};

/// axum's trait, verbatim.
pub trait FromRef<T> {
    fn from_ref(input: &T) -> Self;
}

/// Also axum's: any cloneable state is its own substate.
impl<T: Clone> FromRef<T> for T {
    fn from_ref(input: &T) -> Self {
        input.clone()
    }
}

#[derive(Clone)]
pub struct Notes(pub Rc<dyn NoteRepo>);

#[derive(Clone)]
pub struct Time(pub Rc<dyn Clock>);

pub fn archive_stale<S>(state: &S) -> Result<usize, RepoError>
where
    Notes: FromRef<S>,
    Time: FromRef<S>,
{
    let Notes(repo) = Notes::from_ref(state);
    let Time(clock) = Time::from_ref(state);
    let cutoff = clock.now().saturating_sub(MAX_AGE);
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

    #[derive(Clone)]
    struct AppState {
        notes: Notes,
        time: Time,
        _unrelated: String,
    }
    impl FromRef<AppState> for Notes {
        fn from_ref(s: &AppState) -> Notes {
            s.notes.clone()
        }
    }
    impl FromRef<AppState> for Time {
        fn from_ref(s: &AppState) -> Time {
            s.time.clone()
        }
    }

    #[test]
    fn takes_only_the_substates_it_names() {
        let (repo, clock) = fixture();
        let state = AppState {
            notes: Notes(Rc::new(repo.clone())),
            time: Time(Rc::new(clock)),
            _unrelated: "the feature never sees this".into(),
        };
        assert_eq!(archive_stale(&state), Ok(1));
        assert!(repo.is_archived(1));
    }
}
