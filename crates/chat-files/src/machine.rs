//! The files of all owners: takes an event, applies it, and then looks at what is due.

use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{
    Address, ComputerId, FileId, FileTrouble, FilesSay, Millis, NotRun, Outcome, Part, Standing,
    Wanted,
};
use upload_pieces::{
    ANSWER, DAMAGED, FIRST_PIECE, LEAST_PIECE, NEXT_TRY, Piece, PieceForm, Speed, There, pause,
};
use upload_pieces::{
    ATTACHMENT_APPEND, ATTACHMENT_BEGIN, ATTACHMENT_BYTES, ATTACHMENT_COMMIT, ATTACHMENT_STATUS,
    FolderRefusal, LEAST_ATTACHMENT_PIECE, NewAttachment, NewUpload, UPLOAD_ABORT, UPLOAD_BEGIN,
    UPLOAD_CHUNK, UPLOAD_FINISH, UPLOAD_PLACE, UPLOAD_STATUS, UploadRefusal, attachment_piece,
    named_attachment, named_upload, read_begun_attachment, read_begun_upload, read_committed,
    read_finished_upload, read_placed_upload, read_refused_upload, upload_piece,
};

use crate::events::{
    Action, Call, CallId, Event, File, Kept, OwnerId, PhotosSay, Progress, Write, WriteId,
};
use crate::fits::Limits;
use crate::limits::{HOW_PHOTOS_GO, LARGEST_PIECE, MAKING_SMALLER, UPLOAD_ENDS};
use crate::load::{End, Load, Next, Order, To, Upload, What, Writing};
use crate::photos;

const OCCIPITAL: &str = "occipital";
const PREFRONTAL: &str = "prefrontal";

/// The files on their way to the computers. See the [crate] for how it's used.
#[derive(Debug, Default)]
pub struct Files {
    owners: BTreeMap<OwnerId, Owner>,
    lanes: BTreeMap<ComputerId, Lane>,
    flights: BTreeMap<CallId, Flight>,
    /// What each chat takes in one message, as far as it was said.
    limits: BTreeMap<Address, Limits>,
    /// After a write that failed, the next one isn't before this.
    storage_at: Option<Millis>,
    now: Millis,
    wake: Option<Millis>,
    is_tick: bool,
    actions: Vec<Action>,
    last_number: u64,
    /// Counts the calls, so that owners can take turns.
    turns: u64,
}

#[derive(Debug, Default)]
struct Owner {
    files: Vec<Load>,
    /// What nobody has got an answer to yet.
    wanted: Option<Order>,
    /// When it had its last turn.
    turn: u64,
    /// What was told last.
    progress: Option<Progress>,
}

/// A computer. It gets one call at a time.
#[derive(Debug)]
struct Lane {
    is_here: bool,
    is_busy: bool,
    /// How large the next piece is.
    speed: Speed,
    /// The session carries no more of a file for a chat in one call.
    most: Option<u64>,
    /// See [`Event::CarriesPhotos`]. `None` until it was said in this session.
    photos: Option<Option<u64>>,
    /// When the session has begun.
    since: Millis,
    /// Uploads that nobody needs any more, the oldest first.
    given_up: Vec<GivenUp>,
}

impl Default for Lane {
    fn default() -> Self {
        Self {
            is_here: false,
            is_busy: false,
            speed: Speed::new(LARGEST_PIECE),
            most: None,
            photos: None,
            since: 0,
            given_up: Vec::new(),
        }
    }
}

impl Lane {
    /// The most bytes of a photo for a question that go as they are in one call. `None` when they have to go as base64.
    fn raw_photos(&self) -> Option<u64> {
        let most = self.photos.flatten();
        most.filter(|most| *most >= LEAST_ATTACHMENT_PIECE)
    }

    /// The largest pieces of a photo for a question that can go in this session.
    fn largest_photo_piece(&self) -> u64 {
        self.raw_photos().unwrap_or(LEAST_ATTACHMENT_PIECE)
    }
}

#[derive(Debug)]
struct GivenUp {
    upload: String,
    until: Millis,
    again_at: Option<Millis>,
    tries: u32,
}

/// A call that has no answer yet.
#[derive(Debug)]
struct Flight {
    computer: ComputerId,
    /// It counts as lost after this.
    until: Millis,
    /// When it has left.
    since: Millis,
    about: About,
}

#[derive(Debug)]
enum About {
    /// A file, by its id: the owner can get another name meanwhile.
    File {
        file: FileId,
        to: To,
        /// The upload that it names. None for [`What::Begin`].
        upload: Option<String>,
        what: What,
    },
    Abort {
        upload: String,
    },
}

/// What the owner hears when a file can't go on.
pub(crate) enum Halt {
    /// The file begins anew.
    Anew,
    Stop(FileTrouble),
    /// It isn't about the file.
    NotAboutIt,
}

