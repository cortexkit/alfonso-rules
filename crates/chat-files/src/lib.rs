//! The way of each file from the app's folder to its computer.
//!
//! A person attaches a photo to a message. It has to get to their computer piece by piece, over a network that breaks, in
//! an app that the system can end at any moment, and only then may the message go. [`Files`] decides all of that: what is asked
//! next, how large a piece is, what is kept, and what a refusal means.
//!
//! It's a state machine without a connection, a clock, a thread or a file. It never sees the bytes: it names a piece by its
//! place, and whoever sends the piece reads it from the storage only then. So a file of any size costs no memory.
//!
//! It knows [owners](OwnerId) and not messages, because an answer to a question can have photos, too. An owner has an id and a
//! place where its files have to come: a chat, or the questions of a computer. For messages, [`chat_outbox`] is the one that
//! says when files have to come, and hears what became of them.
//!
//! # How it's used
//!
//! At its start the app gives every line that belongs to an owner to [`Files::start`]. From then on it calls
//! [`Files::handle`] with each [`Event`] and the time, does the [`Action`]s in their order, and sends [`Event::Tick`] at
//! [`Files::wake_at`].
//!
//! ```
//! use chat_outbox::{Address, ComputerId, FileId, FilesSay, Outcome, Part, Standing, Wanted};
//! use chat_files::{Action, Event, File, Files, OwnerId};
//!
//! let mut files = Files::start(Vec::new(), 0);
//! let photo = File {
//!     id: FileId::new("f1"),
//!     stored_as: "f1.jpg".to_owned(),
//!     name: "photo.jpg".to_owned(),
//!     mime: "image/jpeg".to_owned(),
//!     size: 200_000,
//!     sha256: "c3127154644798d03d535bed5682032cb3602e1c426b438b9f809e0f3cd0f863".to_owned(),
//!     long_side: Some(2560),
//! };
//! let message = OwnerId::new("m1");
//! let studio = ComputerId::new("studio");
//! let chat = Address {
//!     computer: studio.clone(),
//!     harness: "opencode2".to_owned(),
//!     session: "ses_1".to_owned(),
//! };
//! files.handle(Event::Has { owner: message.clone(), files: vec![photo] }, 0);
//! files.handle(Event::Computer(studio, Standing::Here), 0);
//! let wanted = Wanted {
//!     to: chat,
//!     files: vec![FileId::new("f1")],
//!     has_words: true,
//!     into_project: false,
//!     same_bytes: false,
//!     spent: Vec::new(),
//! };
//! let mut actions = files.handle(Event::Bring { owner: message, wanted }, 0);
//!
//! // This computer answers each call at once, and so does the storage.
//! let mut pieces = Vec::new();
//! let parts = loop {
//!     let event = match actions.remove(0) {
//!         Action::Write(write) => Event::Stored(write.number),
//!         Action::Call(call) => {
//!             let answer = match call.operation {
//!                 "upload.begin" => r#"{"upload_id":"up1","destination":"prompt"}"#.to_owned(),
//!                 "upload.finish" => r#"{"attachment_id":"up1","size":200000}"#.to_owned(),
//!                 _ => {
//!                     let piece = call.piece.expect("only a piece is left");
//!                     pieces.push((piece.offset, piece.length));
//!                     format!(r#"{{"committed":{}}}"#, piece.offset + piece.length)
//!                 }
//!             };
//!             Event::Ended(call.number, Outcome::Answered(answer))
//!         }
//!         Action::Say { says: FilesSay::Ready(parts), .. } => break parts,
//!         _ => continue,
//!     };
//!     actions.extend(files.handle(event, 0));
//! };
//! assert_eq!(pieces, [(0, 131_072), (131_072, 68_928)]);
//! let photo = Part::Attachment {
//!     id: "up1".to_owned(),
//!     name: "photo.jpg".to_owned(),
//!     mime: "image/jpeg".to_owned(),
//! };
//! assert_eq!(parts, [photo]);
//! ```
//!
//! # The way of one file
//!
//! | Step | Call | Before the next one |
//! |---|---|---|
//! | It begins | `upload.begin` | the upload's id is on the storage. A lost answer costs one upload that nobody uses and that ends by itself |
//! | A photo is too large for the model | none | [`Action::MakeSmaller`]. The line names the new file, the old upload is given up, and it begins once more |
//! | A piece | `upload.chunk` | nothing is written: the computer knows how far it is |
//! | After a lost piece or a start of the app | `upload.status` | it goes on from there |
//! | All of it is there | `upload.finish` | the id for the message or the path in the project is on the storage |
//! | It has to go into the project after all | `upload.place` | the path is on the storage |
//!
//! The files of one owner go one after the other. A computer gets one call at a time, and the owners who wait for it take
//! turns, so a large file in one chat doesn't hold up another chat.
//!
//! # Photos for a question
//!
//! An answer to a question and a question back can have photos. [`Event::BringPhotos`] brings them, and [`Action::PhotosSay`]
//! says what has become of them. The way is the same one, with the same turns, pauses and records, and with other operations:
//!
//! | | A file for a chat | A photo for a question |
//! |---|---|---|
//! | Calls | `upload.*` of Chat Views | `attachment.*` of Agent Coordination |
//! | Belongs to | one chat | the computer. Any of its questions can take it, and the first one uses it up |
//! | It begins | each `begin` makes a new upload | the computer goes on with one that has the same bytes, isn't whole, and has no larger pieces than asked for. So a lost answer costs nothing |
//! | A piece | any size up to the one named | **exactly the size that the answer of `begin` names,** and only the last one is shorter |
//! | How much is there | the beginning, so many bytes | single pieces, each by its place |
//! | Not needed any more | thrown away with `upload.abort` | it ends by itself after a day |
//!
//! **The size of the pieces follows the network, and it can't change on the way.** So it's asked for at the beginning, and it's
//! the one that the last pieces for this computer have shown to be good: 128 KiB at first and up to 1 MiB. Asking for 1 MiB each
//! time would look simpler, and on a network with 20 KB a second no such piece would ever arrive, because it needs 52 seconds and a
//! call has 30. When pieces are lost twice in a row, the photo begins anew with smaller ones.
//!
//! **No upload ever belongs to two photos.** For the same bytes the computer names the same upload until it's whole, and an answer
//! uses it up. So a photo waits while another one with the same bytes is on its way to the same computer, and then gets an upload
//! of its own.
//!
//! A computer whose catalog has no `payload.max_bytes` for `attachment.append` gets its pieces as base64 in the JSON, 47,613 bytes
//! each. [`PieceForm`] says which way it is.
//!
//! # What a refusal means
//!
//! | The computer says | Then |
//! |---|---|
//! | `offset_gap` | it goes on from what is there, without asking |
//! | `upload_unknown`, `upload_expired`, `upload_not_yours`, `upload_gone`, `upload_sent` | the file begins anew. That's normal after a night offline or in another program |
//! | `chunk_mismatch`, `checksum_mismatch` | anew, twice at most, then [`Damaged`](chat_outbox::FileTrouble::Damaged) |
//! | `provider_unavailable`, no connection, no answer | again after five seconds, and after a minute of that every half minute |
//! | `upload_too_large`, `disk_floor`, `media_unsupported`, `destination_unsafe` | it stops, with the reason |
//! | anything else, for example `session_moving`, or `destination_unsafe` because the project's folder is gone | it isn't about the file, so the owner hears it as it was said |
//! | `attachment_unknown`, `attachment_expired` | the photo begins anew |
//! | `attachment_digest_mismatch` | the computer has forgotten all pieces, and they go once more: twice at most, then [`Damaged`](chat_outbox::FileTrouble::Damaged) |
//! | `invalid_request` for a piece | another device may have brought the same photo, so it's asked how it stands |
//!
//! # What the caller has to do
//!
//! - **Look at [`Limits::check`] when the person taps "send",** and say [`Event::Takes`] whenever a computer names the limits
//!   of a chat. They are looked at once more while the files are on their way and when the last photo was made smaller.
//! - **Say [`Event::Carries`] and [`Event::CarriesPhotos`] after each new session.** A photo for a question waits ten seconds for
//!   the second one, and then goes the way that every computer takes.
//! - **Say [`Event::Has`] for an answer each time before its photos have to come,** because the person can have added one or taken one
//!   out. What is known of the others stays.
//! - **Say [`Event::Has`] when the owner begins,** for a message together with the first write that the outbox wants for it.
//! - **Hand on what the outbox says:** an [`Action::Files`](chat_outbox::Action::Files) is an [`Event`] here, by `into()`.
//!   An [`Action::Say`] is an [`Event::Files`](chat_outbox::Event::Files) there.
//! - **Store each [`Write`] in the order given,** also relative to the outbox's own writes.
//! - **Let nothing else wait for these calls,** and say with [`Event::Leaves`] when one goes. The size of the pieces depends
//!   on that moment.
//! - **Read a piece when it leaves,** and say [`Event::NotReadable`] when fewer bytes are there.
//! - **Delete the bytes of a file only when the last line that names them is gone.** Several owners can have the same bytes,
//!   and this crate doesn't know which of them do. Whoever has the lines does.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out. `fits` is what a chat takes in one message. `load` is one file: what is known of it and what comes next. `machine` is all of them:
//! what an answer means, who has the next turn, and what is written. `photos` is what the answers about a photo for a question mean. `limits` has every span and size
//! that is only about files. What every upload in pieces has in common, also one of a recording, is in [`upload_pieces`].
//! The `chat-files-fakes` crate has computers in memory that keep the real rules, for tests.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod events;
mod fits;
mod limits;
mod load;
mod machine;
mod photos;

pub use events::{
    Action, Call, CallId, Change, Event, File, Kept, OwnerId, PhotosSay, Progress, Record, Write,
    WriteId,
};
pub use fits::Limits;
pub use machine::Files;
pub use upload_pieces::{Piece, PieceForm};
