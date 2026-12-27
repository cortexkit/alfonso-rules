/// The input that a sample couldn't use.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum LeftOutKind {
    /// A message or an entry made from it.
    Message,
    /// An entry for a message that waits or was refused.
    WaitingEntry,
    /// An update to the state of the chat.
    State,
    /// A page of stored messages.
    Page,
}

/// A part of the input that a sample couldn't use, without chat text.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct LeftOut {
    /// What kind of input it was.
    pub kind: LeftOutKind,
    /// The ID used for this message or entry, if known.
    pub id: Option<String>,
    /// Its zero-based position in the input, if known.
    pub position: Option<usize>,
    /// A short reason supplied by the sample reader, not by the service.
    pub reason: &'static str,
}

const KEPT: usize = 100;

#[derive(Clone, Debug, Default)]
pub(super) struct Omissions {
    pub(super) first: Vec<LeftOut>,
    pub(super) count: usize,
}

impl Omissions {
    pub(super) fn note(
        &mut self,
        kind: LeftOutKind,
        id: Option<&str>,
        position: Option<usize>,
        reason: &'static str,
    ) {
        self.count = self.count.saturating_add(1);
        if self.first.len() < KEPT {
            self.first.push(LeftOut {
                kind,
                id: id.map(str::to_owned),
                position,
                reason,
            });
        }
    }
}
