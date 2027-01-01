//! What the app does next.

use crate::{Code, Find, Kept, PairingCode, TheirName};

/// What the person said yes to. It's made from the page as it stood at the press, and every order of one yes has the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// The new computer's request.
    pub request: String,
    /// What the new computer calls itself, exactly as it came.
    pub name: TheirName,
    /// It's in the account already, so it only gets connected. Then nothing is approved at the service.
    pub only_connects: bool,
    /// It comes from another network. Then the others let it in after ten minutes (`effective_after_ms` is `600000`, otherwise `0`).
    pub from_other_network: bool,
    /// The computers with which it gets connected, by their keys. No others, whatever this device is paired with by now.
    pub computers: Vec<String>,
    /// The earlier entry of the same computer that this one replaces, by its key.
    pub replaces: Option<String>,
}

/// Something to do now. Orders of one call are carried out one after the other, and none waits for another's answer.
///
/// Each number comes once. The answer to an order brings it back. An app that can't answer says `NoAnswer`. After half a minute without
/// anything the crate takes that for the answer, once [`Event::Woke`](crate::Event::Woke) comes. Some orders have another time:
/// [`Do::Exchange`] and [`Do::Store`] have a minute, [`Do::AwaitReceipt`] has a minute from the moment when the decision was stored, and
/// [`Do::Check`] and [`Do::TakeBack`] have none, because a person stands before the system's check. A question ends with its request,
/// also while [`Do::Check`] is open.
#[derive(Debug, PartialEq, Eq)]
pub enum Do {
    /// Take up the request with these four digits at the service, and read the new computer's first message. Then
    /// [`Event::Found`](crate::Event::Found).
    LookUp {
        /// Return it with the answer.
        number: u64,
        /// What goes to the service.
        find: Find,
    },
    /// Run the exchange once with this code, up to the new computer's description. Then [`Event::Exchanged`](crate::Event::Exchanged).
    Exchange {
        /// Return it with the answer, and with every later [`Event::Network`](crate::Event::Network).
        number: u64,
        /// The code. It's in no other order.
        code: Code,
    },
    /// Let the service prepare what will be signed for this decision, and hear whether it would accept it. Keep what it gives for
    /// [`Do::Check`]; only the last one counts. Then [`Event::Prepared`](crate::Event::Prepared).
    Prepare {
        /// Return it with the answer.
        number: u64,
        /// The request.
        request: String,
        /// Ask for `other` and not for `same`.
        from_other_network: bool,
    },
    /// Let the system check that it's the person, and sign with that what this decision needs. Send nothing yet. Then
    /// [`Event::Checked`](crate::Event::Checked).
    Check {
        /// Return it with the answer.
        number: u64,
        /// What the person says yes to.
        decision: Decision,
    },
    /// Store this under its request, in the place of what is stored there, so that it survives a restart. The bytes that belong to it go
    /// with it in the same step: message 3, the signed approval, and the statements. Then [`Event::Stored`](crate::Event::Stored).
    ///
    /// That the person takes a computer back is stored again until it has worked, because a restart would take that computer in otherwise.
    Store {
        /// Return it with the answer.
        number: u64,
        /// What to store.
        kept: Kept,
    },
    /// Send the decision to the new computer. Every time with exactly the stored bytes. Then [`Event::Sent`](crate::Event::Sent).
    Send {
        /// Return it with the answer.
        number: u64,
        /// The decision. A later order of the same yes has the same one.
        decision: Decision,
    },
    /// Read until the new computer's receipt is there, with pauses of your own, or until [`Do::Decline`] comes for this request.
    /// Then [`Event::Receipt`](crate::Event::Receipt).
    AwaitReceipt {
        /// Return it with the answer.
        number: u64,
        /// The request.
        request: String,
    },
    /// Send the signed approval to the service. It comes once [`Do::HandOut`] has its first answer, or after five seconds. Every time with exactly
    /// the stored bytes. Then [`Event::Approved`](crate::Event::Approved).
    ///
    /// It also comes when the service has the approval already: after a restart, and once more when the time is over until which the others
    /// don't let the new computer in. Then the same bytes only tell how it stands. So keep them until [`Do::Forget`], and give the answer of
    /// that moment, never one from before.
    Approve {
        /// Return it with the answer.
        number: u64,
        /// The request.
        request: String,
    },
    /// Hand the signed statements to the service and to the computers that are connected. On a computer: let Connected Devices introduce the
    /// new one to them. Every time the stored bytes. Then [`Event::HandedOut`](crate::Event::HandedOut) with what the service said.
    HandOut {
        /// Return it with the answer.
        number: u64,
        /// The request.
        request: String,
    },
    /// Take the approval back at the service. It needs a signature of its own, for which the system may check the person. After an answer that
    /// got lost, send the same bytes as long as the service takes them. Then [`Event::TakenBack`](crate::Event::TakenBack).
    ///
    /// **It can come while the app isn't in front:** after a restart, or for a page that was closed. An app that can't show the check at the
    /// moment answers [`TakenBack::NotSent`](crate::TakenBack::NotSent), or keeps the order until it's in front again. Never `Stopped`, which
    /// is only the person's own no. After `NotSent` the order comes again by itself after a pause, and at once after
    /// [`Event::Online`](crate::Event::Online), which an app can also give when it comes to the front.
    TakeBack {
        /// Return it with the answer.
        number: u64,
        /// The request.
        request: String,
    },
    /// Read the account's list of additions and find the row of this request. Then [`Event::Standing`](crate::Event::Standing). Only
    /// [`Added`](crate::Added) gives it.
    ReadAdds {
        /// Return it with the answer.
        number: u64,
        /// The request.
        request: String,
    },
    /// End the request at the service without an approval, and tell the new computer no if the exchange has come so far. Then
    /// [`Event::Declined`](crate::Event::Declined).
    Decline {
        /// Return it with the answer.
        number: u64,
        /// The request. `None` if the look-up is still under way: then it's the one that it takes, once its answer is there, or none.
        request: Option<String>,
    },
    /// The new computer is one of this device's own from now on: take it into the list of computers and connect with it. It comes once the
    /// service has the approval and the computer isn't held back any more. **It can come twice,** also after a restart, and the second time
    /// there's nothing to do.
    ///
    /// Other devices can still take it back. So keep three facts about it, and ask [`afterwards()`](crate::afterwards()) each time that you
    /// have read the account's list.
    TakeIn {
        /// The request.
        request: String,
    },
    /// The new computer isn't one of this device's own: end everything that this device has stored about it. It comes after it was taken back,
    /// here or elsewhere, when it never came for its approval, or when the program behind the app ended the approval. **It can come twice,**
    /// and also without a [`Do::TakeIn`] before it.
    TakeOut {
        /// The request.
        request: String,
    },
    /// Delete what is stored under this request.
    Forget {
        /// The request.
        request: String,
    },
    /// Close the page, or put the card away. What goes on by itself goes on: keep the [`Adding`](crate::Adding) and its timer.
    Close,
    /// Open the settings of the device, where the camera can be allowed.
    OpenSettings,
    /// Open the page with the person's computers.
    OpenComputers,
    /// Open the page of the new computer.
    OpenComputer {
        /// Its request.
        request: String,
    },
    /// Open the page on which a computer is removed from the account, for the one of this request. It's only given for one that has joined.
    OpenRemoval {
        /// Its request.
        request: String,
    },
    /// Open the page on which the person signs in.
    SignIn,
    /// Close the page and go on with the app's own pairing: the person has scanned, typed or pasted the code of a computer on which somebody
    /// has chosen “Add a phone”. Hand it over as if it had been read there, so that nobody is asked for the camera or the code again. That
    /// pairing says itself if the code is no longer good.
    PairInstead(PairingCode),
}