impl Files {
    /// Goes on where the app was when it ended. `kept` has the files in the order that they have for their owner.
    ///
    /// Nothing happens before the first [`Event::Bring`] and the first [`Event::Computer`].
    pub fn start(kept: Vec<Kept>, now: Millis) -> Self {
        let mut files = Self {
            now,
            ..Self::default()
        };
        for Kept {
            owner,
            file,
            record,
        } in kept
        {
            let owner = files.owners.entry(owner).or_default();
            owner.files.push(Load::new(file, record));
        }
        files
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is a clock in milliseconds that only runs forward, also while the device sleeps. It's the time at which the
    /// event is handled. A time earlier than the last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Action> {
        self.now = self.now.max(now);
        self.is_tick = matches!(event, Event::Tick);
        match event {
            Event::Has { owner, files } => self.has(owner, files),
            Event::Bring { owner, wanted } => {
                let files = wanted.files.clone();
                self.bring(owner, Order::Chat(wanted), &files);
            }
            Event::BringPhotos {
                owner,
                computer,
                photos,
            } => {
                let order = Order::Questions(computer);
                self.bring(owner, order, &photos);
            }
            Event::Rest(owner) => {
                if let Some(owner) = self.owners.get_mut(&owner) {
                    owner.wanted = None;
                }
            }
            Event::Renamed { old, new } => {
                if let Some(mut owner) = self.owners.remove(&old) {
                    if owner.progress.take().is_some() {
                        self.actions.push(Action::Progress(old));
                    }
                    self.owners.insert(new, owner);
                }
            }
            Event::Free { owner, may_be_used } => self.free(&owner, may_be_used),
            Event::Leaves(number) => {
                if let Some(flight) = self.flights.get_mut(&number) {
                    flight.since = self.now;
                }
            }
            Event::Ended(number, outcome) => self.ended(number, &outcome),
            Event::NotReadable(number) => self.not_readable(number),
            Event::Smaller { file, made } => self.smaller(&file, made),
            Event::Stored(number) => self.stored(number, true),
            Event::NotStored(number) => self.stored(number, false),
            Event::Computer(computer, standing) => self.computer(computer, standing),
            Event::Carries {
                computer,
                max_bytes,
            } => {
                // Nought would be no session at all.
                self.lanes.entry(computer).or_default().most = Some(max_bytes.max(1));
            }
            Event::CarriesPhotos {
                computer,
                max_bytes,
            } => {
                self.lanes.entry(computer).or_default().photos = Some(max_bytes);
            }
            Event::Takes { chat, limits } => {
                self.limits.insert(chat, limits);
            }
            Event::Tick => {}
        }
        self.finish()
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait for.
    /// Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.wake
    }

    /// How far the files of an owner are. `None` while nobody waits for them.
    pub fn progress(&self, owner: &OwnerId) -> Option<Progress> {
        self.owners.get(owner)?.progress
    }

    // The owners

    fn has(&mut self, id: OwnerId, files: Vec<File>) {
        let is_known = self.owners.get(&id).is_some_and(|owner| {
            let ids = owner.files.iter().map(|load| &load.file.id);
            ids.eq(files.iter().map(|file| &file.id))
        });
        if is_known {
            return;
        }
        // A file belongs to one owner. An earlier one was never stored, or has given it back.
        let ids: BTreeSet<&FileId> = files.iter().map(|file| &file.id).collect();
        let is_earlier = |(other, owner): (&OwnerId, &Owner)| {
            let has_one = owner.files.iter().any(|load| ids.contains(&load.file.id));
            (*other == id || has_one).then(|| other.clone())
        };
        let earlier: Vec<_> = self.owners.iter().filter_map(is_earlier).collect();
        // The person has added a photo to an answer or taken one out. What is known of the others is still good, and only
        // begins with the file itself when it's one for a chat.
        let mut known = Vec::new();
        if let Some(owner) = self.owners.get_mut(&id) {
            let is_photo = |load: &mut Load| {
                let to = load.kept.upload.as_ref().map(|upload| &upload.to);
                matches!(to, Some(To::Questions(_)))
            };
            known.extend(owner.files.extract_if(.., is_photo));
        }
        for other in earlier {
            self.free(&other, true);
        }
        let mut load = |file: File| {
            let place = known.iter().position(|load| load.file == file);
            place.map_or_else(|| Load::new(file, None), |place| known.swap_remove(place))
        };
        let owner = Owner {
            files: files.into_iter().map(&mut load).collect(),
            ..Owner::default()
        };
        self.owners.insert(id, owner);
    }

    fn bring(&mut self, id: OwnerId, order: Order, files: &[FileId]) {
        let owner = self.owners.get(&id);
        let ids = owner.map(|owner| owner.files.iter().map(|load| &load.file.id));
        // The owner goes with exactly the files that it knows of, or not at all.
        if !ids.is_some_and(|ids| ids.eq(files)) {
            let is_there = |id: &&FileId| {
                owner.is_some_and(|owner| owner.files.iter().any(|load| load.file.id == **id))
            };
            let missing = files.iter().find(|id| !is_there(id)).or(files.first());
            let missing = missing.cloned().unwrap_or_else(|| FileId::new(""));
            return self.stop(id, order, missing, FileTrouble::NotOnThisDevice, None);
        }
        if let Some(owner) = self.owners.get_mut(&id) {
            if let Order::Questions(_) = order {
                for load in &mut owner.files {
                    let upload = load.kept.upload.as_ref();
                    load.is_unsure = upload.is_some_and(|upload| upload.end.is_some());
                }
            }
            owner.wanted = Some(order);
        }
    }

    /// The owner hears that this file can't be brought.
    fn stop(
        &mut self,
        owner: OwnerId,
        order: Order,
        file: FileId,
        why: FileTrouble,
        code: Option<String>,
    ) {
        self.actions.push(match order {
            Order::Chat(Wanted { to, .. }) => {
                let says = FilesSay::Stopped { why, code };
                Action::Say { owner, to, says }
            }
            Order::Questions(computer) => Action::PhotosSay {
                owner,
                computer,
                says: PhotosSay::Stopped {
                    photo: file,
                    why,
                    code,
                },
            },
        });
    }

