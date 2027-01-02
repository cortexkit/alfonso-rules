//! The page that belongs to how far it is.

use crate::{
    Button, ButtonKey, Device, Failure, Field, Ground, Link, Look, Named, On, Page, Press, Refusal,
    Row, RowKey, Says, Text, TheirName, Title, kept::Listed,
};

use super::{Adding, Asked, Done, Stage, failure};

/// Which words the rows have on the right.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rows {
    Asked,
    Done,
}

impl Adding {
    /// The page as it stands now.
    pub fn page(&self) -> Page {
        match &self.stage {
            Stage::Entry(note) => self.entry(*note),
            Stage::Looking { .. } | Stage::Exchanging { .. } | Stage::Preparing { .. } => Page {
                texts: vec![Text::Looking],
                second: self.button(Press::Cancel, Look::Plain),
                ..self.empty()
            },
            Stage::Question {
                asked,
                armed,
                busy,
                note,
                ..
            } => self.asking(asked, armed.is_some(), busy.is_some(), note.clone()),
            Stage::StoringDecision { asked, .. }
            | Stage::Sending { asked, .. }
            | Stage::StoringReceipt { asked, .. } => self.adding(asked, false),
            Stage::Approving { asked, slow, .. } => self.adding(asked, *slow),
            Stage::Done(done) => self.done(done),
            Stage::Removing { done, again, .. } if again.is_some() => self.removing(done),
            Stage::Removing {
                done, unsure, note, ..
            } => Page {
                title: Title::Remove,
                texts: vec![if *unsure {
                    Text::MaybeRemoved
                } else {
                    Text::NotRemovedYet
                }],
                note: note.clone(),
                second: self.button(Press::Remove, Look::Red),
                ..self.removing(done)
            },
            Stage::Removed(asked) => Page {
                name: Some(asked.ask.name.clone()),
                title: Title::Removed,
                texts: vec![Text::NothingHappened],
                main: self.button(Press::Close, Look::Strong),
                ..self.empty()
            },
            Stage::ApprovalEnded { reason, name } => self.ended(*reason, name),
            Stage::Failed { why, until, name } => {
                let mut page = self.failed(*why);
                page.name.clone_from(name);
                match why {
                    Failure::TooManyWrong | Failure::TooOften => {
                        page.texts.push(Text::TryAgain(*until));
                    }
                    Failure::Busy | Failure::NotReached => page.texts.push(Text::TryAgain(None)),
                    Failure::ThreeFar => {
                        page.texts
                            .extend([Text::TryAgain(*until), Text::OrSameNetwork]);
                    }
                    _ => {}
                }
                page
            }
            Stage::Shut(page) => (**page).clone(),
        }
    }

    fn empty(&self) -> Page {
        empty(self.on)
    }

    fn button(&self, press: Press, look: Look) -> Option<Button> {
        let checks = matches!(
            press,
            Press::Add | Press::Connect | Press::PressAgainToAdd | Press::PressAgainToConnect
        );
        Some(Button {
            key: ButtonKey {
                page: self.page,
                press,
            },
            press,
            look,
            works: true,
            checks,
        })
    }

    fn gray(&self, press: Press, look: Look) -> Option<Button> {
        self.button(press, look).map(|button| Button {
            works: false,
            ..button
        })
    }

    fn entry(&self, note: Option<Failure>) -> Page {
        let cancel = self.button(Press::Cancel, Look::Plain);
        let text = |usual: Text| vec![note.map_or(usual, Text::Failed)];
        match self.field {
            Field::Scanner if self.camera_forbidden => Page {
                texts: vec![Text::CameraForbidden],
                main: self.button(Press::OpenSettings, Look::Strong),
                second: self.button(Press::TypeCode, Look::Plain),
                ..self.empty()
            },
            Field::Scanner => Page {
                texts: text(Text::PointCamera),
                field: Some(Field::Scanner),
                main: self.button(Press::TypeInstead, Look::Plain),
                second: cancel,
                ..self.empty()
            },
            Field::Digits => Page {
                texts: text(Text::TypeDigits),
                field: Some(Field::Digits),
                main: self.button(Press::Continue, Look::Strong),
                second: cancel,
                ..self.empty()
            },
        }
    }

