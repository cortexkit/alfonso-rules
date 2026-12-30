use serde_json::{Value, json};

use crate::{
    Buttons, Card, Choice, Detail, End, Event, Key, Notice, Offered, Order, Page, RESUME,
    Reminders, Row, STATUS, Status,
    wire::{self, Snapshot, Summary},
};

const CHANGED: &str = "restore_changed";

#[derive(Clone, Copy, Debug)]
enum Request {
    Discovery { changed: bool },
    Reminders { offset: usize },
    Change,
    Receipt,
    CurrentAfterReceipt,
}

#[derive(Debug)]
struct Flight {
    number: u64,
    request: Request,
}

/// A review belongs to one paired computer for the lifetime of this handle.
#[derive(Debug, Default)]
pub struct Review {
    offered: Option<Offered>,
    open: bool,
    last_number: u64,
    page: Page,
    flight: Option<Flight>,
    // Kept independently of the page and the operation that may be cancelled on close or loss.
    submitted: Option<Summary>,
}

impl Review {
    /// Check a queued change again just before handing it to the connection. Closing the page,
    /// reconnecting or asking the computer which choice it recorded retires the original order,
    /// even for the same run.
    pub fn may_dispatch(&self, number: u64) -> bool {
        self.flight.as_ref().is_some_and(|flight| {
            flight.number == number && matches!(flight.request, Request::Change)
        })
    }

    /// The current display facts. Use the card's key with any actions rendered from it.
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Whether this overview row belongs to the displayed review.
    pub fn belongs(&self, row: &Row) -> bool {
        row.restore_pending
            && self.card().is_some_and(|card| {
                row.run.as_deref() == Some(card.key.run())
                    && row.review_id.as_deref() == Some(card.key.review_id())
            })
    }

    /// Whether this overview row should be listed in the Can go on details.
    pub fn can_go_on(&self, row: &Row) -> bool {
        row.would_resume && self.belongs(row)
    }

    /// Apply one app or transport event, returning the work to dispatch without performing I/O.
    pub fn event(&mut self, event: Event) -> Vec<Order> {
        let order = match event {
            Event::Connected(offered) => {
                self.offered = Some(offered);
                self.reset_page();
                self.discover_or_recover()
            }
            Event::Disconnected => {
                self.offered = None;
                self.reset_page();
                None
            }
            Event::Open => {
                self.open = true;
                self.discover_or_recover()
            }
            Event::Close => {
                self.open = false;
                self.reset_page();
                None
            }
            Event::Refresh if self.open && self.submitted.is_none() => self.discover(false),
            Event::Check if self.open && self.submitted.is_some() && self.flight.is_none() => {
                self.read_receipt()
            }
            Event::OpenCanGoOn(key) if self.details_use(&key) => {
                self.flight = None;
                self.card_mut().expect("displayed card").detail = Some(Detail::CanGoOn);
                None
            }
            Event::OpenReminders(key) if self.details_use(&key) && self.flight.is_none() => {
                self.read_reminders(key, 0)
            }
            Event::NextReminders(key) if self.details_use(&key) && self.flight.is_none() => {
                let offset = self.reminders().and_then(|list| list.next_offset);
                offset.and_then(|offset| self.read_reminders(key, offset))
            }
            Event::Choose { key, choice } => self.choose(&key, choice),
            Event::Answer { number, end } => self.answer(number, end),
            _ => None,
        };
        order.into_iter().collect()
    }

    fn card(&self) -> Option<&Card> {
        match &self.page.status {
            Status::Pending(card) => Some(card),
            _ => None,
        }
    }

    fn card_mut(&mut self) -> Option<&mut Card> {
        match &mut self.page.status {
            Status::Pending(card) => Some(card),
            _ => None,
        }
    }

    fn displayed(&self) -> Option<Summary> {
        self.card().map(|card| Summary {
            run: card.key.run.clone(),
            review_id: card.key.review_id.clone(),
            count: card.count,
            missed: card.missed,
        })
    }

    fn reminders(&mut self) -> Option<&mut Reminders> {
        match &mut self.card_mut()?.detail {
            Some(Detail::Reminders(list)) => Some(list),
            _ => None,
        }
    }

    fn details_use(&self, key: &Key) -> bool {
        self.open
            && self.offers_status()
            && self.submitted.is_none()
            && self
                .flight
                .as_ref()
                .is_none_or(|flight| matches!(flight.request, Request::Reminders { .. }))
            && self.card().is_some_and(|card| &card.key == key)
    }

    fn offers_status(&self) -> bool {
        self.offered.is_some_and(|offered| offered.status)
    }

