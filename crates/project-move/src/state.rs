//! The way of a move: from the row over the list and the sheet to the one request, and what became of it.

use std::fmt;

use cause_words::Cause;
use sentences::{Language, Millis};
use serde_json::{Value, json};

use crate::{
    Came, Computer, Offers, Order, PreviewId, SendId, SheetId,
    read::{self, Blocker, Heard, Named, Places, Preview, Refusal},
};

/// When the list is read after a lost answer, counted from the loss.
const LOOKS: [Millis; 4] = [2_000, 5_000, 10_000, 20_000];
/// When nobody waits for the last of these lists any more.
const ENOUGH: Millis = 30_000;

/// Moving one project, for as long as its page is open. See the [crate's page](crate) for the whole way.
pub struct Move {
    pub(crate) project: Named,
    pub(crate) computer: Computer,
    pub(crate) language: Language,
    offers: Offers,
    pub(crate) places: Option<Places>,
    /// The last reading of the list has brought nothing, or not all of it.
    is_unread: bool,
    is_open: bool,
    pub(crate) front: Front,
    /// A press that has gone out and whose end isn't known. It lives on when its sheet is closed.
    pub(crate) press: Option<Press>,
    /// The number of the sheet that stands there, and the last one that was given to a preview.
    pub(crate) sheets: u64,
    previews: u64,
    /// The keys of all presses, because a computer answers a known key as it did the first time.
    keys: Vec<String>,
}

/// What stands over the page.
pub(crate) enum Front {
    Nothing,
    List {
        /// The workspace that was tapped last, and its preview that is still on its way.
        asked: Option<(PreviewId, Named)>,
    },
    Sheet(Sheet),
}

pub(crate) struct Sheet {
    pub(crate) to: Named,
    /// The computer has refused an earlier press, because something was different by then.
    pub(crate) has_changed: bool,
    pub(crate) stands: Stands,
}

pub(crate) enum Stands {
    /// A new preview is on its way. What is still shown of the old one can't be pressed.
    Looks {
        asked: PreviewId,
        shown: Option<Box<Preview>>,
    },
    /// Everything is there, and the button can be pressed.
    Asks(Box<Preview>),
    Blocked(Vec<Blocker>),
    /// There's no preview that can be read.
    Unread,
    /// The computer has refused, and nothing was moved by this press.
    Stopped(Why),
    /// The press has gone out. The rest is in [`Move::press`].
    Pressed,
}

/// Why the computer has refused.
pub(crate) enum Why {
    CantAgree,
    Gone,
    WorkspaceGone,
    NotPermitted,
    /// Causes of which at least one has words of its own.
    Causes(Vec<Cause>),
    /// The computer's own sentence.
    Said(String),
    Unsaid,
    /// The press never left this device.
    NotSent,
}

pub(crate) struct Press {
    pub(crate) id: SendId,
    pub(crate) to: Named,
    /// From which its sentences were made, and its digest.
    pub(crate) preview: Box<Preview>,
    params: Value,
    pub(crate) way: Way,
    /// An earlier sending of it has got no answer. So a later no doesn't mean that nothing was moved.
    may_have_arrived: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    /// The computer hasn't answered yet.
    Out,
    /// The answer got lost. The list is read until it shows the move.
    Lost { since: Millis, looks: usize },
    /// The list hasn't shown it. Only the person can send it again.
    Unknown,
}

/// What a code means that isn't a reason to stop.
enum Refused {
    Lost,
    Changed,
    Declined,
    Stopped(Why),
}

/// Without the names.
impl fmt::Debug for Move {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let front = match &self.front {
            Front::Nothing => "the row",
            Front::List { .. } => "the list",
            Front::Sheet(_) => "a sheet",
        };
        let is_out = self.press.is_some();
        write!(
            to,
            "Move({} on {:?}: {front}, pressed: {is_out})",
            self.project.id, self.computer
        )
    }
}

impl Move {
    /// For the page of one project. `id` and `name` are as the app has them; the list of the computer wins as soon as it's there.
    #[must_use]
    pub fn new(id: &str, name: &str, computer: Computer, language: Language) -> Self {
        Self {
            project: Named {
                id: id.to_owned(),
                name: name.to_owned(),
            },
            computer,
            language,
            offers: Offers::default(),
            places: None,
            is_unread: false,
            is_open: false,
            front: Front::Nothing,
            press: None,
            sheets: 0,
            previews: 0,
            keys: Vec::new(),
        }
    }