    fn failed(&self, why: Failure) -> Page {
        let close = |look| self.button(Press::Close, look);
        let again = match self.field {
            Field::Scanner => Press::ScanAgain,
            Field::Digits => Press::TypeAgain,
        };
        let main = match why {
            Failure::Full
            | Failure::Here
            | Failure::Joined
            | Failure::AddedUnknown
            | Failure::ConnectedUnknown
            | Failure::RemovedUnknown => Some(Press::OpenComputers),
            Failure::SignedOut => Some(Press::SignIn),
            // Another code changes nothing about these.
            Failure::TooManyWrong
            | Failure::TooOften
            | Failure::ThreeFar
            | Failure::Deleting
            | Failure::NoKey
            | Failure::SwitchedOff
            | Failure::UpdateHere => None,
            _ => Some(again),
        };
        let (main, second) = match main {
            Some(press) => (self.button(press, Look::Strong), close(Look::Plain)),
            None => (close(Look::Strong), None),
        };
        Page {
            texts: vec![Text::Failed(why)],
            main,
            second,
            ..self.empty()
        }
    }

    fn ended(&self, reason: Refusal, name: &TheirName) -> Page {
        let (why, _) = failure(reason);
        let mut page = self.failed(why);
        page.name = Some(name.clone());
        let (explanation, needs_new_code) = match reason {
            Refusal::SignedOut => (Text::Failed(Failure::SignInFirst), true),
            Refusal::NetworkDiffers => (Text::OtherNetwork, true),
            // These already say what to do instead, or that it's in the account already.
            Refusal::NoRequest
            | Refusal::ChallengeOver
            | Refusal::KeyRetired
            | Refusal::Mistake
            | Refusal::Unknown
            | Refusal::Here
            | Refusal::SwitchedOff => (Text::Failed(why), false),
            Refusal::Full
            | Refusal::Deleting
            | Refusal::NoKey
            | Refusal::TooOften { .. }
            | Refusal::Busy
            | Refusal::Elsewhere
            | Refusal::ThreeFar { .. }
            | Refusal::ThisComputer => (Text::Failed(why), true),
        };
        page.texts = vec![Text::NotAdded, explanation];
        if needs_new_code {
            page.texts.push(Text::UseNewCode);
        }
        page
    }

    /// What the question, “Adding…” and “Done” have in common, so that nothing moves between them.
    fn asked(&self, asked: &Asked, rows: Rows, later: Later) -> Page {
        let ask = &asked.ask;
        Page {
            name: Some(ask.name.clone()),
            rows: self.rows(asked, rows),
            below: self.below(asked, later),
            ..self.empty()
        }
    }

    fn card(&self, asked: &Asked, page: &mut Page) {
        if asked.ask.far {
            page.ground = Ground::Warning;
            page.strong = Some(Text::OtherNetwork);
            let is_seen = asked.place.city.is_some() || asked.place.country.is_some();
            page.texts = vec![if is_seen {
                Text::SeenAt(asked.place.clone())
            } else {
                Text::OnlyYourself
            }];
        } else {
            page.texts = vec![Text::SameNetwork];
        }
    }

    fn asking(&self, asked: &Asked, is_armed: bool, is_busy: bool, note: Option<Text>) -> Page {
        let mut page = self.asked(asked, Rows::Asked, Later::asked(asked));
        self.card(asked, &mut page);
        let only_connects = asked.ask.only_connects;
        let (title, yes, no) = if only_connects {
            (Title::Connect, Press::Connect, Press::NotNow)
        } else {
            (Title::Add, Press::Add, Press::DontAdd)
        };
        let (yes, look) = match (asked.ask.far, is_armed, only_connects) {
            (false, ..) => (yes, Look::Strong),
            (true, false, false) => (Press::AddAnyway, Look::Plain),
            (true, false, true) => (Press::ConnectAnyway, Look::Plain),
            (true, true, false) => (Press::PressAgainToAdd, Look::Plain),
            (true, true, true) => (Press::PressAgainToConnect, Look::Plain),
        };
        page.title = title;
        page.note = note;
        page.main = if is_busy {
            self.gray(yes, look)
        } else {
            self.button(yes, look)
        };
        page.second = self.button(no, Look::Red);
        page
    }