    fn reset_page(&mut self) {
        self.flight = None;
        if self.open
            && let Some(card) = self.card_mut()
        {
            card.can_press = false;
            card.sending = None;
        } else {
            self.page = Page::default();
        }
        if self.open && !self.offers_status() && self.card().is_none() {
            self.page.status = Status::Unavailable;
        }
        if self.submitted.is_some() {
            self.unknown();
        }
    }

    fn discover_or_recover(&mut self) -> Option<Order> {
        if self.submitted.is_some() {
            if self.flight.is_some() {
                return None;
            }
            return self.read_receipt();
        }
        if self.open {
            return self.discover(false);
        }
        None
    }

    fn number(&mut self) -> Option<u64> {
        self.last_number = self.last_number.checked_add(1)?;
        Some(self.last_number)
    }

    fn start(&mut self, request: Request, operation: &'static str, params: Value) -> Option<Order> {
        let number = self.number()?;
        self.flight = Some(Flight { number, request });
        Some(Order {
            number,
            operation,
            params,
        })
    }

    fn discover(&mut self, changed: bool) -> Option<Order> {
        if let Some(card) = self.card_mut() {
            card.can_press = false;
        } else if !self.offers_status() {
            self.page.status = Status::Unavailable;
        }
        if !self.offers_status() {
            return None;
        }
        self.start(Request::Discovery { changed }, STATUS, json!({}))
    }

    fn read_receipt(&mut self) -> Option<Order> {
        if !self.offers_status() {
            self.unknown();
            return None;
        }
        let params = json!({"run": self.submitted.as_ref()?.run});
        self.page.notice = Some(Notice::Waiting);
        self.start(Request::Receipt, STATUS, params)
    }

    fn read_reminders(&mut self, key: Key, offset: usize) -> Option<Order> {
        let card = self.card_mut()?;
        if !matches!(card.detail, Some(Detail::Reminders(_))) {
            card.detail = Some(Detail::Reminders(Reminders::default()));
        }
        self.start(
            Request::Reminders { offset },
            STATUS,
            json!({"run": key.run, "review_id": key.review_id, "offset": offset}),
        )
    }

    fn choose(&mut self, key: &Key, choice: Choice) -> Option<Order> {
        let card = self.card()?;
        if !self.open
            || &card.key != key
            || !card.can_press
            || (card.buttons == Some(Buttons::Done) && choice != Choice::KeepAllOff)
        {
            return None;
        }
        let summary = self.displayed()?;
        let order = self.start(
            Request::Change,
            RESUME,
            json!({"run": key.run, "review_id": key.review_id, "choice": choice.word()}),
        )?;
        let card = self.card_mut().expect("displayed card");
        card.can_press = false;
        card.sending = Some(choice);
        self.submitted = Some(summary);
        self.page.notice = Some(Notice::Waiting);
        Some(order)
    }

    fn answer(&mut self, number: u64, end: End) -> Option<Order> {
        if self.flight.as_ref()?.number != number {
            return None;
        }
        // Consume before handling the answer; even a malformed answer cannot be completed twice.
        match self.flight.take()?.request {
            Request::Discovery { changed } => self.status_answer(end, changed),
            Request::Reminders { offset } => return self.reminders_answer(end, offset),
            Request::Change => return self.change_answer(end),
            Request::Receipt => return self.receipt_answer(end),
            Request::CurrentAfterReceipt => self.current_answer(end),
        }
        None
    }

    fn status_answer(&mut self, end: End, changed: bool) {
        match snapshot(&end) {
            Some(Snapshot::Pending(summary)) => {
                let changed = changed || self.displayed().is_some_and(|old| old != summary);
                self.show(summary, changed.then_some(Notice::Changed));
            }
            Some(Snapshot::Null) => {
                self.page.status = Status::Empty;
                // A receipt may finish on reconnect before the overview opens. An empty discovery
                // answer need not discard that outcome.
                if !matches!(
                    self.page.notice,
                    Some(Notice::Confirmed(_) | Notice::Unknown { .. })
                ) {
                    self.page.notice = None;
                }
            }
            _ if self.card().is_none() => self.page.status = Status::Unavailable,
            _ => {}
        }
    }

