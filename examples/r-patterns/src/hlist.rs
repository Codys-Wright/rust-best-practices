//! R as Effect has it: a type-level list of requirements that
//! `.provide(value)` shrinks one entry at a time, in any order, and only
//! an `Eff<A, E, Reqs![]>` can run.
//!
//! The trick is the frunk crate's `Plucker`: the compiler infers *where* in
//! the list a type sits (the index `I`), so `.provide(clock)` finds and
//! removes `Time` wherever it is.
//!
//! Running with a requirement still missing doesn't compile:
//!
//! ```compile_fail
//! use r_patterns::hlist::*;
//! // error: no method named `run` found for `Eff<usize, RepoError, HCons<Time, HNil>>`
//! let (repo, _) = r_patterns::domain::fixture();
//! archive_stale().provide(notes(repo)).run();
//! ```
//!
//! Nor does providing something the program never asked for:
//!
//! ```compile_fail
//! use r_patterns::hlist::*;
//! // error: this program does not require `String`
//! archive_stale().provide(String::from("db url"));
//! ```
//!
//! Where it stops being worth it: combining two programs. Effect merges
//! their requirement types with a TypeScript union, which removes
//! duplicates for free. Rust can *concatenate* two lists ([`Eff::zip`]), but
//! it can't remove duplicates without specialization, so a shared
//! requirement appears twice, inference can't pick one, and you have to
//! name the index by hand (see the `zip` test).

use std::marker::PhantomData;
use std::rc::Rc;

use crate::domain::{Clock, MAX_AGE, MemoryRepo, RepoError};
pub use crate::domain::RepoError as Error;
pub use crate::from_ref::{Notes, Time};

pub struct HNil;
pub struct HCons<H, T>(pub H, pub T);

/// `Reqs![A, B]` is `HCons<A, HCons<B, HNil>>`.
#[macro_export]
macro_rules! Reqs {
    () => { $crate::hlist::HNil };
    ($head:ty $(, $tail:ty)* $(,)?) => { $crate::hlist::HCons<$head, $crate::Reqs![$($tail),*]> };
}

/// Index markers: `Here` is the head, `There<I>` is index `I` in the tail.
pub struct Here;
pub struct There<I>(PhantomData<I>);

/// "The list contains `T` at index `I`; `Rest` is the list without it."
#[diagnostic::on_unimplemented(
    message = "this program does not require `{T}`",
    label = "`{T}` is not in the requirement list `{Self}`",
    note = "if `{T}` is listed twice, name the index: `.provide::<_, Here>(…)`"
)]
pub trait Pluck<T, I>: Sized {
    type Rest;
    /// Put `item` back at index `I`.
    fn plug(item: T, rest: Self::Rest) -> Self;
}

impl<T, Tail> Pluck<T, Here> for HCons<T, Tail> {
    type Rest = Tail;
    fn plug(item: T, rest: Tail) -> Self {
        HCons(item, rest)
    }
}

impl<H, Tail, T, I> Pluck<T, There<I>> for HCons<H, Tail>
where
    Tail: Pluck<T, I>,
{
    type Rest = HCons<H, Tail::Rest>;
    fn plug(item: T, rest: Self::Rest) -> Self {
        HCons(rest.0, Tail::plug(item, rest.1))
    }
}

/// List concatenation, for [`Eff::zip`].
pub trait Concat<Rhs>: Sized {
    type Out;
    fn split(out: Self::Out) -> (Self, Rhs);
}

impl<Rhs> Concat<Rhs> for HNil {
    type Out = Rhs;
    fn split(out: Rhs) -> (HNil, Rhs) {
        (HNil, out)
    }
}

impl<H, T: Concat<Rhs>, Rhs> Concat<Rhs> for HCons<H, T> {
    type Out = HCons<H, T::Out>;
    fn split(out: Self::Out) -> (Self, Rhs) {
        let (tail, rhs) = T::split(out.1);
        (HCons(out.0, tail), rhs)
    }
}

/// A program producing `A` or failing with `E`, still needing `R`.
pub struct Eff<A, E, R> {
    run: Box<dyn FnOnce(R) -> Result<A, E>>,
}

impl<A: 'static, E: 'static, R: 'static> Eff<A, E, R> {
    pub fn new(body: impl FnOnce(R) -> Result<A, E> + 'static) -> Self {
        Self { run: Box::new(body) }
    }

    /// `Effect.provideService`: remove `T` from the requirements.
    pub fn provide<T: 'static, I>(self, item: T) -> Eff<A, E, R::Rest>
    where
        R: Pluck<T, I>,
        R::Rest: 'static,
    {
        let run = self.run;
        Eff::new(move |rest| run(R::plug(item, rest)))
    }

    pub fn map<B: 'static>(self, f: impl FnOnce(A) -> B + 'static) -> Eff<B, E, R> {
        let run = self.run;
        Eff::new(move |r| run(r).map(f))
    }

    /// Run both; the requirements are concatenated, duplicates and all.
    pub fn zip<B: 'static, R2: 'static>(self, other: Eff<B, E, R2>) -> Eff<(A, B), E, R::Out>
    where
        R: Concat<R2>,
        R::Out: 'static,
    {
        let (left, right) = (self.run, other.run);
        Eff::new(move |all| {
            let (r1, r2) = R::split(all);
            Ok((left(r1)?, right(r2)?))
        })
    }
}

impl<A, E> Eff<A, E, HNil> {
    /// Only a program with no requirements left can run.
    pub fn run(self) -> Result<A, E> {
        (self.run)(HNil)
    }
}

/// The program. Its type says what it needs; nothing is supplied yet.
pub fn archive_stale() -> Eff<usize, RepoError, Reqs![Notes, Time]> {
    Eff::new(|HCons(Notes(repo), HCons(Time(clock), HNil))| {
        let cutoff = clock.now().saturating_sub(MAX_AGE);
        let stale = repo.updated_before(cutoff)?;
        for note in &stale {
            repo.archive(note.id)?;
        }
        Ok(stale.len())
    })
}

pub fn now() -> Eff<u64, RepoError, Reqs![Time]> {
    Eff::new(|HCons(Time(clock), HNil)| Ok(clock.now()))
}

pub fn notes(repo: MemoryRepo) -> Notes {
    Notes(Rc::new(repo))
}

pub fn time(clock: impl Clock + 'static) -> Time {
    Time(Rc::new(clock))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::fixture;

    #[test]
    fn provide_in_any_order_then_run() {
        let (repo, clock) = fixture();
        let program = archive_stale().map(|n| n * 10);

        // Clock first, though the list says Notes first: the index is inferred.
        let ran = program.provide(time(clock)).provide(notes(repo.clone())).run();

        assert_eq!(ran, Ok(10));
        assert!(repo.is_archived(1));
    }

    #[test]
    fn zip_duplicates_shared_requirements() {
        let (repo, clock) = fixture();
        // Requirements: [Notes, Time, Time]. Providing `Time` is ambiguous,
        // so the first one needs its index named.
        let both = archive_stale().zip(now()).provide(notes(repo));
        let ran = both.provide::<_, Here>(time(clock)).provide(time(clock)).run();
        assert_eq!(ran, Ok((1, 10_000)));
    }
}