    /// The page has opened, also when it was open before. It begins anew with what the computer says now.
    #[must_use]
    pub fn opens(&mut self) -> Vec<Order> {
        self.leaves();
        self.is_open = true;
        vec![Order::ReadPlaces]
    }

    /// The page has closed. A press that is out goes on at the computer, and this crate forgets it: the next opening reads what is so.
    pub fn leaves(&mut self) {
        self.is_open = false;
        self.front = Front::Nothing;
        self.press = None;
    }

    /// What the computer offers to this device, at the beginning and whenever it changes.
    pub fn set_offers(&mut self, offers: Offers) {
        self.offers = offers;
        if self.can_move() {
            return;
        }
        // Nothing stays open that could only be pressed in vain. What the computer has said already can still be read.
        let waits = match &self.front {
            Front::List { .. } => true,
            Front::Sheet(sheet) => matches!(sheet.stands, Stands::Looks { .. } | Stands::Asks(_)),
            Front::Nothing => false,
        };
        if waits {
            self.front = Front::Nothing;
        }
    }

    /// The end of a reading of the list, whoever asked for it. After a lost answer it alone says what became of the press.
    pub fn set_places(&mut self, came: Came<'_>) {
        let read = read::places(came);
        if let (Some(new), Some(held)) = (&read, &self.places)
            && new.incarnation == held.incarnation
            && new
                .generation
                .is_some_and(|new| held.generation.is_some_and(|held| new < held))
        {
            // It was asked for before the one that is here.
            return;
        }
        self.is_unread = !read.as_ref().is_some_and(|read| read.is_whole);
        if let Some(read) = read {
            self.places = Some(read);
            self.is_there_now();
        }
        if !self.can_change() && matches!(self.front, Front::List { .. }) {
            self.front = Front::Nothing;
        }
        if let Some(press) = &mut self.press
            && let Way::Lost { looks, .. } = press.way
            && looks == LOOKS.len()
        {
            self.nobody_knows();
        }
    }

    /// Ends what the list has answered: the project is where it was to go.
    fn is_there_now(&mut self) {
        let Some(Some(place)) = self.place() else {
            return;
        };
        let place = place.to_owned();
        let is_settled = |press: &Press| press.way != Way::Out && press.to.id == place;
        if self.press.as_ref().is_some_and(is_settled) {
            self.press_is_over();
        }
        if let Front::Sheet(sheet) = &self.front
            && !matches!(sheet.stands, Stands::Pressed)
            && sheet.to.id == place
        {
            self.front = Front::Nothing;
        }
    }

    /// “Change” was tapped. If a press is still out whose sheet was closed, it stands there again.
    pub fn changes(&mut self) {
        if !self.can_change() || !matches!(self.front, Front::Nothing) {
            return;
        }
        match &self.press {
            Some(press) => {
                let to = press.to.clone();
                self.show(to, false, Stands::Pressed);
            }
            None => self.front = Front::List { asked: None },
        }
    }

    /// A workspace in the list was tapped, by its id. The last tap counts.
    #[must_use]
    pub fn chooses(&mut self, workspace: &str) -> Vec<Order> {
        let Front::List { asked } = &self.front else {
            return Vec::new();
        };
        let is_asked = asked.as_ref().is_some_and(|(_, to)| to.id == workspace);
        let is_here = self.place() == Some(Some(workspace));
        let listed = self.places.iter().flat_map(|places| &places.workspaces);
        let to = listed.into_iter().find(|one| one.id == workspace).cloned();
        let (Some(to), false, false, true) = (to, is_asked, is_here, self.can_change()) else {
            return Vec::new();
        };
        let (id, order) = self.ask_for(&to);
        self.front = Front::List {
            asked: Some((id, to)),
        };
        vec![order]
    }

