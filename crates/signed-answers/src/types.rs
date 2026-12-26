//! Values supplied by the caller or returned to it.

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// The time on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never jumps and goes on while the phone sleeps; on Android that is `CLOCK_BOOTTIME`. All waits count
    /// on it. Where it starts doesn't matter.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It goes out with a change, and says after a start how old a thing is.
    pub real: Millis,
}

/// A paired computer. The caller gives out the numbers and never uses one again for another computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComputerId(pub u32);

/// One send of a change, from [`crate::Action::Send`] to [`crate::Event::Ended`]. Each send has a number of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChangeId(
    /// A number from the range of the sender that issued it.
    pub u64,
);

/// One call to a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// Without the parameters, which can hold words of the person.
impl std::fmt::Debug for Call {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.operation == "consent.answer" && self.params.contains("\"inputs\":") {
            return write!(f, "Call({} {}, sealed)", self.service, self.operation);
        }
        write!(
            f,
            "Call({} {}, {} bytes)",
            self.service,
            self.operation,
            self.params.len()
        )
    }
}

/// How a send has ended, as the client library says it.
#[derive(Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The service has answered.
    Ran(Answer),
    /// Surely nothing has happened.
    DidNotRun {
        /// The service, or the whole computer, is being updated and will be there again in a moment.
        updating: bool,
    },
    /// Nobody knows whether it ran.
    Unknown,
    /// It has run, and its answer is longer than the phone takes. Whether it was refused isn't known either. Sent again, the answer
    /// would be as long.
    LeftOut,
}

/// What a service has answered.
#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    /// The body of the answer, bare or inside `{"result": ...}`.
    Body(Vec<u8>),
    /// The code of a refusal, its `detail` as JSON if there is one, and its message.
    Refused {
        /// The code.
        code: String,
        /// The detail.
        detail: Option<Vec<u8>>,
        /// The message beside the code. It's never shown, and it says nothing here. For the page of an approval it can
        /// name what is wrong.
        message: Option<String>,
    },
}

impl std::fmt::Debug for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ran(answer) => write!(f, "Ran({answer:?})"),
            Self::DidNotRun { updating } => write!(f, "DidNotRun(updating: {updating})"),
            Self::Unknown => f.write_str("Unknown"),
            Self::LeftOut => f.write_str("LeftOut"),
        }
    }
}

/// Without the body and the message, which can hold words of the person or of a Fonso.
impl std::fmt::Debug for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Body(body) => write!(f, "Body({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
        }
    }
}

/// Why a line couldn't be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageTrouble {
    /// The phone's storage is full.
    Full,
    /// The storage has refused for another reason.
    Other,
}
