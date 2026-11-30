//! The contracts, plus two in-memory implementations. In a real workspace
//! the traits sit in a contract crate and each implementation in its own.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: u64,
    pub updated_at: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RepoError {
    Unavailable,
}

pub trait NoteRepo {
    fn updated_before(&self, cutoff: u64) -> Result<Vec<Note>, RepoError>;
    fn archive(&self, id: u64) -> Result<(), RepoError>;
}

pub trait Clock {
    fn now(&self) -> u64;
}

/// Cloning shares the same store, like a connection pool handle.
#[derive(Clone, Default)]
pub struct MemoryRepo {
    notes: Rc<RefCell<Vec<(Note, bool)>>>,
}

impl MemoryRepo {
    pub fn with(notes: impl IntoIterator<Item = Note>) -> Self {
        let notes = notes.into_iter().map(|n| (n, false)).collect();
        Self { notes: Rc::new(RefCell::new(notes)) }
    }

    pub fn is_archived(&self, id: u64) -> bool {
        self.notes.borrow().iter().any(|(n, archived)| n.id == id && *archived)
    }
}

impl NoteRepo for MemoryRepo {
    fn updated_before(&self, cutoff: u64) -> Result<Vec<Note>, RepoError> {
        let notes = self.notes.borrow();
        Ok(notes.iter().filter(|(n, a)| !a && n.updated_at < cutoff).map(|(n, _)| n.clone()).collect())
    }

    fn archive(&self, id: u64) -> Result<(), RepoError> {
        for (n, archived) in self.notes.borrow_mut().iter_mut() {
            if n.id == id {
                *archived = true;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct FixedClock(pub u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

/// The fixture every module's test uses: note 1 is stale, note 2 is not.
pub fn fixture() -> (MemoryRepo, FixedClock) {
    let repo = MemoryRepo::with([Note { id: 1, updated_at: 1_000 }, Note { id: 2, updated_at: 9_500 }]);
    (repo, FixedClock(10_000))
}

pub const MAX_AGE: u64 = 5_000;
