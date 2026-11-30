//! R as parameters. The default: honest, and nothing to learn.

use crate::domain::{Clock, NoteRepo, RepoError};

pub fn archive_stale(repo: &impl NoteRepo, clock: &impl Clock, max_age: u64) -> Result<usize, RepoError> {
    let cutoff = clock.now().saturating_sub(max_age);
    let stale = repo.updated_before(cutoff)?;
    for note in &stale {
        repo.archive(note.id)?;
    }
    Ok(stale.len())
}

#[cfg(test)]
mod tests {
    use crate::domain::{MAX_AGE, fixture};

    #[test]
    fn archives_only_stale_notes() {
        let (repo, clock) = fixture();
        assert_eq!(super::archive_stale(&repo, &clock, MAX_AGE), Ok(1));
        assert!(repo.is_archived(1) && !repo.is_archived(2));
    }
}