    fn free(&mut self, id: &OwnerId, may_be_used: bool) {
        let Some(owner) = self.owners.remove(id) else {
            return;
        };
        if owner.progress.is_some() {
            self.actions.push(Action::Progress(id.clone()));
        }
        for load in owner.files {
            if let Some(upload) = load.kept.upload {
                self.give_up(upload, may_be_used);
            }
        }
    }

    /// The computer needn't keep this upload any more.
    fn give_up(&mut self, upload: Upload, may_be_used: bool) {
        let is_nothing_to_give_up = match upload.end {
            None => false,
            Some(End::Attachment(_)) => may_be_used,
            // It belongs to the project now.
            Some(End::Path(_)) => true,
        };
        // Nobody can throw away a photo for a question. It ends by itself.
        if let To::Chat(chat) = upload.to
            && !is_nothing_to_give_up
        {
            self.abort(chat.computer, upload.id);
        }
    }

    fn abort(&mut self, computer: ComputerId, upload: String) {
        let until = self.now.saturating_add(UPLOAD_ENDS);
        let lane = self.lanes.entry(computer).or_default();
        lane.given_up.push(GivenUp {
            upload,
            until,
            again_at: None,
            tries: 0,
        });
    }

    fn load(&mut self, file: &FileId) -> Option<(&OwnerId, &mut Option<Order>, &mut Load)> {
        self.owners.iter_mut().find_map(|(id, owner)| {
            let load = owner.files.iter_mut().find(|load| load.file.id == *file)?;
            Some((id, &mut owner.wanted, load))
        })
    }

    // The answers

    fn computer(&mut self, computer: ComputerId, standing: Standing) {
        let lane = self.lanes.entry(computer.clone()).or_default();
        lane.is_here = standing == Standing::Here;
        lane.most = None;
        lane.photos = None;
        lane.since = self.now;
        match standing {
            Standing::Here => {
                lane.speed.new_session();
                for given_up in &mut lane.given_up {
                    given_up.again_at = None;
                }
            }
            Standing::Away => return,
            Standing::NotPaired => {
                lane.given_up.clear();
                return;
            }
        }
        for owner in self.owners.values_mut() {
            if owner.wanted.as_ref().map(Order::computer) == Some(&computer) {
                let files = owner.files.iter_mut();
                files.for_each(|load| load.way.pause.goes_well());
            }
        }
    }

    fn take_flight(&mut self, number: CallId) -> Option<Flight> {
        let flight = self.flights.remove(&number)?;
        if let Some(lane) = self.lanes.get_mut(&flight.computer) {
            lane.is_busy = false;
        }
        Some(flight)
    }

    fn not_readable(&mut self, number: CallId) {
        let Some(flight) = self.take_flight(number) else {
            return;
        };
        if let About::File {
            file,
            upload: Some(upload),
            ..
        } = flight.about
        {
            self.halt(
                &file,
                Some(&upload),
                Halt::Stop(FileTrouble::NotOnThisDevice),
                None,
            );
        }
    }

    fn ended(&mut self, number: CallId, outcome: &Outcome) {
        let Some(flight) = self.take_flight(number) else {
            return;
        };
        match flight.about {
            About::Abort { upload } => self.has_aborted(&flight.computer, upload, outcome),
            About::File {
                file,
                to,
                upload: None,
                ..
            } => self.has_begun(&file, to, outcome),
            About::File {
                file,
                to,
                upload: Some(upload),
                what,
            } => {
                if let What::Piece { length, .. } = what {
                    let took = self.now.saturating_sub(flight.since);
                    // The pieces of a photo for a question have had their size since it began.
                    let its = self.load(&file).and_then(|(.., load)| {
                        let upload = load.kept.upload.as_ref();
                        upload.filter(|upload| matches!(upload.to, To::Questions(_)))
                    });
                    let whole = its.map(Upload::piece_bytes);
                    if let Some(lane) = self.lanes.get_mut(&flight.computer) {
                        lane.speed.learn((length, whole), took, outcome);
                    }
                }
                match to {
                    To::Chat(_) => self.has_answered(&file, &upload, what, outcome),
                    To::Questions(_) => {
                        self.has_answered_about_a_photo(&file, &upload, what, outcome)
                    }
                }
            }
        }
    }

    fn has_aborted(&mut self, computer: &ComputerId, upload: String, outcome: &Outcome) {
        let now = self.now;
        let Some(lane) = self.lanes.get_mut(computer) else {
            return;
        };
        let Some(place) = lane.given_up.iter().position(|it| it.upload == upload) else {
            return;
        };
        match outcome {
            // Whatever it says, asking again would change nothing.
            Outcome::Answered(_) | Outcome::Refused { .. } => {
                lane.given_up.remove(place);
            }
            Outcome::DidNotRun(_) | Outcome::Unknown | Outcome::LeftOut => {
                if let Some(given_up) = lane.given_up.get_mut(place) {
                    given_up.tries = given_up.tries.saturating_add(1);
                    given_up.again_at = Some(now.saturating_add(pause(given_up.tries)));
                }
            }
        }
    }