    fn reminders_answer(&mut self, end: End, offset: usize) -> Option<Order> {
        if refused_changed(&end) {
            return self.reminders_changed();
        }
        let End::Answer(bytes) = end else {
            return None;
        };
        let (Snapshot::Pending(summary), fields) = wire::snapshot(&bytes)? else {
            return None;
        };
        let current = self.displayed()?;
        if (summary.run, summary.review_id) != (current.run, current.review_id) {
            return self.reminders_changed();
        }
        if (summary.count, summary.missed) != (current.count, current.missed) {
            return None;
        }
        let (rows, next_offset) = wire::reminder_page(&fields, offset, current.missed)?;
        let list = self.reminders()?;
        if offset == 0 {
            list.rows.clear();
        } else if offset != list.rows.len() || list.next_offset != Some(offset) {
            return None;
        }
        list.rows.extend(rows);
        list.next_offset = next_offset;
        list.complete = next_offset.is_none() && list.rows.len() == current.missed;
        None
    }

    fn reminders_changed(&mut self) -> Option<Order> {
        self.card_mut()?.detail = None;
        self.discover(true)
    }

    fn change_answer(&mut self, end: End) -> Option<Order> {
        match end {
            End::NotSent(causes) => self.definite(Notice::NotSent(causes)),
            End::Refused { code, causes } if code != CHANGED => {
                self.definite(Notice::Refused { code, causes });
            }
            _ => match snapshot(&end).and_then(|result| match result {
                Snapshot::Released(receipt) => self.recorded(receipt),
                _ => None,
            }) {
                Some(choice) => self.confirm(choice),
                None => return self.read_receipt(),
            },
        }
        None
    }

    fn receipt_answer(&mut self, end: End) -> Option<Order> {
        match snapshot(&end) {
            Some(Snapshot::Pending(summary)) => self.recovered(summary),
            Some(Snapshot::Released(receipt)) => {
                if let Some(choice) = self.recorded(receipt) {
                    self.confirm(choice);
                } else {
                    return self.read_current();
                }
            }
            Some(Snapshot::Null) => return self.read_current(),
            None if refused_changed(&end) => return self.read_current(),
            None => self.unknown(),
        }
        None
    }

    fn read_current(&mut self) -> Option<Order> {
        self.start(Request::CurrentAfterReceipt, STATUS, json!({}))
    }

    fn current_answer(&mut self, end: End) {
        match snapshot(&end) {
            Some(Snapshot::Pending(summary)) => self.recovered(summary),
            Some(Snapshot::Null) => {
                self.submitted = None;
                self.page.status = Status::Empty;
                self.unknown();
            }
            _ => self.unknown(),
        }
    }

    fn recorded(&self, receipt: wire::Receipt) -> Option<Choice> {
        let summary = self.submitted.as_ref()?;
        if receipt.run == summary.run && receipt.review_id == summary.review_id {
            receipt.choice
        } else {
            None
        }
    }

    fn confirm(&mut self, choice: Choice) {
        self.submitted = None;
        self.page.status = Status::Empty;
        self.page.notice = Some(Notice::Confirmed(choice));
    }

    fn definite(&mut self, notice: Notice) {
        if let Some(summary) = self.submitted.take() {
            self.show(summary, Some(notice));
        }
    }

    fn recovered(&mut self, summary: Summary) {
        let changed = self.submitted.take().is_some_and(|old| old != summary);
        self.show(summary, changed.then_some(Notice::Changed));
    }

    fn unknown(&mut self) {
        if let Some(card) = self.card_mut() {
            card.sending = None;
        }
        self.page.notice = Some(Notice::Unknown {
            can_check: self.submitted.is_some() && self.offers_status(),
        });
    }

    fn show(&mut self, summary: Summary, notice: Option<Notice>) {
        let Some(presentation) = self.number() else {
            self.page.status = Status::Unavailable;
            return;
        };
        let detail = if self.displayed().is_some_and(|old| old == summary) {
            self.card_mut().and_then(|card| card.detail.take())
        } else {
            None
        };
        let buttons = self
            .offered
            .filter(|offered| self.open && offered.resume)
            .map(|_| {
                if summary.count == 0 {
                    Buttons::Done
                } else {
                    Buttons::Choices
                }
            });
        self.page = Page {
            status: Status::Pending(Card {
                key: Key {
                    run: summary.run,
                    review_id: summary.review_id,
                    presentation,
                },
                count: summary.count,
                missed: summary.missed,
                buttons,
                can_press: buttons.is_some(),
                sending: None,
                detail,
            }),
            notice,
        };
    }
}

fn snapshot(end: &End) -> Option<Snapshot> {
    match end {
        End::Answer(bytes) => wire::snapshot(bytes).map(|(snapshot, _)| snapshot),
        _ => None,
    }
}

fn refused_changed(end: &End) -> bool {
    matches!(end, End::Refused { code, .. } if code == CHANGED)
}