    /// The main button of the sheet was pressed. `sheet` is the number of the one that stood there when the finger came down, and `key` is a
    /// new one that no request has had before. The sheet's own state says what the press means, and if it needs the key.
    #[must_use]
    pub fn presses(&mut self, sheet: SheetId, key: &str) -> Vec<Order> {
        if sheet != SheetId(self.sheets) {
            return Vec::new();
        }
        match std::mem::replace(&mut self.front, Front::Nothing) {
            Front::Sheet(Sheet {
                to,
                stands: Stands::Asks(preview),
                ..
            }) if self.can_move() && self.press.is_none() && self.is_new(key) => {
                self.keys.push(key.to_owned());
                let id = SendId {
                    key: key.to_owned(),
                    attempt: 1,
                };
                let params = json!({
                    "projectId": self.project.id,
                    "workspaceId": to.id,
                    "crossingLinks": "end",
                    "planDigest": preview.digest,
                    "requestKey": key,
                });
                let order = send(&id, &params);
                self.press = Some(Press {
                    id,
                    to: to.clone(),
                    preview,
                    params,
                    way: Way::Out,
                    may_have_arrived: false,
                });
                self.show(to, false, Stands::Pressed);
                vec![order]
            }
            Front::Sheet(Sheet { to, stands, .. })
                if can_read_again(&stands) && self.can_move() =>
            {
                self.looks_again(to, false, None)
            }
            Front::Sheet(
                sheet @ Sheet {
                    stands: Stands::Pressed,
                    ..
                },
            ) => {
                self.front = Front::Sheet(sheet);
                self.sends_again()
            }
            front => {
                self.front = front;
                Vec::new()
            }
        }
    }

    /// The same press once more, with the same key and the same content. Only the person does that.
    fn sends_again(&mut self) -> Vec<Order> {
        let Some(press) = (self.press.as_mut())
            .filter(|press| press.way == Way::Unknown)
            .filter(|_| self.offers.assign)
        else {
            return Vec::new();
        };
        press.id.attempt = press.id.attempt.saturating_add(1);
        press.way = Way::Out;
        let order = send(&press.id, &press.params);
        self.is_another_sheet();
        vec![order]
    }

    /// The list or the sheet was closed, by its button or in any other way. It never takes anything back: a press that is out stays out.
    pub fn closes(&mut self) {
        let is_unknown = (self.press.as_ref()).is_some_and(|press| press.way == Way::Unknown);
        // The person has read that nobody knows, and goes on with what the list says.
        if is_unknown && self.is_shown() {
            self.press = None;
        }
        self.front = Front::Nothing;
    }

    /// The end of an [`Order::Preview`].
    #[must_use]
    pub fn previewed(&mut self, id: &PreviewId, came: Came<'_>) -> Vec<Order> {
        let (to, has_changed) = match &self.front {
            Front::List {
                asked: Some((asked, to)),
            } if asked == id => (to.clone(), false),
            Front::Sheet(Sheet {
                to,
                has_changed,
                stands: Stands::Looks { asked, .. },
            }) if asked == id => (to.clone(), *has_changed),
            // The person has tapped something else since, or has closed it.
            _ => return Vec::new(),
        };
        let mut orders = Vec::new();
        let stands = match read::preview(came) {
            Heard::Answer(preview)
                if preview.project.id == self.project.id && preview.to.id == to.id =>
            {
                let from = preview.from.as_ref().map(|from| from.id.as_str());
                // Another device has moved it since the list was read.
                if self.place() != Some(from) {
                    orders.push(Order::ReadPlaces);
                }
                if from == Some(to.id.as_str()) {
                    self.front = Front::Nothing;
                    return orders;
                }
                let to = preview.to.clone();
                let stands = if preview.blockers.is_empty() {
                    Stands::Asks(Box::new(preview))
                } else {
                    Stands::Blocked(preview.blockers)
                };
                self.show(to, has_changed, stands);
                return orders;
            }
            Heard::Answer(_) | Heard::NotSent | Heard::Nothing => Stands::Unread,
            Heard::Refused(refusal) => {
                // The list may have the project or the workspace although it's gone.
                orders.push(Order::ReadPlaces);
                // Nothing was sent that could move it, so here this can only mean that the computer isn't ready.
                Stands::Stopped(if refusal.code == "hub_not_ready" {
                    Why::CantAgree
                } else {
                    why(refusal)
                })
            }
        };
        self.show(to, has_changed, stands);
        orders
    }

