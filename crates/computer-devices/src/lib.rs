//! An authenticated computer-page reader and its one-at-a-time phone actions.
//!
//! The caller owns transport, authentication, and secure keys. Feed events and
//! issue effects serially. Never treat a queued mutation as permission to send:
//! call [`Machine::dispatch`] immediately before handing it to the SDK. Neither
//! a reconnect nor a new page can continue an old intent.

mod action;
mod machine;
mod page;
mod wire;

pub use action::*;
pub use machine::Machine;
pub use page::*;
pub use phone_signed::{Pairing, PublicKey};

/// Unique identity allocated by the caller each time a computer page opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PageId(pub u128);

/// Unique identity allocated by the caller for each authenticated session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(pub u128);

/// Correlates an effect and its result, never a service transport effect ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ticket {
    page: PageId,
    session: SessionId,
    sequence: u64,
}

impl Ticket {
    /// The page that issued the effect.
    pub fn page(self) -> PageId {
        self.page
    }

    /// The session the effect belongs to.
    pub fn session(self) -> SessionId {
        self.session
    }

    /// Increasing within the page, including across reconnects.
    pub fn sequence(self) -> u64 {
        self.sequence
    }
}

/// Configured connection identities, separate from anything the page says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    computer: Pairing,
    phone: Pairing,
}

impl Identity {
    /// Both values are distinct lowercase 32-hex pairing fingerprints, not
    /// transport or approval-key fingerprints.
    pub fn new(computer: &str, phone: &str) -> Option<Self> {
        (computer != phone).then_some(())?;
        Some(Self {
            computer: Pairing::new(computer)?,
            phone: Pairing::new(phone)?,
        })
    }
}

/// Operations exposed by the authenticated service on this connection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Operations {
    /// `callosum.computer_page_read`.
    pub read: bool,
    /// `callosum.computer_page_watch`.
    pub watch: bool,
    /// `callosum.phone_rename`.
    pub rename: bool,
    /// `callosum.phone_unpair`.
    pub unpair: bool,
    /// `callosum.phone_introduce`.
    pub introduce: bool,
}

/// Facts from the SDK, never inferred from a page payload or device name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Replace on reconnect, re-pair, or a change to the authenticated peers.
    pub id: SessionId,
    /// Pairing fingerprints authenticated by the SDK, after it has verified
    /// the computer's configured transport key. Never copy page values here.
    pub authenticated: Identity,
    /// The SDK proved this is a production phone session.
    pub production_phone: bool,
    /// The service operations available on this session.
    pub operations: Operations,
    /// The current registered interactive key for this session, if known.
    pub approval_key: Option<PublicKey>,
}

/// The caller's steady-time sample, in milliseconds, not a wall-clock reading.
/// Change `epoch` when readings cannot be compared (for example after reset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// Identifies a continuous steady clock.
    pub epoch: u64,
    /// The current reading on that clock.
    pub steady_ms: u64,
}
