//! What the page is told about a yes that has gone to the Credential Vault.
//!
//! The app's own chain brings a yes to the vault and then to its card, and it decides what each answer means. The page only
//! shows it. So these types say the same as the chain's, and nothing here tries, repeats or judges anything.

use service_answers::VaultCode;

/// How a yes to a card stands with the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultNews {
    /// The computer that has the card.
    pub computer: String,
    /// The card's id there.
    pub id: String,
    /// The round that the person has answered.
    pub round: u64,
    /// How it stands.
    pub stage: VaultStage,
}

/// One state of the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultStage {
    /// The vault is being asked.
    Asking,
    /// It may have heard it, and nobody knows what it has made of it.
    Unsure,
    /// It has allowed it, and the card's computer has to hear that now.
    Telling,
    /// It has allowed it, and that's the end.
    Allowed {
        /// The requests that it has refused.
        left_out: Vec<LeftOut>,
        /// The card knows of it, or doesn't need to any more.
        heard: bool,
    },
    /// It has allowed nothing, or not all of a yes that needs all.
    NotAllowed {
        /// The requests that it would have allowed.
        granted: Vec<String>,
        /// The others.
        refused: Vec<LeftOut>,
    },
    /// It has refused the whole yes. Nothing was allowed.
    Refused(VaultCode),
    /// Nobody can say whether it was allowed, and nobody can find out.
    MayBeAllowed,
    /// It never counted and is too old to count now. The person can say yes once more.
    NeedsAnotherYes,
    /// It never counted, and the request is over.
    TooLate,
}

/// A request that the vault hasn't allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// Its id.
    pub request: String,
    /// The vault's code.
    pub code: VaultCode,
}

impl VaultStage {
    /// The vault is still being asked, or its answer is being passed on. What the card says meanwhile waits for the end.
    pub(crate) fn is_under_way(&self) -> bool {
        matches!(self, Self::Asking | Self::Unsure | Self::Telling)
    }

    /// The person can say yes again, or the card is over. Nothing of this yes has to be remembered then.
    fn is_forgotten(&self) -> bool {
        !self.is_under_way() && !matches!(self, Self::Allowed { .. } | Self::MayBeAllowed)
    }
}

/// How each yes stands that has gone to a vault since the app was started, also when no page of its card is open. A page that
/// is opened later has to know it, or it would offer a second yes.
#[derive(Debug, Default)]
pub(crate) struct Known(Vec<VaultNews>);

impl Known {
    fn place(&self, computer: &str, id: &str) -> Option<usize> {
        (self.0.iter()).position(|news| news.computer == computer && news.id == id)
    }

    pub fn of(&self, computer: &str, id: &str) -> Option<&VaultNews> {
        self.0.get(self.place(computer, id)?)
    }

    /// Takes the newest state over. One about an earlier round of the card is no news.
    pub fn takes(&mut self, news: &VaultNews) -> bool {
        if let Some(place) = self.place(&news.computer, &news.id) {
            if self
                .0
                .get(place)
                .is_some_and(|known| news.round < known.round)
            {
                return false;
            }
            self.0.remove(place);
        }
        if !news.stage.is_forgotten() {
            self.0.push(news.clone());
        }
        true
    }

    pub fn forget(&mut self, computer: &str, id: &str) {
        if let Some(place) = self.place(computer, id) {
            self.0.remove(place);
        }
    }
}
