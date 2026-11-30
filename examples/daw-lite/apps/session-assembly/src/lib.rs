//! Builds a session on the real shared document.
//!
//! A session holds "a shared timeline" and doesn't know what kind. This
//! crate is where the kind is chosen (`timeline-doc`, a Loro document), so
//! it's the only thing a browser tab, a desktop window or the engine has to
//! change to use another one, and the only crate besides `timeline-doc`
//! itself that recompiles when the document's code is edited.

use session::Session;
use timeline::SharedTimeline;
use timeline_doc::TimelineDoc;

/// The shared timeline every participant uses. `peer` must be different
/// for every participant.
pub fn document(peer: u64) -> Box<dyn SharedTimeline + Send> {
    Box::new(TimelineDoc::new(peer))
}

/// A participant's session, on that document.
pub fn session(peer: u64) -> Session {
    Session::new(peer, document(peer))
}
