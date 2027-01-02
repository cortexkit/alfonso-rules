//! The public list: from the disk, and page after page from the registry.
//!
//! One walk through all pages takes several requests, and it can break off at any of them. What it has found then takes the
//! place of what was known of the same packages. The rest stays where it was and counts as earlier.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::Millis;

use crate::{
    events::{FetchId, Fetched, Kept, Order},
    json::Unexpected,
    limits,
    link::Named,
    names::PackageId,
    public::{Listing, read_page},
    turn::{Rest, Turn},
};

/// The only computer in the internet that is ever asked.
pub const HOST: &str = "catalog.cortexkit.io";

/// A row of the public list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub listing: Arc<Listing>,
    /// It has come in the last walk, since the person has opened the catalog.
    pub is_new: bool,
}

/// Why the public list couldn't be read as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PublicTrouble {
    /// The registry didn't answer.
    NoAnswer,
    /// It has answered with this status instead of a list.
    Refused {
        /// The status.
        status: u16,
    },
    /// What it has sent isn't a list that can be read.
    Unreadable,
    /// Its pages don't come to an end.
    Endless,
}

/// The public list, as far as it's known.
#[derive(Debug, Default)]
pub(crate) struct Public {
    pub rows: Vec<Listed>,
    /// The time of day of the last walk that came to the end. Each row is at least as new.
    pub read_at: Option<Millis>,
    /// How many packages of the last walk couldn't be read.
    pub unreadable: u32,
    /// The last walk broke off, so there may be packages that nobody has seen.
    pub is_cut: bool,
    pub trouble: Option<PublicTrouble>,
    walk: Option<Walk>,
    /// When the last walk came to the end, on the steady clock.
    ended_at: Option<Millis>,
    rest: Rest,
    /// It has failed, and it's tried again when the rest is over.
    is_owed: bool,
}

/// A walk that is under way.
#[derive(Debug)]
struct Walk {
    fetch: FetchId,
    until: Millis,
    /// The page that is asked for has a cursor.
    has_cursor: bool,
    pages: u32,
    found: Vec<Arc<Listing>>,
    places: HashMap<PackageId, usize>,
    cursors: HashSet<Arc<str>>,
    unreadable: Vec<Option<PackageId>>,
    /// It was begun anew because the registry didn't know its cursor any more.
    is_second: bool,
}