    fn adding(&self, asked: &Asked, is_slow: bool) -> Page {
        let mut page = self.asked(asked, Rows::Asked, Later::asked(asked));
        self.card(asked, &mut page);
        if is_slow {
            page.strong = None;
            page.texts = vec![Text::AlmostDone];
        }
        let far = asked.ask.far;
        let (title, yes) = match (asked.ask.only_connects, far) {
            (false, false) => (Title::Adding, Press::Add),
            (false, true) => (Title::Adding, Press::AddAnyway),
            (true, false) => (Title::Connecting, Press::Connect),
            (true, true) => (Title::Connecting, Press::ConnectAnyway),
        };
        page.title = title;
        page.main = self.gray(yes, if far { Look::Plain } else { Look::Strong });
        page.second = self.button(Press::Close, Look::Plain);
        page
    }

    fn done(&self, done: &Done) -> Page {
        let asked = &done.asked;
        // The service takes it back until the new computer has joined, and not only until the ten minutes are over.
        let can_remove =
            (done.waits_until.is_some() || done.is_time_over) && !asked.ask.only_connects;
        let later = match (done.works_at, done.waits_until) {
            _ if done.is_slow => Later::Asked,
            (Some(at), _) => Later::From { at, can_remove },
            (None, Some(_)) => Later::InTenMinutes { can_remove },
            (None, None) => Later::Now,
        };
        let mut page = self.asked(asked, Rows::Done, later);
        page.title = if asked.ask.only_connects {
            Title::CanConnect
        } else {
            Title::Added
        };
        if !self.continued {
            page.texts = vec![if later == Later::Now && !asked.ask.computers.is_empty() {
                Text::PressContinue
            } else {
                Text::PressContinueOnly
            }];
        }
        page.note.clone_from(&done.note);
        page.main = self.button(Press::Done, Look::Strong);
        page.second = if can_remove {
            self.button(Press::Remove, Look::Red)
        } else if self.on.device != Device::Computer && done.taken_in {
            self.button(Press::Open, Look::Plain)
        } else {
            None
        };
        page
    }

    fn removing(&self, done: &Done) -> Page {
        let later = match done.works_at {
            _ if done.is_slow => Later::Asked,
            Some(at) => Later::From {
                at,
                can_remove: false,
            },
            None => Later::Now,
        };
        Page {
            title: Title::Removing,
            main: self.button(Press::Close, Look::Strong),
            second: self.gray(Press::Remove, Look::Red),
            ..self.asked(&done.asked, Rows::Done, later)
        }
    }

    fn rows(&self, asked: &Asked, rows: Rows) -> Vec<Row> {
        let computers = &asked.ask.computers;
        // A phone without another computer has nothing to list. A computer is one itself.
        if computers.is_empty() && self.on.device != Device::Computer {
            return Vec::new();
        }
        let link = |key: Option<&str>| {
            let found = self.links.iter().find(|(of, _)| of.as_deref() == key);
            found.map(|(_, link)| *link).filter(|_| rows == Rows::Done)
        };
        let says = |link: Option<Link>| {
            Some(match link? {
                Link::Connected => Says::Connected,
                Link::ConnectedWhenOn => Says::ConnectsWhenOn,
                Link::LetsInAt(at) => Says::LetsInAt(at),
                Link::AsksThere => Says::AsksThere,
                Link::NotTaken(_) => Says::NotTaken,
                Link::NeedsUpdate => Says::NeedsUpdate,
                Link::Waiting => return None,
            })
        };
        let others = computers.iter().map(|one| {
            let link = link(Some(&one.key));
            // Once something is known about the connection, that counts: somebody there may have said yes by now.
            let asks_there = one.asks_there && link.is_none();
            Row {
                key: RowKey::Computer(one.key.clone()),
                named: Some(named(one, asked)),
                says: says(link).or(Some(match (one.on_now, rows) {
                    _ if asks_there => Says::AsksThere,
                    (true, _) => Says::OnNow,
                    (false, Rows::Asked) => Says::WhenOnAgain,
                    (false, Rows::Done) => Says::ConnectsWhenOn,
                })),
            }
        });
        let this = Row {
            key: RowKey::ThisDevice,
            named: None,
            says: says(link(None)),
        };
        others.chain([this]).collect()
    }