    fn has_begun(&mut self, file: &FileId, to: To, outcome: &Outcome) {
        // With the pieces that the computer has already, if that's known.
        let begun = match (outcome, &to) {
            (Outcome::Answered(body), To::Chat(chat)) => {
                let begun = read_begun_upload(body.as_bytes()).ok();
                begun.map(|begun| (Upload::new(chat.clone(), begun), Some(There::UpTo(0))))
            }
            (Outcome::Answered(body), To::Questions(computer)) => {
                let begun = read_begun_attachment(body.as_bytes()).ok();
                begun.map(|begun| {
                    let there = (!begun.goes_on).then(|| There::Pieces(BTreeSet::new()));
                    (Upload::for_questions(computer.clone(), begun), there)
                })
            }
            _ => None,
        };
        let now = self.now;
        // The Fonso can move while the call is out. What its last chat says is no answer of the one that is wanted now.
        let is_of_another = self.load(file).is_some_and(|(_, wanted, _)| {
            let wanted = wanted.as_ref();
            wanted.is_some_and(|wanted| wanted.to() != to)
        });
        if begun.is_none() && is_of_another {
            return;
        }
        if let (To::Questions(_), Some((upload, _))) = (&to, &begun) {
            // The computer gives the same one for the same bytes. Two files never share it: the answer that comes first uses it
            // up, and one answer with the same id twice is refused.
            let id = upload.id.clone();
            let others = self.owners.values_mut().flat_map(|owner| &mut owner.files);
            for other in others.filter(|other| other.file.id != *file) {
                let its = other.kept.upload.as_ref().map(|its| &its.to);
                if its == Some(&to) {
                    other.hands_over(&id);
                }
            }
        }
        let operation = operation(&to, What::Begin);
        let load = self.load(file).map(|(.., load)| load);
        let load = load.filter(|load| load.kept.upload.is_none());
        match (load, begun) {
            (Some(load), Some((upload, there))) => load.has_begun(upload, there),
            // Nobody waits for it any more.
            (None, Some((upload, _))) => self.give_up(upload, false),
            (None, None) => {}
            (Some(load), None) => match outcome {
                Outcome::Refused { code, detail } => {
                    let halt = match to {
                        To::Chat(_) => refused(What::Begin, load, code, detail.as_deref(), now),
                        To::Questions(_) => photos::refused(What::Begin, load, code, now),
                    };
                    self.refused(file, None, halt, operation, outcome);
                }
                Outcome::DidNotRun(NotRun::TooLarge | NotRun::NotOffered) => {
                    self.refused(file, None, Some(Halt::NotAboutIt), operation, outcome);
                }
                // After a lost answer there may be an upload that nobody knows. It ends by itself.
                _ => load.way.pause.pauses(now),
            },
        }
    }

    /// The answer to a call that names an upload.
    fn has_answered(&mut self, file: &FileId, upload: &str, what: What, outcome: &Outcome) {
        let now = self.now;
        let Some((.., load)) = self.load(file) else {
            return;
        };
        if load.kept.upload.as_ref().map(|it| &it.id[..]) != Some(upload) {
            return;
        }
        let mut halt = None;
        match outcome {
            Outcome::Answered(body) => {
                let body = body.as_bytes();
                let is_read = match what {
                    What::Begin => true,
                    What::Piece { .. } | What::Status => match read_committed(body) {
                        Ok(committed) => {
                            if !load.way.is_at(committed, what.begins_at()) {
                                halt = Some(Halt::Anew);
                            } else if committed > load.file.size {
                                // It can't be this file.
                                halt = Some(is_damaged(load));
                            }
                            true
                        }
                        Err(_) => false,
                    },
                    What::Finish => read_finished_upload(body)
                        .map(|finished| load.has_finished(finished))
                        .is_ok(),
                    What::Place => read_placed_upload(body)
                        .map(|path| {
                            load.has_finished(upload_pieces::FinishedUpload::Placed { path });
                        })
                        .is_ok(),
                };
                if !is_read {
                    load.way.is_lost(what.begins_at(), now);
                }
            }
            Outcome::Refused { code, detail } => {
                halt = refused(what, load, code, detail.as_deref(), now);
            }
            Outcome::DidNotRun(NotRun::NoConnection | NotRun::NotReady | NotRun::Restoring) => {
                load.way.pause.pauses(now)
            }
            Outcome::DidNotRun(NotRun::TooLarge) if matches!(what, What::Piece { length, .. } if length > LEAST_PIECE) =>
            {
                // The next piece is smaller.
            }
            Outcome::DidNotRun(NotRun::TooLarge | NotRun::NotOffered) => {
                halt = Some(Halt::NotAboutIt);
            }
            // With an answer that was too long, the piece may be there or not. The computer is asked how much it has, in both cases.
            Outcome::Unknown | Outcome::LeftOut => {
                load.way.is_lost(what.begins_at(), now);
            }
        }
        self.refused(file, Some(upload), halt, upload_operation(what), outcome);
    }

    /// The same for a photo for a question.
    fn has_answered_about_a_photo(
        &mut self,
        file: &FileId,
        upload: &str,
        what: What,
        outcome: &Outcome,
    ) {
        let now = self.now;
        let Some((.., load)) = self.load(file) else {
            return;
        };
        if load.kept.upload.as_ref().map(|it| &it.id[..]) != Some(upload) {
            return;
        }
        let halt = photos::answered(what, load, outcome, now);
        self.refused(file, Some(upload), halt, photo_operation(what), outcome);
    }

    fn refused(
        &mut self,
        file: &FileId,
        upload: Option<&str>,
        halt: Option<Halt>,
        operation: &'static str,
        outcome: &Outcome,
    ) {
        if let Some(halt) = halt {
            self.halt(file, upload, halt, Some((operation, outcome)));
        }
    }