    /// The end of an [`Order::Send`]. `now` is a time of a clock that only goes forward, in milliseconds, as in [`time`](Self::time).
    #[must_use]
    pub fn ended(&mut self, now: Millis, id: &SendId, came: Came<'_>) -> Vec<Order> {
        if !self.is_open {
            return Vec::new();
        }
        // Of a press that this page has forgotten, only the list says what it did.
        let Some(press) = self.press.as_mut().filter(|press| press.id.key == id.key) else {
            return vec![Order::ReadPlaces];
        };
        let heard = read::assigned(came);
        if let Heard::Answer(done) = &heard
            && done.project == self.project.id
            && done.workspace == press.to.id
        {
            let generation = done.generation;
            self.was_moved(generation);
            return vec![Order::ReadPlaces];
        }
        // A no to an earlier sending says nothing about the one that is out.
        if press.id.attempt != id.attempt {
            return Vec::new();
        }
        let refused = match heard {
            // An answer that can't be read, or that is about something else, says nothing about this press.
            Heard::Answer(_) | Heard::Nothing => Refused::Lost,
            Heard::NotSent => Refused::Stopped(Why::NotSent),
            Heard::Refused(refusal) => refused(refusal),
        };
        let can_be_true = press.may_have_arrived;
        match refused {
            Refused::Lost => {
                press.may_have_arrived = true;
                if press.way != Way::Out {
                    return Vec::new();
                }
                let (since, looks) = (now, 0);
                press.way = Way::Lost { since, looks };
                self.is_another_sheet();
                // A list that came while the press was out can have it already.
                self.is_there_now();
                return if self.press.is_some() {
                    Vec::new()
                } else {
                    vec![Order::ReadPlaces]
                };
            }
            // These would say that nothing was moved, and the first sending can have done it.
            Refused::Stopped(Why::CantAgree | Why::Unsaid | Why::NotSent) if can_be_true => {
                self.nobody_knows();
                self.is_there_now();
                return vec![Order::ReadPlaces];
            }
            _ => {}
        }
        let is_shown = self.is_shown();
        let mut orders = vec![Order::ReadPlaces];
        let Some(press) = self.press.take() else {
            return orders;
        };
        // Who has closed the sheet isn't called back. The row says how it is.
        if !is_shown {
            return orders;
        }
        match refused {
            Refused::Changed => orders.extend(self.looks_again(press.to, true, None)),
            Refused::Declined => {
                orders.extend(self.looks_again(press.to, false, Some(press.preview)));
            }
            Refused::Stopped(why) => self.show(press.to, false, Stands::Stopped(why)),
            Refused::Lost => {}
        }
        orders
    }

    /// Lets time pass. Call it at [`wakes_at`](Self::wakes_at), or as often as you like.
    #[must_use]
    pub fn time(&mut self, now: Millis) -> Vec<Order> {
        let Some(press) = &mut self.press else {
            return Vec::new();
        };
        let Way::Lost { since, looks } = &mut press.way else {
            return Vec::new();
        };
        let passed = now.saturating_sub(*since);
        let due = LOOKS.iter().filter(|look| **look <= passed).count();
        let is_due = due > *looks;
        *looks = due.max(*looks);
        if is_due {
            return vec![Order::ReadPlaces];
        }
        if passed >= ENOUGH {
            self.nobody_knows();
        }
        Vec::new()
    }

    /// When [`time`](Self::time) has something to do next, on the clock of [`ended`](Self::ended).
    #[must_use]
    pub fn wakes_at(&self) -> Option<Millis> {
        let Way::Lost { since, looks } = self.press.as_ref()?.way else {
            return None;
        };
        Some(since.saturating_add(LOOKS.get(looks).copied().unwrap_or(ENOUGH)))
    }

    /// The id of the workspace in which the project is. The inner `None`: it belongs to none. The outer one: nobody knows.
    pub(crate) fn place(&self) -> Option<Option<&str>> {
        let places = self.places.as_ref()?;
        let mut ours = (places.projects.iter()).filter(|one| one.named.id == self.project.id);
        let (ours, twin) = (ours.next()?, ours.next());
        twin.is_none().then_some(ours.workspace.as_deref())
    }

    /// Whether “Change” stands in the row.
    pub(crate) fn can_change(&self) -> bool {
        let is_elsewhere = |place: Option<&str>| {
            let places = self.places.iter().flat_map(|places| &places.workspaces);
            places.into_iter().any(|one| Some(one.id.as_str()) != place)
        };
        self.is_open && self.can_move() && !self.is_unread && self.place().is_some_and(is_elsewhere)
    }

    /// Whether the computer offers both operations.
    pub(crate) fn can_move(&self) -> bool {
        self.offers.preview && self.offers.assign
    }

    pub(crate) fn can_send_again(&self) -> bool {
        self.offers.assign
    }