/// The path of one page. Letters, digits and four signs stand for themselves, and everything else is written as numbers: some
/// servers would read a plus as a space.
fn path(cursor: Option<&str>) -> String {
    let mut path = format!("/v1/browse?limit={}", limits::PAGE);
    if let Some(cursor) = cursor {
        path.push_str("&cursor=");
        for byte in cursor.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                path.push(char::from(byte));
            } else {
                path.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    path
}

impl Public {
    pub fn is_reading(&self) -> bool {
        self.walk.is_some()
    }

    /// Whether every package that there is stands in it, by a walk that has ended since the person has opened the catalog.
    pub fn is_whole_and_new(&self) -> bool {
        !self.is_cut
            && self.unreadable == 0
            && self.trouble.is_none()
            && self.ended_at.is_some()
            && self.rows.iter().all(|row| row.is_new)
    }

    pub fn named(&self, name: &str) -> Named {
        let ids = self.rows.iter().map(|row| &row.listing.id);
        if let Some(id) = ids.into_iter().find(|id| &*id.name == name) {
            return Named::Here(id.clone());
        }
        if self.is_whole_and_new() && !self.is_reading() {
            return Named::Missing;
        }
        // Before the first walk nothing has gone wrong either.
        let has_failed = self.trouble.is_some() || self.is_cut || self.ended_at.is_some();
        if self.is_reading() || !has_failed {
            Named::Reading
        } else {
            Named::NotKnown
        }
    }

    /// The person looks at the catalog.
    pub fn opens(&mut self, turn: &mut Turn) {
        if self.walk.is_some() {
            return;
        }
        let is_fresh =
            |ended: Millis| turn.now.steady < ended.saturating_add(limits::PUBLIC_IS_FRESH);
        if self.trouble.is_none() && !self.is_cut && self.ended_at.is_some_and(is_fresh) {
            return;
        }
        self.is_old();
        self.rest = Rest::default();
        self.begins(false, turn);
    }

    pub fn tries_again(&mut self, turn: &mut Turn) {
        if self.walk.is_none() {
            self.rest = Rest::default();
            self.begins(false, turn);
        }
    }

    /// Nobody looks any more. What a walk has found so far isn't lost.
    pub fn closes(&mut self, turn: &mut Turn) {
        if let Some(walk) = self.walk.take() {
            turn.act(Order::ForgetFetch(walk.fetch));
            self.breaks_off(walk, None, turn);
        }
        self.is_owed = false;
    }

    /// The phone has a connection again, or so it seems. That's worth a try.
    pub fn may_go_on(&mut self) {
        if self.trouble == Some(PublicTrouble::NoAnswer) {
            self.is_owed = true;
            self.rest = Rest::default();
        }
    }

    pub fn restore(
        &mut self,
        rows: Vec<Listed>,
        read_at: Option<Millis>,
        unreadable: u32,
        is_cut: bool,
    ) -> bool {
        if self.walk.is_some() || self.read_at.is_some() || !self.rows.is_empty() {
            return false;
        }
        self.rows = rows;
        self.read_at = read_at;
        self.unreadable = unreadable;
        self.is_cut = is_cut;
        true
    }

    /// Whether something about it has changed.
    pub fn go_on(&mut self, is_open: bool, turn: &mut Turn) -> bool {
        if let Some(until) = self.walk.as_ref().map(|walk| walk.until)
            && turn.is_overdue(until)
        {
            let walk = self.walk.take().expect("it was there");
            turn.act(Order::ForgetFetch(walk.fetch));
            self.fails(walk, PublicTrouble::NoAnswer, turn);
            return true;
        }
        if is_open && self.is_owed && self.walk.is_none() && self.rest.is_over(turn) {
            self.begins(false, turn);
            return true;
        }
        false
    }

    fn begins(&mut self, is_second: bool, turn: &mut Turn) {
        self.is_owed = false;
        let fetch = asks(None, turn);
        self.walk = Some(Walk {
            fetch,
            until: turn.lost_at(),
            has_cursor: false,
            pages: 0,
            found: Vec::new(),
            places: HashMap::new(),
            cursors: HashSet::new(),
            unreadable: Vec::new(),
            is_second,
        });
    }

    /// Returns whether it was awaited.
    pub fn fetched(&mut self, fetch: FetchId, fetched: Fetched, turn: &mut Turn) -> bool {
        let Some(mut walk) = self.walk.take_if(|walk| walk.fetch == fetch) else {
            return false;
        };
        let trouble = match fetched {
            Fetched::NoAnswer => PublicTrouble::NoAnswer,
            // The list has changed so much that the registry doesn't know the place any more.
            Fetched::Answer(400, _) if walk.has_cursor && !walk.is_second => {
                self.breaks_off(walk, self.trouble, turn);
                self.begins(true, turn);
                return true;
            }
            Fetched::Answer(200, body) => match read_page(&body.0) {
                Ok(page) => {
                    walk.pages += 1;
                    for listing in page.listings {
                        walk.finds(listing);
                    }
                    walk.unreadable.extend(page.unreadable);
                    match page.cursor {
                        None => {
                            self.ends(walk, turn);
                            return true;
                        }
                        Some(cursor)
                            if walk.pages < limits::PAGES
                                && walk.cursors.insert(cursor.clone()) =>
                        {
                            walk.fetch = asks(Some(&cursor), turn);
                            walk.until = turn.lost_at();
                            walk.has_cursor = true;
                            // Without a whole list from before, the pages stand there as they come.
                            if self.read_at.is_none() {
                                self.takes(walk.found.clone(), |_| true);
                            }
                            self.walk = Some(walk);
                            return true;
                        }
                        Some(_) => PublicTrouble::Endless,
                    }
                }
                Err(unexpected) => {
                    self.notes(unexpected, turn);
                    PublicTrouble::Unreadable
                }
            },
            Fetched::Answer(status, _) => PublicTrouble::Refused { status },
        };
        self.fails(walk, trouble, turn);
        true
    }

    fn notes(&self, unexpected: Unexpected, turn: &mut Turn) {
        turn.act(Order::Note(None, unexpected));
    }

    /// What is there counts as earlier from now on.
    fn is_old(&mut self) {
        for row in &mut self.rows {
            row.is_new = false;
        }
    }

    fn ends(&mut self, walk: Walk, turn: &mut Turn) {
        self.unreadable = u32::try_from(walk.unreadable.len()).unwrap_or(u32::MAX);
        // One whose new row can't be read isn't gone.
        let stays: HashSet<PackageId> = walk.unreadable.into_iter().flatten().collect();
        self.takes(walk.found, |id| stays.contains(id));
        self.is_cut = false;
        self.trouble = None;
        self.read_at = Some(turn.now.real);
        self.ended_at = Some(turn.now.steady);
        self.rest = Rest::default();
        turn.act(Order::Keep(Kept::Public));
    }

    fn fails(&mut self, walk: Walk, trouble: PublicTrouble, turn: &mut Turn) {
        self.breaks_off(walk, Some(trouble), turn);
        // The same would come again from a list without an end.
        let is_worth_it = trouble != PublicTrouble::Endless;
        self.is_owed = !self.rest.failed(turn) && is_worth_it;
    }

    fn breaks_off(&mut self, walk: Walk, trouble: Option<PublicTrouble>, turn: &mut Turn) {
        self.trouble = trouble.or(self.trouble);
        if walk.pages == 0 {
            // Nothing was found. After a failure nobody knows any more whether the rows still hold. If the person has only left,
            // they stand as they stood: the next opening may read nothing, because the last whole walk was a moment ago.
            if trouble.is_some() {
                self.is_old();
            }
            return;
        }
        self.takes(walk.found, |_| true);
        self.is_cut = true;
        turn.act(Order::Keep(Kept::Public));
    }

    /// Puts what a walk has found in the place of the list. A row from before that isn't in it either goes, or it `stays` behind
    /// the one that it stood behind.
    fn takes(&mut self, found: Vec<Arc<Listing>>, stays: impl Fn(&PackageId) -> bool) {
        let ids: HashSet<&PackageId> = found.iter().map(|listing| &listing.id).collect();
        let mut behind: HashMap<Option<PackageId>, Vec<Listed>> = HashMap::new();
        let mut last = None;
        for row in std::mem::take(&mut self.rows) {
            if ids.contains(&row.listing.id) {
                last = Some(row.listing.id.clone());
            } else if stays(&row.listing.id) {
                let row = Listed {
                    is_new: false,
                    ..row
                };
                behind.entry(last.clone()).or_default().push(row);
            }
        }
        self.rows = behind.remove(&None).unwrap_or_default();
        for listing in &found {
            self.rows.push(new(listing));
            // Most of the time there's nothing.
            if !behind.is_empty()
                && let Some(rows) = behind.remove(&Some(listing.id.clone()))
            {
                self.rows.extend(rows);
            }
        }
    }
}

fn asks(cursor: Option<&str>, turn: &mut Turn) -> FetchId {
    let fetch = FetchId(turn.number());
    turn.act(Order::Fetch {
        fetch,
        path: path(cursor),
        time: limits::CALL,
    });
    fetch
}

fn new(listing: &Arc<Listing>) -> Listed {
    Listed {
        listing: listing.clone(),
        is_new: true,
    }
}

impl Walk {
    /// A package can come twice when the list changes between two pages. The later row counts, in the place of the first.
    fn finds(&mut self, listing: Listing) {
        match self.places.get(&listing.id) {
            Some(at) => self.found[*at] = Arc::new(listing),
            None => {
                self.places.insert(listing.id.clone(), self.found.len());
                self.found.push(Arc::new(listing));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::path;

    #[test]
    fn a_cursor_can_never_become_another_part_of_the_request() {
        assert_eq!(path(None), "/v1/browse?limit=50");
        assert_eq!(path(Some("Wz_-~.1")), "/v1/browse?limit=50&cursor=Wz_-~.1");
        assert_eq!(
            path(Some("a+b/c=&q=x#é ")),
            "/v1/browse?limit=50&cursor=a%2Bb%2Fc%3D%26q%3Dx%23%C3%A9%20"
        );
    }
}
