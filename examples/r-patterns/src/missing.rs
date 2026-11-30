//! R as a "missing state" type parameter, axum's `Router<S>`
//! (`axum/src/routing/mod.rs`: `with_state`, and `impl Service for Router<()>`).
//!
//! `Jobs<S>` is a set of jobs that still need an `S`. You can add jobs and
//! merge sets while `S` is missing; `with_state(s)` supplies it and gives a
//! `Jobs<()>`, and only `Jobs<()>` can run. Effect's equivalent: only an
//! `Effect<A, E, never>` can be run.
//!
//! ```compile_fail
//! use r_patterns::{domain::*, missing::*};
//! let jobs: Jobs<(MemoryRepo, FixedClock)> = Jobs::new();
//! // error: no method named `run_all` found for struct `Jobs<(MemoryRepo, FixedClock)>`
//! jobs.run_all();
//! ```

use std::rc::Rc;

use crate::domain::RepoError;

type Job<S> = Box<dyn Fn(&S) -> Result<usize, RepoError>>;

pub struct Jobs<S = ()> {
    jobs: Vec<Job<S>>,
}

impl<S: 'static> Jobs<S> {
    pub fn new() -> Self {
        Self { jobs: Vec::new() }
    }

    pub fn job(mut self, job: impl Fn(&S) -> Result<usize, RepoError> + 'static) -> Self {
        self.jobs.push(Box::new(job));
        self
    }

    /// Both sets must need the same state, as with `Router::merge`.
    pub fn merge(mut self, other: Jobs<S>) -> Self {
        self.jobs.extend(other.jobs);
        self
    }

    /// Supply the state. Like axum, the result can need a *different* state
    /// (usually `()`), which is what lets a set be nested inside a bigger one.
    pub fn with_state<S2: 'static>(self, state: S) -> Jobs<S2> {
        let state = Rc::new(state);
        let jobs = self
            .jobs
            .into_iter()
            .map(|job| {
                let state = Rc::clone(&state);
                Box::new(move |_: &S2| job(&state)) as Job<S2>
            })
            .collect();
        Jobs { jobs }
    }
}

impl<S: 'static> Default for Jobs<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl Jobs<()> {
    pub fn run_all(&self) -> Result<Vec<usize>, RepoError> {
        self.jobs.iter().map(|job| job(&())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{FixedClock, MAX_AGE, MemoryRepo, fixture};

    type State = (MemoryRepo, FixedClock);

    /// A feature returns its jobs still needing state, as axum's docs advise
    /// for routers ("Don't call `Router::with_state` here").
    fn archive_jobs() -> Jobs<State> {
        Jobs::new().job(|(repo, clock): &State| crate::params::archive_stale(repo, clock, MAX_AGE))
    }

    #[test]
    fn runs_once_state_is_supplied() {
        let (repo, clock) = fixture();
        let jobs: Jobs = archive_jobs().merge(Jobs::new()).with_state((repo.clone(), clock));
        assert_eq!(jobs.run_all(), Ok(vec![1]));
        assert!(repo.is_archived(1));
    }
}