    fn is_new(&self, key: &str) -> bool {
        !key.trim().is_empty() && !self.keys.iter().any(|used| used == key)
    }

    fn is_shown(&self) -> bool {
        matches!(
            &self.front,
            Front::Sheet(Sheet {
                stands: Stands::Pressed,
                ..
            })
        )
    }

    fn show(&mut self, to: Named, has_changed: bool, stands: Stands) {
        self.front = Front::Sheet(Sheet {
            to,
            has_changed,
            stands,
        });
        self.is_another_sheet();
    }

    fn is_another_sheet(&mut self) {
        self.sheets = self.sheets.saturating_add(1);
    }

    fn ask_for(&mut self, to: &Named) -> (PreviewId, Order) {
        self.previews = self.previews.saturating_add(1);
        let id = PreviewId {
            number: self.previews,
            workspace: to.id.clone(),
        };
        let params = json!({"project_id": self.project.id, "workspace_id": to.id});
        let order = Order::Preview {
            id: id.clone(),
            params,
        };
        (id, order)
    }

    fn looks_again(
        &mut self,
        to: Named,
        has_changed: bool,
        shown: Option<Box<Preview>>,
    ) -> Vec<Order> {
        if !self.can_move() {
            self.front = Front::Nothing;
            return Vec::new();
        }
        let (asked, order) = self.ask_for(&to);
        self.show(to, has_changed, Stands::Looks { asked, shown });
        vec![order]
    }

    fn nobody_knows(&mut self) {
        if let Some(press) = &mut self.press {
            press.way = Way::Unknown;
            self.is_another_sheet();
        }
    }

    fn press_is_over(&mut self) {
        if self.is_shown() {
            self.front = Front::Nothing;
        }
        self.press = None;
    }

    /// The computer has said that the project is there now. `generation` is the number of the list that has it so.
    fn was_moved(&mut self, generation: Option<u64>) {
        let to = self.press.as_ref().map(|press| press.to.id.clone());
        self.press_is_over();
        let Some(places) = &mut self.places else {
            return;
        };
        // The computer answers a known key as it did the first time, and the project can have been moved on since.
        if generation.is_some_and(|new| places.generation.is_some_and(|held| new <= held)) {
            return;
        }
        let ours = (places.projects.iter_mut()).find(|one| one.named.id == self.project.id);
        if let Some(ours) = ours {
            ours.workspace = to;
        }
        // A list that was asked for before the move has a lower number, and is dropped when it comes.
        places.generation = generation.or(places.generation);
    }
}

fn send(id: &SendId, params: &Value) -> Order {
    Order::Send {
        id: id.clone(),
        key: id.key.clone(),
        params: params.clone(),
    }
}

/// Whether the main button of such a sheet asks for a new preview. Nothing can be moved by that.
pub(crate) fn can_read_again(stands: &Stands) -> bool {
    matches!(
        stands,
        Stands::Unread | Stands::Stopped(Why::CantAgree | Why::NotSent)
    )
}

/// What a no to a press means.
fn refused(refusal: Refusal) -> Refused {
    match refusal.code.as_str() {
        // The computer has sent the change on to the others and doesn't know what became of it. The second code comes before that, too, and
        // nothing in it says which of the two it is.
        "hub_write_unsettled" | "hub_not_ready" => Refused::Lost,
        _ if refusal.may_have_begun => Refused::Lost,
        "operator_approval_stale" => Refused::Changed,
        // The person has said no or nothing, or the check wasn't possible.
        "operator_declined"
        | "operator_confirmation_declined"
        | "operator_presence_unavailable"
        | "operator_confirmation_busy" => Refused::Declined,
        _ => Refused::Stopped(why(refusal)),
    }
}

fn why(refusal: Refusal) -> Why {
    match refusal.code.as_str() {
        "hub_unavailable"
        | "identity_log_enabling"
        | "identity_log_contended"
        | "epoch_key_unavailable" => Why::CantAgree,
        "not_found" => Why::Gone,
        "unknown_workspace" => Why::WorkspaceGone,
        "write_not_permitted" => Why::NotPermitted,
        _ if refusal.causes.iter().any(crate::words::is_known) => Why::Causes(refusal.causes),
        _ => match (refusal.message, refusal.causes) {
            (Some(message), _) => Why::Said(message),
            (None, causes) if !causes.is_empty() => Why::Causes(causes),
            _ => Why::Unsaid,
        },
    }
}
