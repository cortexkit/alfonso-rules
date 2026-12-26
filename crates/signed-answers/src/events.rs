//! The caller reports what happened and carries out the resulting actions.

use crate::{
    Call, Card, CardEnd, CardLine, ChangeId, ComputerId, Millis, Outcome, Records, RecordsLine,
    RecordsState, StorageTrouble, VaultLine, VaultState, VaultYes,
};

/// A caller-assigned submission key, kept with its line across starts. A new press gets a new key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YesKey(pub u64);

/// What a storage action is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    /// The submission that awaits a write acknowledgment.
    Yes(YesKey),
    /// The card whose vault line is to be deleted.
    Vault(Card),
    /// The notification of a card after a vault grant.
    Card(Card),
    /// A signed record batch on its computer, named by its batch key.
    Records(ComputerId, String),
}

/// The contents of one stored line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// An approval on its way to the vault.
    Yes(VaultLine),
    /// An approval on its way from the vault to the card.
    Card(CardLine),
    /// Signed records on their way to a computer.
    Records(RecordsLine),
}

/// What the submission caller knows about its yes before the card starts hearing about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    /// The submission is on storage.
    Kept,
    /// Storage refused the write.
    NotStored(StorageTrouble),
    /// Nothing was sent and nothing will be sent.
    NotSent,
    /// The write may have happened; a restart may have found and sent the line.
    MaybeSent,
}

/// Something the caller or one of its computers has done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// All vault lines found at startup, oldest first. Send even if there were none.
    YesFound(Vec<VaultLine>),
    /// All records lines found at startup, oldest first. Send even if there were none.
    RecordsFound(Vec<RecordsLine>),
    /// A card notification kept after a vault grant. Restore it before `YesFound`.
    CardFound(CardLine),
    /// The person has finished signing an answer.
    Yes {
        /// Identifies this submission through its storage receipt and across restarts.
        key: YesKey,
        /// The caller may have already submitted this answer before a restart.
        may_have_begun: bool,
        /// The already signed answer.
        yes: VaultYes,
    },
    /// The person has signed a batch of records.
    Records(Records),
    /// A vault or records write has completed.
    Stored(Key),
    /// A vault or records write has failed.
    NotStored(Key, StorageTrouble),
    /// A deletion has completed.
    Deleted(Key),
    /// A deletion has failed. The machine retries deletions of vault lines.
    NotDeleted(Key),
    /// A new session with a computer is ready to send.
    SessionUp(ComputerId),
    /// A session has ended. Its outstanding sends are still reported.
    SessionDown(ComputerId),
    /// A computer is no longer paired.
    Unpaired(ComputerId),
    /// There is nobody to tell about grants for cards on this computer.
    CardsGone(ComputerId),
    /// Key registration has ended, in whatever way.
    Registered(ComputerId),
    /// The caller has the outcome of a send. Report each send exactly once.
    Ended(ChangeId, Outcome),
    /// The app has locked. Vault envelopes that surely have not left are withdrawn.
    Locked,
    /// Time has passed, but the caller has not yet drained its queued events.
    Poll,
    /// The caller has drained its queued events. A missing acknowledgment may now count as lost.
    Tick,
}

/// Something the caller should do, in the order emitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Write a line. Vault and records writes must be acknowledged.
    Store(Key, Line),
    /// Delete a line. Vault deletions must be acknowledged.
    Delete(Key),
    /// The fate of a card notification. Delete its line before carrying out subsequent actions.
    CardFinished(CardLine, CardEnd),
    /// The card's computer answered, even if it did not yet accept the notification.
    CardHeard(ComputerId),
    /// Hand off a send immediately, with no wait for unrelated sends.
    Send {
        /// The number to report with the result.
        change: ChangeId,
        /// Where the call goes.
        computer: ComputerId,
        /// The call, including its unchanged parameters.
        call: Call,
        /// How long the transport may take, including time spent waiting for a place to send.
        time: Millis,
    },
    /// Register the caller's key on the vault's computer and report when it ends.
    Register(ComputerId),
    /// Receipt of the original submission, not the result of the vault or card call.
    Receipt(YesKey, Receipt),
    /// The whole current state of a vault approval.
    Vault(Card, VaultState),
    /// The whole current state of a signed records batch.
    Records {
        /// The computer to which the batch goes.
        computer: ComputerId,
        /// The batch key, local to the computer.
        key: String,
        /// The identifying information supplied by the caller for its own page.
        about: String,
        /// The batch's new state.
        state: RecordsState,
    },
    /// This completion didn't belong to an outstanding signed send. No state was changed.
    NotMine(ChangeId, Outcome),
}

/// When an action can run relative to other work the caller owns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The direct effect of the input.
    Input,
    /// The caller should apply it before settling work for individual computers.
    BeforeComputers,
    /// Work for one computer, after the caller has applied the input.
    Computer(ComputerId),
}