    /// The file can't go on like this.
    fn halt(
        &mut self,
        file: &FileId,
        upload: Option<&str>,
        halt: Halt,
        heard: Option<(&'static str, &Outcome)>,
    ) {
        let now = self.now;
        let code = match heard {
            Some((_, Outcome::Refused { code, .. })) => Some(code.clone()),
            _ => None,
        };
        let is_gone_already = matches!(
            code.clone().map(UploadRefusal::from),
            Some(
                UploadRefusal::Unknown
                    | UploadRefusal::Expired
                    | UploadRefusal::NotYours
                    | UploadRefusal::Gone
                    | UploadRefusal::Sent
            )
        );
        let Some((owner, wanted, load)) = self.load(file) else {
            return;
        };
        let owner = owner.clone();
        if load.kept.upload.as_ref().map(|it| &it.id[..]) != upload {
            return;
        }
        let mut old = None;
        let trouble = match halt {
            Halt::Anew => {
                old = load.begins_anew(now);
                None
            }
            Halt::Stop(why) => {
                let stays = match why {
                    // The same upload can be finished when there's space, or when the folder is allowed.
                    FileTrouble::NoSpace => true,
                    FileTrouble::NotPermitted => {
                        let upload = load.kept.upload.as_ref();
                        upload.is_some_and(|upload| upload.checks_folder)
                    }
                    _ => false,
                };
                if !stays {
                    old = load.begins_anew(now);
                }
                // When the person sends it again, everything is counted anew.
                load.kept.damaged = 0;
                load.way.has_finished();
                load.way.pause.goes_well();
                Some(Err(why))
            }
            Halt::NotAboutIt => heard.map(|(operation, outcome)| Ok((operation, outcome.clone()))),
        };
        let trouble = trouble.and_then(|trouble| Some((wanted.take()?, trouble)));
        if let Some(old) = old.filter(|_| !is_gone_already) {
            self.give_up(old, false);
        }
        match trouble {
            None => {}
            Some((order, Err(why))) => self.stop(owner, order, file.clone(), why, code),
            Some((Order::Chat(wanted), Ok((operation, outcome)))) => {
                self.actions.push(Action::Say {
                    owner,
                    to: wanted.to,
                    says: FilesSay::Refused { operation, outcome },
                });
            }
            Some((Order::Questions(computer), Ok((operation, outcome)))) => {
                self.actions.push(Action::PhotosSay {
                    owner,
                    computer,
                    says: PhotosSay::Refused { operation, outcome },
                });
            }
        }
    }

    fn smaller(&mut self, file: &FileId, made: Option<File>) {
        let now = self.now;
        let Some((.., load)) = self.load(file) else {
            return;
        };
        if load.smaller_until.take().is_none() {
            // It has taken too long, and the photo goes as it is.
            return;
        }
        let to = load.kept.upload.as_ref().map(|upload| upload.to.clone());
        load.kept.is_small_for = match to {
            Some(To::Chat(chat)) => Some(chat),
            Some(To::Questions(_)) | None => None,
        };
        let Some(made) = made.filter(|made| made.id == *file) else {
            return;
        };
        load.file = made;
        load.is_replaced = true;
        load.is_changed = true;
        let old = load.begins_anew(now);
        load.way.has_finished();
        if let Some(old) = old {
            self.give_up(old, false);
        }
    }

    // The storage

    fn stored(&mut self, number: WriteId, is_stored: bool) {
        let mut is_ours = false;
        for load in self.owners.values_mut().flat_map(|owner| &mut owner.files) {
            let Some(writing) = load.writing.take_if(|writing| writing.number == number) else {
                continue;
            };
            is_ours = true;
            if !is_stored {
                load.is_changed = true;
                load.is_replaced |= writing.is_replaced;
            }
        }
        if is_ours {
            self.storage_at = (!is_stored).then(|| self.now.saturating_add(NEXT_TRY));
        }
    }

    fn store(&mut self) {
        let needs_it = |load: &&mut Load| load.is_changed && load.writing.is_none();
        let mut loads: Vec<_> = self
            .owners
            .values_mut()
            .flat_map(|owner| &mut owner.files)
            .filter(needs_it)
            .collect();
        if loads.is_empty() {
            return;
        }
        if let Some(at) = self.storage_at {
            if at > self.now {
                self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
                return;
            }
            self.storage_at = None;
        }
        self.last_number += 1;
        let number = WriteId(self.last_number);
        let mut changes = Vec::with_capacity(loads.len());
        for load in &mut loads {
            changes.push(load.change());
            load.writing = Some(Writing {
                number,
                is_replaced: load.is_replaced,
            });
            load.is_changed = false;
            load.is_replaced = false;
        }
        self.actions
            .insert(0, Action::Write(Write { number, changes }));
    }

    // What is due

    fn finish(&mut self) -> Vec<Action> {
        self.wake = None;
        self.end_what_is_over();
        self.drop_what_is_useless();
        self.look_at_the_limits();
        for (owner, order, parts) in self.look_at_the_owners() {
            self.actions.push(match order {
                Order::Chat(Wanted { to, .. }) => {
                    let says = FilesSay::Ready(parts);
                    Action::Say { owner, to, says }
                }
                Order::Questions(computer) => {
                    let id = |part| match part {
                        Part::Attachment { id, .. } | Part::Path(id) => id,
                    };
                    let says = PhotosSay::There(parts.into_iter().map(id).collect());
                    Action::PhotosSay {
                        owner,
                        computer,
                        says,
                    }
                }
            });
        }
        self.call();
        self.store();
        self.show();
        std::mem::take(&mut self.actions)
    }

    /// Whether this moment has come. If it hasn't, somebody has to wake us then.
    fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// The same for the end of something that can still get its answer. Only a [`Event::Tick`], which comes last, says that
    /// it's over. Otherwise the answer could be waiting in the caller's queue.
    fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            self.wake = Some(until);
        }
        self.is_tick
    }

    fn end_what_is_over(&mut self) {
        let calls: Vec<_> = self
            .flights
            .iter()
            .map(|(number, flight)| (*number, flight.until))
            .collect();
        for (number, until) in calls {
            if self.is_overdue(until) {
                self.ended(number, &Outcome::Unknown);
            }
        }
        let photos: Vec<_> = self
            .owners
            .values()
            .flat_map(|owner| &owner.files)
            .filter_map(|load| Some((load.file.id.clone(), load.smaller_until?)))
            .collect();
        for (file, until) in photos {
            if self.is_overdue(until) {
                self.smaller(&file, None);
            }
        }
        let now = self.now;
        for lane in self.lanes.values_mut() {
            lane.given_up.retain(|given_up| given_up.until > now);
        }
    }

    /// An upload for another chat is worth nothing, and neither is one that the computer has used up.
    fn drop_what_is_useless(&mut self) {
        let now = self.now;
        let mut dropped = Vec::new();
        for owner in self.owners.values_mut() {
            let Some(order) = &owner.wanted else {
                continue;
            };
            let (to, spent) = match order {
                Order::Chat(wanted) => (order.to(), &wanted.spent[..]),
                Order::Questions(_) => (order.to(), &[][..]),
            };
            let lane = self.lanes.get(order.computer());
            let largest = lane.filter(|lane| lane.is_here && lane.photos.is_some());
            let largest = largest.map_or(u64::MAX, Lane::largest_photo_piece);
            for load in &mut owner.files {
                let Some(upload) = &load.kept.upload else {
                    continue;
                };
                let is_spent = matches!(
                    &upload.end,
                    Some(End::Attachment(id)) if spent.contains(id)
                );
                // The size of its pieces can't be changed any more, and this session carries none of them. A new upload asks for
                // smaller ones.
                let is_too_coarse = matches!(upload.to, To::Questions(_))
                    && upload.end.is_none()
                    && upload.piece_bytes() > largest;
                if upload.to == to && !is_spent && !is_too_coarse {
                    continue;
                }
                let old = load.begins_anew(now);
                // That it goes to another chat is no failure.
                load.way.pause.goes_well();
                load.way.has_finished();
                dropped.extend(old.filter(|_| !is_spent));
            }
        }
        for upload in dropped {
            self.give_up(upload, false);
        }
    }

    /// Stops what the chat doesn't take any more. The files go back together with the words, or not at all.
    fn look_at_the_limits(&mut self) {
        let mut stopped = Vec::new();
        for (id, owner) in &mut self.owners {
            let Some(Order::Chat(wanted)) = &owner.wanted else {
                continue;
            };
            // What may have arrived already must stay as it is, and in the project the limits of a message don't count.
            let counts = !wanted.same_bytes && !wanted.into_project;
            let is_changing = (owner.files.iter()).any(|load| load.smaller_until.is_some());
            let Some(limits) = self
                .limits
                .get(&wanted.to)
                .filter(|_| counts && !is_changing)
            else {
                continue;
            };
            let files = owner.files.iter().filter(|load| !load.is_in_the_project());
            if let Err(why) = limits.check(files.map(|load| &load.file))
                && let Some(Order::Chat(wanted)) = owner.wanted.take()
            {
                stopped.push((id.clone(), wanted.to, why));
            }
        }
        for (owner, to, why) in stopped {
            let says = FilesSay::Stopped { why, code: None };
            self.actions.push(Action::Say { owner, to, says });
        }
    }

    /// Finds the owners whose files are all there, and has photos made smaller.
    fn look_at_the_owners(&mut self) -> Vec<(OwnerId, Order, Vec<Part>)> {
        let mut ready = Vec::new();
        for (id, owner) in &mut self.owners {
            let Some(wanted) = &owner.wanted else {
                continue;
            };
            let mut parts = Vec::with_capacity(owner.files.len());
            for load in &mut owner.files {
                match load.next(wanted, FIRST_PIECE) {
                    Next::Done(part) => {
                        parts.push(part);
                        continue;
                    }
                    Next::MakeSmaller {
                        max_bytes,
                        max_side,
                    } => {
                        let until = self.now.saturating_add(MAKING_SMALLER);
                        load.smaller_until = Some(until);
                        self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
                        self.actions.push(Action::MakeSmaller {
                            file: load.file.clone(),
                            max_bytes,
                            max_side,
                        });
                    }
                    Next::Wait | Next::Call(_) => {}
                }
                // The files of one owner go one after the other.
                break;
            }
            if parts.len() == owner.files.len()
                && let Some(wanted) = owner.wanted.take()
            {
                ready.push((id.clone(), wanted, parts));
            }
        }
        ready
    }

    /// Gives each computer that is there and has nothing to do its next call.
    fn call(&mut self) {
        let free: BTreeSet<ComputerId> = self
            .lanes
            .iter()
            .filter(|(_, lane)| lane.is_here && !lane.is_busy)
            .map(|(computer, _)| computer.clone())
            .collect();
        for computer in free {
            if !self.call_about_a_file(&computer) {
                self.call_about_what_is_given_up(&computer);
            }
        }
    }

    /// Everybody who waits for this computer has a turn, so that a large file in one chat doesn't hold up another chat.
    /// `false` when the computer is free for something else.
    fn call_about_a_file(&mut self, computer: &ComputerId) -> bool {
        let lane = self.lanes.get(computer);
        let piece = lane.map_or(FIRST_PIECE, |lane| {
            lane.speed.piece().min(lane.most.unwrap_or(u64::MAX))
        });
        let photos_wait = lane.filter(|lane| lane.photos.is_none());
        let photos_wait = photos_wait.map(|lane| lane.since.saturating_add(HOW_PHOTOS_GO));
        let photos_wait = photos_wait.filter(|until| *until > self.now);
        let under_way = self.photos_under_way(computer);
        let mut is_kept = false;
        let mut best: Option<(u64, OwnerId, usize, What)> = None;
        let mut pauses = Vec::new();
        for (id, owner) in &self.owners {
            let Some(wanted) = &owner.wanted else {
                continue;
            };
            if wanted.computer() != computer {
                continue;
            }
            if let (Order::Questions(_), Some(until)) = (wanted, photos_wait) {
                pauses.push(until);
                continue;
            }
            let next = owner
                .files
                .iter()
                .enumerate()
                .map(|(place, load)| (place, load, load.next(wanted, piece)))
                .find(|(_, _, next)| !matches!(next, Next::Done(_)));
            let (place, load, what) = match next {
                Some((place, load, Next::Call(what))) => (place, load, what),
                // Its call comes in a moment, and nothing less important takes the place before.
                Some((_, load, Next::Wait)) => {
                    is_kept |= load.is_being_stored();
                    continue;
                }
                _ => continue,
            };
            let digest = &load.file.sha256;
            if matches!(wanted, Order::Questions(_))
                && what == What::Begin
                && under_way.contains(&digest[..])
            {
                // It would get the upload of the other one, and take it away in the middle.
                continue;
            }
            if let Some(at) = load.way.pause.until(self.now) {
                pauses.push(at);
                continue;
            }
            if best.as_ref().is_none_or(|(turn, ..)| owner.turn < *turn) {
                best = Some((owner.turn, id.clone(), place, what));
            }
        }
        for at in pauses {
            self.has_come(at);
        }
        let Some((_, id, place, what)) = best else {
            return is_kept;
        };
        self.turns += 1;
        let Some(owner) = self.owners.get_mut(&id) else {
            return false;
        };
        owner.turn = self.turns;
        let (Some(wanted), Some(load)) = (&owner.wanted, owner.files.get(place)) else {
            return false;
        };
        let (file, to) = (load.file.clone(), wanted.to());
        let upload = load.kept.upload.as_ref().map(|upload| upload.id.clone());
        let name = upload.as_deref().unwrap_or_default();
        let raw_photos = self.lanes.get(computer).and_then(Lane::raw_photos);
        let params = match (wanted, what) {
            (Order::Chat(wanted), What::Begin) => NewUpload {
                session: &wanted.to.session,
                harness: &wanted.to.harness,
                name: &file.name,
                mime: &file.mime,
                size: file.size,
                sha256: &file.sha256,
                is_for_the_model: !wanted.into_project,
            }
            .params(),
            (Order::Questions(_), What::Begin) => NewAttachment {
                mime: &file.mime,
                size: file.size,
                sha256: &file.sha256,
                // As large as the network has shown to be good. All pieces of it have this size, so a larger one on a slow
                // network would never get there in the time of one call.
                largest_piece: raw_photos.map(|most| most.min(piece)),
            }
            .params(),
            (Order::Chat(_), What::Piece { offset, .. }) => upload_piece(name, offset),
            (Order::Chat(_), What::Status | What::Finish | What::Place) => named_upload(name),
            (Order::Questions(_), What::Piece { offset, .. }) => attachment_piece(name, offset),
            (Order::Questions(_), What::Status | What::Finish | What::Place) => {
                named_attachment(name)
            }
        };
        let form = match wanted {
            Order::Questions(_) if raw_photos.is_none() => PieceForm::Base64(ATTACHMENT_BYTES),
            _ => PieceForm::Raw,
        };
        let piece = match what {
            What::Piece { offset, length } => Some(Piece {
                stored_as: file.stored_as,
                offset,
                length,
                form,
            }),
            _ => None,
        };
        let (service, operation) = (service(&to), operation(&to, what));
        let about = About::File {
            file: file.id,
            to,
            upload,
            what,
        };
        self.send(computer, (service, operation), params, piece, about);
        true
    }

    /// The digests of the photos for questions that are just on their way to this computer. Only those whose turn it is with
    /// their owner: one that comes later can give its upload away, and whoever waited for it could wait for ever.
    fn photos_under_way(&self, computer: &ComputerId) -> BTreeSet<&str> {
        let wanted = |owner: &'_ Owner| match &owner.wanted {
            Some(Order::Questions(its)) if its == computer => owner.wanted.clone(),
            _ => None,
        };
        let current = |owner| -> Option<&str> {
            let owner: &Owner = owner;
            let order = wanted(owner)?;
            let is_open = |load: &&Load| !matches!(load.next(&order, FIRST_PIECE), Next::Done(_));
            let load = owner.files.iter().find(is_open)?;
            let upload = load.kept.upload.as_ref()?;
            (upload.to == order.to() && upload.end.is_none()).then_some(&load.file.sha256[..])
        };
        self.owners.values().filter_map(current).collect()
    }

    fn call_about_what_is_given_up(&mut self, computer: &ComputerId) {
        let Some(lane) = self.lanes.get(computer) else {
            return;
        };
        let now = self.now;
        let is_due = |it: &&GivenUp| it.again_at.is_none_or(|at| at <= now);
        let upload = lane.given_up.iter().find(is_due);
        let upload = upload.map(|it| it.upload.clone());
        let next = lane.given_up.iter().filter_map(|it| it.again_at).min();
        match (upload, next) {
            (Some(upload), _) => {
                let params = named_upload(&upload);
                let about = About::Abort { upload };
                let what = (OCCIPITAL, UPLOAD_ABORT);
                self.send(computer, what, params, None, about);
            }
            (None, Some(at)) => {
                self.has_come(at);
            }
            (None, None) => {}
        }
    }

    fn send(
        &mut self,
        computer: &ComputerId,
        (service, operation): (&'static str, &'static str),
        params: String,
        piece: Option<Piece>,
        about: About,
    ) {
        self.last_number += 1;
        let number = CallId(self.last_number);
        let flight = Flight {
            computer: computer.clone(),
            until: self.now.saturating_add(ANSWER),
            since: self.now,
            about,
        };
        self.has_come(flight.until);
        self.flights.insert(number, flight);
        self.lanes.entry(computer.clone()).or_default().is_busy = true;
        self.actions.push(Action::Call(Call {
            number,
            computer: computer.clone(),
            service,
            operation,
            params,
            piece,
        }));
    }

    /// Tells whose files are further by now.
    fn show(&mut self) {
        for (id, owner) in &mut self.owners {
            let progress = owner.wanted.as_ref().map(|wanted| {
                let is_done =
                    |load: &&Load| matches!(load.next(wanted, FIRST_PIECE), Next::Done(_));
                let done = owner.files.iter().take_while(is_done).count();
                let all: u64 = owner.files.iter().map(|load| load.file.size).sum();
                let there: u64 = owner.files.iter().map(Load::is_there).sum();
                let percent = (there * 100).checked_div(all).unwrap_or(100);
                Progress {
                    number: (done + 1).min(owner.files.len()),
                    of: owner.files.len(),
                    percent: percent.min(100) as u8,
                }
            });
            if progress != owner.progress {
                owner.progress = progress;
                self.actions.push(Action::Progress(id.clone()));
            }
        }
    }
}