    fn below(&self, asked: &Asked, later: Later) -> Vec<Text> {
        let ask = &asked.ask;
        let has_list = !ask.computers.is_empty() || self.on.device == Device::Computer;
        let is_first = ask.apart.is_empty() && ask.replaces.is_none();
        let mut texts = Vec::new();
        if has_list {
            // Right below the list, because it says more about that.
            texts.extend([Text::LaterOnes, Text::Gives]);
        }
        texts.extend(match later {
            Later::Now if has_list => None,
            Later::Now if is_first => Some(Text::First),
            Later::Now => Some(Text::OnlyThisDevice),
            Later::Asked => Some(Text::AlmostDone),
            Later::InTenMinutes { can_remove } if has_list => Some(Text::LetInLater { can_remove }),
            Later::InTenMinutes { can_remove } if is_first => Some(Text::FirstLater { can_remove }),
            Later::InTenMinutes { can_remove } => Some(Text::OnlyThisDeviceLater { can_remove }),
            Later::From { at, can_remove } => Some(Text::WorksFrom {
                at,
                can_remove,
                others: has_list,
            }),
        });
        if !has_list {
            texts.push(Text::LaterOnes);
        }
        texts.extend(
            ask.replaces
                .as_ref()
                .map(|old| Text::Replaces(old.name.clone())),
        );
        let mut others = ask.computers.iter().chain(&ask.apart);
        if others.any(|one| looks_like_the_new_one(one, asked)) {
            texts.push(Text::SameName);
        }
        if !ask.apart.is_empty() {
            let apart = ask.apart.iter().map(|one| named(one, asked)).collect();
            texts.push(Text::NotConnectedWith(apart));
        }
        if matches!(self.stage, Stage::Done(_) | Stage::Removing { .. }) {
            let refused = ask.computers.iter().filter_map(|one| {
                self.links.iter().find_map(|(key, link)| match link {
                    Link::NotTaken(why) if key.as_deref() == Some(&one.key) => {
                        Some(Text::NotTaken(named(one, asked), *why))
                    }
                    _ => None,
                })
            });
            texts.extend(refused);
        }
        texts
    }
}

/// A page with nothing but its title.
pub(crate) fn empty(on: On) -> Page {
    Page {
        device: on.device,
        system: on.system,
        check: on.check,
        name: None,
        ground: Ground::Usual,
        title: Title::AddAComputer,
        strong: None,
        texts: Vec::new(),
        field: None,
        rows: Vec::new(),
        below: Vec::new(),
        note: None,
        main: None,
        second: None,
    }
}

/// When the others let the new computer in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Later {
    Now,
    InTenMinutes {
        can_remove: bool,
    },
    From {
        at: i64,
        can_remove: bool,
    },
    /// The service has to say it first.
    Asked,
}

impl Later {
    fn asked(asked: &Asked) -> Self {
        if asked.ask.far {
            Self::InTenMinutes {
                // What was never approved can't be taken back.
                can_remove: !asked.ask.only_connects,
            }
        } else {
            Self::Now
        }
    }
}

fn look(listed: &Listed) -> Option<String> {
    sentences::outside(listed.name.as_str())
}

fn looks_like_the_new_one(one: &Listed, asked: &Asked) -> bool {
    let new = sentences::outside(asked.ask.name.as_str());
    new.is_some() && look(one) == new
}

/// A computer with its short mark, if another one on this page looks the same.
fn named(one: &Listed, asked: &Asked) -> Named {
    let all = asked.ask.computers.iter().chain(&asked.ask.apart);
    let same: Vec<&Listed> = all
        .filter(|other| other.key != one.key && look(other) == look(one))
        .collect();
    let short: String = one.key.chars().take(8).collect();
    let is_alone = same.is_empty() && !looks_like_the_new_one(one, asked);
    let mark = if is_alone && look(one).is_some() {
        None
    } else if same.iter().any(|other| other.key.starts_with(&short)) {
        Some(one.key.clone())
    } else {
        Some(short)
    };
    Named {
        name: one.name.clone(),
        mark,
    }
}
