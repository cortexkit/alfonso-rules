//! A Fonso's own bots on GitHub, Slack, Discord and Telegram: the page “Bot links”, what stands behind each row, how a bot is connected, and who can
//! write to it.
//!
//! Two services are asked on the computer on which the Fonso lives: Service Connections (`github.bot`) and Chat Bots (`chat_bots.list`). Chat Bots
//! is asked only if its row in that computer's catalog has [`CHAT_BOTS_PAGE`] in `provides`. This crate reads both answers, decides what stands
//! there and what can be pressed, and has the sentences in the six languages of the apps.
//!
//! It sends nothing, draws nothing and keeps nothing between two calls. The connection, the check “Verify it's you”, the form for the tokens and
//! the setup on GitHub stay with the app.
//!
//! | Question | Function | Its words |
//! |---|---|---|
//! | What does a service say? | [`github::Bot::read`], [`chats::List::read`] | |
//! | What's on the page? | [`page()`] | [`words::page`] |
//! | What's behind a row? | [`bot()`], [`github_bot()`] | [`words::bot`], [`words::github`] |
//! | How far is a setup? | [`setup()`] | [`words::setup`] |
//! | What does a press send, and what came of it? | [`Button::does`], [`Change`] | [`words::button`], [`words::question`], [`words::after`] |
//! | Which bots stay behind when the Fonso moves? | [`stay_behind()`] | [`words::stay_behind`] |
//!
//! An app never looks at a state, a reason or the code of a refusal. It draws the words and the buttons that it gets, and does what [`Does`] and
//! [`After`] say.
//!
//! # The page
//!
//! ```
//! use bot_links::{chats::List, *};
//! use sentences::{Language, text};
//!
//! let clio = Fonso {
//!     id: "agent_clio".into(),
//!     name: "Clio".into(),
//!     computer: Computer { id: "birch".into(), name: "studio".into() },
//!     device: Device::Phone,
//! };
//! let answer = br#"{"who_can_ask": "allowed",
//!     "services": [{"service": "telegram", "connect": "per_bot", "owner_confirmed": true}],
//!     "bots": [{"bot_id": "cb_1", "service": "telegram", "agent_id": "agent_clio", "name": "Clio", "handle": "@clio_orders_bot",
//!         "state": "connected", "credential": "cred_1"}],
//!     "people": []}"#;
//! let list = List::read(answer);
//! let sources = Sources {
//!     github: Source::NotOffered,
//!     chats: Source::from_read(list.as_ref()),
//!     beside: Beside::default(),
//! };
//! let page = page(&clio, &sources);
//! let words = words::page(Language::English, &page);
//! assert_eq!(text(&words.rows[0].says), "@clio_orders_bot · only you can write to it");
//! assert_eq!(page.count, Some(1));
//!
//! // A press on the row, and then on “Remove this bot…” and on the yes of its question.
//! let RowKey::Chat(id) = &page.rows[0].key else { panic!() };
//! let list = list.unwrap();
//! let behind = bot(&clio, &list, id).unwrap();
//! let Does::Ask(question) = &behind.remove.does else { panic!() };
//! assert_eq!(text(&words::question(Language::English, question).title), "Remove Clio’s bot on Telegram?");
//! let Does::Send(remove) = &question.yes.does else { panic!() };
//! assert_eq!(remove.request().body, r#"{"method":"chat_bots.remove","params":{"bot_id":"cb_1"}}"#);
//!
//! // No answer came, so the list is read on a fresh connection. The bot is still there: the button is back, and nothing is sent by itself.
//! let after = remove.lost(&list);
//! assert_eq!(text(&words::after(Language::English, &after)[0]), "No answer came. This is how it stands now.");
//! assert_eq!(after.again.as_ref(), Some(remove));
//!
//! // Or it's gone: then it's done, and the token that nobody needs any more is deleted in the vault.
//! let gone = List::read(br#"{"who_can_ask": "allowed", "services": [], "bots": [], "people": []}"#).unwrap();
//! let after = remove.lost(&gone);
//! assert!(words::after(Language::English, &after).is_empty());
//! assert_eq!(after.delete.unwrap().as_str(), "cred_1");
//! ```
//!
//! # The rules in short
//!
//! - **An answer that can't be read never means “no bot”.** Then nothing can be connected there, because somebody would make a second one.
//! - **Nothing is ever sent again by itself.** After a lost reply the list says whether it happened ([`Change::lost`]).
//! - **A bot that came back with a restore stays switched off** until the person switches it on, because the old computer may still be using it.
//! - **A bot that doesn't know the person isn't ready.** Nobody can write to it then, and that's what its row says.
//! - **Who can write to a Fonso is never said too small.** If somebody can't be read, nobody is counted, and somebody whose name has nothing to see
//!   still has a row.
//! - **“Allow” is for exactly the name that stood on the screen.** Strangers choose their names themselves. Before the first yes their handle stands in
//!   front. Somebody whose name can't be seen, or hasn't come yet, can't be allowed.
//! - **No sentence says that an approval can be given in a chat,** and none says that nothing runs any more after somebody was taken away.
//! - **A link opens only on the services' own hosts** ([`Link`]). Without one there's no button.
//!
//! # What an app does itself
//!
//! - It sends each [`Change`] once, to the computer on which the Fonso lives, and waits as long as [`Request::wait`] says.
//! - It reads the list again at every notice and on every new connection, and when the person comes back from a page of a service.
//! - For [`Does::Save`] it shows the vault's own form for [`Tokens::form`], saves under [`Tokens::label`], and sends [`Tokens::connect`]. When the
//!   page is left before the bot is connected, it asks [`Tokens::leave`], also after “already connected”. No token ever comes into this crate.
//! - It opens [`Code::open`] when it's there, and shows the code with [`words::code`] when it isn't or can't be opened. At [`Code::until`] the code
//!   goes from the page.
//! - It draws [`Button::asks_check`] with its own sign.
//!
//! Everything here has a `Debug` without names, handles, ids of saved keys and codes, apart from a finished [`Sentence`](sentences::Sentence).

#![forbid(unsafe_code)]
// A panic in this crate would end the whole app on a phone.
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod behind;
mod button;
mod change;
pub mod chats;
pub mod github;
mod given;
mod label;
mod link;
mod page;
mod private;
mod read;
mod saved;
mod setup;
pub mod words;

pub use behind::{
    BotPage, GitHubPage, PersonKey, PersonRow, StayBehind, bot, github_bot, stay_behind,
};
pub use button::{Button, Does, GitHubStep, Look, Question};
pub use change::{After, Change, Code, Form, Request, Saved, Then, Tokens, tokens};
pub use given::{Beside, Computer, Device, Fonso, Place, Service, Source, Sources};
pub use label::label;
pub use link::Link;
pub use page::{Offer, Page, Row, RowKey, page};
pub use private::Private;
pub use saved::{Said, SavedToken, token_in_use};
pub use setup::{Setup, Standing, Step, setup};

/// Stands in `provides` of Chat Bots' row in a computer's catalog, if this crate's page can be asked from there.
pub const CHAT_BOTS_PAGE: &str = "chat-bots-page/v1";