fn service(to: &To) -> &'static str {
    match to {
        To::Chat(_) => OCCIPITAL,
        To::Questions(_) => PREFRONTAL,
    }
}

fn operation(to: &To, what: What) -> &'static str {
    match to {
        To::Chat(_) => upload_operation(what),
        To::Questions(_) => photo_operation(what),
    }
}

/// A photo for a question is never put into a project.
fn photo_operation(what: What) -> &'static str {
    match what {
        What::Begin => ATTACHMENT_BEGIN,
        What::Piece { .. } => ATTACHMENT_APPEND,
        What::Status => ATTACHMENT_STATUS,
        What::Finish | What::Place => ATTACHMENT_COMMIT,
    }
}

fn upload_operation(what: What) -> &'static str {
    match what {
        What::Begin => UPLOAD_BEGIN,
        What::Piece { .. } => UPLOAD_CHUNK,
        What::Status => UPLOAD_STATUS,
        What::Finish => UPLOAD_FINISH,
        What::Place => UPLOAD_PLACE,
    }
}

/// The file has arrived with other bytes.
pub(crate) fn is_damaged(load: &mut Load) -> Halt {
    load.kept.damaged = load.kept.damaged.saturating_add(1);
    if load.kept.damaged > DAMAGED {
        Halt::Stop(FileTrouble::Damaged)
    } else {
        Halt::Anew
    }
}

