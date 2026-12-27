//! The served card that a typed view was made from. It is for display, not for sending an answer.

use std::{fmt, sync::Arc};

use serde_json::Value;
use service_answers::Json;

use crate::{Glance, Page, raw::Object};

/// A card from the computer, for a reader of its words.
#[derive(Clone, PartialEq, Eq)]
pub struct Served {
    card: Arc<Value>,
    filed_by: Option<String>,
}

impl Served {
    pub(crate) fn read(raw: &Json, card: &Object<'_>) -> Option<Self> {
        let filed_by = card.glance::<String>("requesterLabel");
        let filed_by = filed_by
            .as_deref()
            .and_then(|label| label.strip_prefix("reserved:"))
            .filter(|module| !module.is_empty())
            .map(str::to_owned);
        Some(Self {
            card: Arc::new(serde_json::from_str(raw.get()).ok()?),
            filed_by,
        })
    }

    /// The card as the computer served it.
    pub fn card(&self) -> &Value {
        &self.card
    }

    /// The module Approvals says filed it, if Approvals names one.
    pub fn filed_by(&self) -> Option<&str> {
        self.filed_by.as_deref()
    }

    pub(crate) fn words(&self) -> Option<&Value> {
        self.card.get("words")
    }
}

impl fmt::Debug for Served {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Served")
            .field("filed_by", &self.filed_by)
            .finish_non_exhaustive()
    }
}

/// The page and the card it shows, taken together before another event can change them.
#[derive(Debug)]
pub struct PageReading<'a> {
    pub(crate) page: Page,
    pub(crate) served: Option<&'a Served>,
}

impl PageReading<'_> {
    /// The typed page to draw, and the only one to use for taps.
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// The ordinary card this page shows, if there is one.
    pub fn served(&self) -> Option<&Served> {
        self.served
    }

    /// Draw a page without a served card, for example an app's preview of a page.
    pub fn without_served(page: Page) -> Self {
        Self { page, served: None }
    }
}

/// A list row with the card it was read from.
#[derive(Debug, PartialEq, Eq)]
pub struct GlanceReading {
    pub(crate) glance: Glance,
    pub(crate) served: Option<Served>,
}

impl GlanceReading {
    /// The typed row to draw.
    pub fn glance(&self) -> &Glance {
        &self.glance
    }

    /// Keep the typed row without its original card.
    pub fn into_glance(self) -> Glance {
        self.glance
    }

    /// The ordinary card this row shows, if there is one.
    pub fn served(&self) -> Option<&Served> {
        self.served.as_ref()
    }

    /// Draw a row without a served card, for example an app's preview of a row.
    pub fn without_served(glance: Glance) -> Self {
        Self {
            glance,
            served: None,
        }
    }
}
