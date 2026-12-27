//! A chat reply's words as Copy and Quote take them: a reply written in the
//! display format gives its text without its display tags.

use occipital_lang::{
    Catalog, Decimal, LayoutContext, Network, Placement, Profile, ReplyRevision, ReplySession,
    SharedAccount, VersionDescriptor,
};

use crate::transcript::RichUi;

/// A synthetic message in the display format the app currently accepts.
#[cfg(any(test, feature = "test-support"))]
pub fn current_stamp() -> RichUi {
    let version = VersionDescriptor::current();
    RichUi {
        dialect: version.execution_dialect.to_string(),
        catalog_digest: version.catalog.digest.to_string(),
    }
}

/// Whether the app can draw the catalog named by the reply's stamp.
pub fn accepts(stamp: Option<&RichUi>) -> bool {
    let Some(stamp) = stamp else { return false };
    let version = VersionDescriptor::current();
    stamp.dialect == version.execution_dialect
        && (stamp.catalog_digest == version.catalog.digest
            || version.catalog.aliases.contains(&stamp.catalog_digest))
}

/// A reply from the same dialect with an older catalog can still give its
/// readable export, even though the app cannot draw its display components.
pub fn retired(stamp: Option<&RichUi>) -> bool {
    stamp.is_some_and(|stamp| {
        stamp.dialect == VersionDescriptor::current().execution_dialect && !accepts(Some(stamp))
    })
}

/// The same language profile interprets a reply for drawing or for export.
pub fn session(chat: &SharedAccount, app: &SharedAccount) -> Option<ReplySession> {
    ReplySession::new(
        Profile::Reply,
        "1.0".into(),
        Catalog::v1(),
        LayoutContext {
            width: Decimal::from_integer(640).ok()?,
            content_size_category: "large".into(),
            network: Network::Unknown,
            placement: Placement::Row,
        },
        chat.clone(),
        app.clone(),
    )
    .ok()
}

/// Reuse a finished revision where there is one. A provisional revision has
/// no export, so finalize a fresh session without ending the live reply.
pub fn export(
    source: &str,
    revision: Option<&ReplyRevision>,
    readable: bool,
    fresh: impl FnOnce() -> Option<ReplySession>,
) -> String {
    if let Some(revision) = revision.filter(|r| !r.provisional) {
        // A reply written for a catalog the app has retired is drawn from
        // its readable export, so it is copied from that too: its plain
        // export can word a display tag differently from what is on screen.
        return if readable {
            revision.readable_text.as_str().to_owned()
        } else {
            revision.plain_text.as_str().to_owned()
        };
    }
    fresh()
        .and_then(|session| finish(session, source))
        .map_or_else(|| source.to_owned(), |r| r.plain_text.as_str().to_owned())
}

/// The whole reply read as finished, or `None` where it can't be read.
pub fn finish(mut session: ReplySession, source: &str) -> Option<ReplyRevision> {
    session
        .finish(source.as_bytes(), Default::default(), vec![])
        .ok()
}

/// Export a reply without a drawing cache. Unstamped or unknown dialects
/// keep their Markdown. A reply still arriving (`live`) is only the part
/// shown so far, and takes the plain export.
pub fn quote(source: &str, stamp: Option<&RichUi>, live: bool) -> String {
    let readable = retired(stamp);
    if !readable && !accepts(stamp) {
        return source.to_owned();
    }
    let revision = session(&SharedAccount::chat(), &SharedAccount::app())
        .and_then(|session| finish(session, source));
    export(source, revision.as_ref(), readable && !live, || None)
}

#[cfg(test)]
#[path = "../tests/unit/reply_text/tests.rs"]
mod tests;