/// What a refusal means. Every code that is about an upload has its line here. `None` when the file simply goes on.
fn refused(
    what: What,
    load: &mut Load,
    code: &str,
    detail: Option<&str>,
    now: Millis,
) -> Option<Halt> {
    let refused = read_refused_upload(code, detail);
    Some(match refused.code {
        UploadRefusal::OffsetGap => {
            // Where the piece began, so much isn't there. Without a word about how much is, it has to be asked.
            let there = refused.committed.map(There::UpTo);
            let is_further = what.begins_at().is_none_or(|offset| {
                refused
                    .committed
                    .is_some_and(|committed| committed > offset)
            });
            if load.way.is_refused(there, is_further) {
                return None;
            }
            Halt::Anew
        }
        UploadRefusal::ChunkMismatch | UploadRefusal::ChecksumMismatch => is_damaged(load),
        UploadRefusal::Unknown
        | UploadRefusal::Expired
        | UploadRefusal::NotYours
        | UploadRefusal::Gone
        | UploadRefusal::Sent => Halt::Anew,
        UploadRefusal::TooLarge => Halt::Stop(FileTrouble::TooLarge {
            limit: refused.max_bytes,
        }),
        UploadRefusal::DiskFloor => Halt::Stop(FileTrouble::NoSpace),
        UploadRefusal::MediaUnsupported => Halt::Stop(FileTrouble::NotTaken),
        // It's about the chat and not about the file: without its folder no message gets through either.
        UploadRefusal::DestinationUnsafe if refused.cause == Some(FolderRefusal::FolderGone) => {
            Halt::NotAboutIt
        }
        UploadRefusal::DestinationUnsafe => Halt::Stop(match refused.cause {
            Some(FolderRefusal::NotPermitted) => FileTrouble::NotPermitted,
            Some(FolderRefusal::FolderChanged) => FileTrouble::FolderChanged,
            Some(FolderRefusal::FolderGone | FolderRefusal::Other(_)) | None => {
                FileTrouble::FolderUnsafe
            }
        }),
        UploadRefusal::ProviderUnavailable => {
            load.way.pause.pauses(now);
            return None;
        }
        UploadRefusal::PayloadTooLarge if matches!(what, What::Piece { length, .. } if length > LEAST_PIECE) =>
        {
            return None;
        }
        UploadRefusal::PayloadTooLarge | UploadRefusal::Other(_) => Halt::NotAboutIt,
    })
}
