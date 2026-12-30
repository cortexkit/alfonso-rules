//! The card of a Fonso that wants to use a saved secret, `sudo` or an SSH key: one request, or several at once.
//!
//! Each request is a statement of the vault by itself, and the person allows them one by one. So one that can't be read
//! doesn't take the others with it: it stays on the page, in its place and with its reason, and can't be switched on.
//!
//! What contradicts itself *between* the requests is another matter. A card is about one Fonso and one vault. If two readable
//! requests say different things about that, the vault can't have filed it, and there's only the no.

use cingulate_statements::{
    AgentSecret, Body, Coverage, Duration, LocalProgram, LocalUse, Scope, Statement,
};

use crate::{
    card::{
        Choice, Expected, Facts, Frame, Lasts, NothingOn, Offer, OnlyNo, Place, Reach, Reading,
        What,
    },
    hidden::{is_plain, visible},
    json::{Json, Members, has_twice},
    permission::{Destination, Named},
    statement::{
        PART, Window, common_lengths, destination, ends_at_ms, fits, hides_something, lasts,
        together, unreadable,
    },
};

pub use cingulate_statements::Undoable;

const BODY: &str = "secretUse";
/// The card's own yes. The length stands in the envelope.
const YES: &str = "allow";
const MAX_REQUESTS: usize = 16;

/// What a Fonso asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretUse {
    /// One or more, in the card's order. Never shortened.
    pub requests: Vec<Request>,
}

/// One request of a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The vault's id for it. [`SignedCard::switched`](crate::SignedCard::switched) takes it. `None` if the card gives none.
    pub id: Option<String>,
    /// What it asks for. `None` if that can't be read.
    pub says: Option<Use>,
    /// Why this one can't be allowed. The others still can.
    pub only_no: Option<OnlyNo>,
}

/// What one request asks for. All of it is signed, except names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    /// What is used, and for what.
    pub wants: Wants,
    /// A yes to this request also presses the sign-in button. Show "Sign in with this login" instead of "Use this secret".
    /// The Fonso never sees the password. The computer types it into the sign-in form and presses the sign-in button.
    pub signs_in: bool,
    /// Who asks.
    pub asks: Asker,
    /// A yes also covers every worker of the Fonso, those of tomorrow included.
    pub workers: bool,
    /// The vault that asks, and where a yes counts.
    pub vault: Vault,
    /// The computer that the request came from, if it isn't the vault's own: `fed-computer:` and 32 digits.
    pub asked_from: Option<String>,
    /// How long it may last, in the order of the contract. The narrowest comes first.
    pub lengths: Vec<Lasts>,
    /// When the request ends, by the clock of the vault's computer.
    pub ends_at_ms: i64,
}

/// A vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vault {
    /// Its signed id: `fed-computer:` and the first 32 hex digits of the SHA-256 of its computer's public key. **This isn't a
    /// machine id.** The caller can work it out for each computer that this phone is paired with, and its own name for that
    /// computer is better than the one below.
    pub id: String,
    /// What the card calls its computer. It isn't signed. `None` if the card has no name for it.
    pub name: Option<String>,
}

/// Who asks for something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asker {
    /// The Fonso. `None` if the vault doesn't know one: a program asks, or a worker of nobody in particular.
    pub fonso: Option<Named>,
    /// Which part of it.
    pub part: Part,
    /// The module that runs the chat.
    pub chat_owner: String,
    /// The chat, in that module's own words. They aren't meant for people.
    pub chat: String,
    /// Which life of that chat.
    pub chat_epoch: u64,
}

/// Which part of a Fonso asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The Fonso itself.
    Itself,
    /// One of its workers. A yes covers only this one, unless [`Use::workers`] is set.
    Worker,
    /// Something else, in the computer's word.
    Other(String),
}

/// What is used, and for what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wants {
    /// A saved key or login.
    Secret {
        /// The name that the person gave it.
        name: String,
        /// Which saved version of it.
        secret_version: String,
        /// Everywhere it may be sent to.
        goes_to: Destination,
    },
    /// The password for `sudo`, for one command.
    Sudo {
        /// The name of the saved password.
        name: String,
        /// Which saved version of it.
        secret_version: String,
        /// The account that the command runs as.
        user: String,
        /// The command.
        command: String,
        /// The folder that it runs in.
        folder: String,
        /// Why, in the Fonso's own words.
        purpose: String,
        /// What the Fonso expects to happen, in its own words. It may be empty.
        expects: String,
        /// Whether it can be undone, by the Fonso's own word.
        undoable: Undoable,
    },
    /// A program would read the saved password itself. These are display facts, not a command line.
    Program {
        /// The name of the password, never its value.
        name: String,
        /// The version of the saved password.
        secret_version: String,
        /// The program name taken from the requested path.
        program: String,
        /// The full path as requested.
        path: String,
        /// The resolved file when different from the requested path.
        file: Option<String>,
        /// One finished line per argument. No arguments and one empty argument are different.
        argument_lines: Vec<String>,
        /// The folder where the program would run.
        folder: String,
        /// The Fonso's own explanation.
        purpose: String,
        /// The result the Fonso expects, if given.
        expects: String,
        /// Whether the Fonso says this can be undone.
        undoable: Undoable,
    },
    /// A login on another computer over SSH, signed with a saved key.
    Ssh {
        /// The vault's id of the key.
        key: String,
        /// Which saved version of it.
        key_version: String,
        /// The fingerprint of its public half, as SSH shows it.
        fingerprint: String,
        /// The account there.
        user: String,
        /// The other computer.
        host: String,
        /// The port there.
        port: u16,
        /// The command that needs it.
        command: String,
        /// The folder that it runs in.
        folder: String,
    },
}

/// A request that can be switched on, with the text of the card that holds it.
#[derive(Clone, Debug)]
pub(crate) struct Usable {
    pub id: String,
    encoded: String,
    statement: Statement,
}

impl Usable {
    pub fn statement(&self) -> &Statement {
        &self.statement
    }

    pub fn bytes(&self) -> &[u8] {
        self.statement().bytes()
    }
}

pub(crate) fn read(mut frame: Frame<'_>, place: &Place) -> Reading {
    let body = frame.members.raw(BODY).ok().flatten().and_then(Members::of);
    let items = (body.as_ref())
        .and_then(|body| body.json("items").ok().flatten())
        .and_then(|items| items.list().map(<[Json]>::to_vec))
        .filter(|items| (1..=MAX_REQUESTS).contains(&items.len()));
    let (Some(body), Some(items)) = (body, items) else {
        frame.only_no.push(OnlyNo::Unreadable(BODY));
        return frame.finish(None, Vec::new(), None);
    };

    let around = Around::of(&mut frame, &body, place);
    let (mut requests, mut usable) = (Vec::new(), Vec::new());
    for item in &items {
        let (request, good) = request(item, &around);
        requests.push(request);
        usable.extend(good);
    }
    frame.only_no.extend(why_not(&requests, &usable, &around));
    frame.check_options(&[
        Expected::new(YES, "grant"),
        Expected::new("decline", "decline"),
    ]);

    let (offers, _) = offers(&usable.iter().collect::<Vec<_>>());
    let facts = Facts::SecretUse(SecretUse { requests });
    frame.finish_with(Some(facts), offers, None, usable)
}

/// Why nothing on the card can be allowed. Empty if something can.
fn why_not(requests: &[Request], usable: &[Usable], around: &Around<'_>) -> Vec<OnlyNo> {
    let mut why = Vec::new();
    // The warning names the single program receiving the password. A second
    // item invalidates the entire offer, even when it is off or unreadable.
    if requests.len() != 1
        && requests.iter().any(|request| {
            matches!(
                request.says.as_ref().map(|one| &one.wants),
                Some(Wants::Program { .. })
            )
        })
    {
        why.push(OnlyNo::Contradiction(BODY));
    }
    let mut ids: Vec<&String> = requests.iter().filter_map(|one| one.id.as_ref()).collect();
    ids.sort_unstable();
    if has_twice(&ids) {
        // The vault's answer names each request by its id. With one twice, nobody could tell which one was granted.
        why.push(OnlyNo::Contradiction("request_id"));
    }
    // The statement of an automation or a program. It has a card of its own, so this one can't be what it says it is.
    let foreign = OnlyNo::Contradiction(PART);
    if requests.iter().any(|one| one.only_no == Some(foreign)) {
        why.push(foreign);
    }
    let Some(first) = usable.first().map(Usable::statement) else {
        if why.is_empty() {
            // The page says it in the place of each request. With only one, it's also the card's.
            why.push(match requests {
                [one] => one.only_no.unwrap_or(OnlyNo::Unreadable(BODY)),
                _ => OnlyNo::Unreadable(BODY),
            });
        }
        return why;
    };
    match together(entries(usable)) {
        Err(apart) if why.is_empty() => why.push(apart),
        _ => {}
    }
    // They're about one Fonso and one vault, so the first one speaks for all. One that can't be allowed isn't asked: what it
    // says about somebody else harms nobody.
    why.extend(around.contradicts(first));
    // On a new computer the vault always knows the Fonso that asks. If it doesn't, nobody can say who would be allowed. On
    // an older one it's an ordinary thing: a program or a worker asks.
    if first.is_fleet() && fonso(first).is_none() {
        why.push(OnlyNo::NoFonso);
    }
    why
}

fn entries<'a>(
    usable: impl IntoIterator<Item = &'a Usable>,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    (usable.into_iter()).map(|one| (one.id.as_str(), one.encoded.as_str()))
}

/// The id of the Fonso that asks.
fn fonso(statement: &Statement) -> Option<&str> {
    match statement.body() {
        Body::AgentSecret(asked) => asked.agent_id.as_deref(),
        Body::LocalProgram(asked) => asked.agent_id.as_deref(),
        _ => None,
    }
}

/// The lengths that all of these requests offer, as ways to say yes. They have to stand on one card.
pub(crate) fn offers(on: &[&Usable]) -> (Vec<Offer>, Option<NothingOn>) {
    let Ok(set) = together(entries(on.iter().copied())) else {
        return (Vec::new(), Some(NothingOn::NoneOn));
    };
    let statements = set.statements();
    let workers = statements.iter().any(covers_workers);
    let vault = (statements.first())
        .and_then(crate::statement::vault)
        .unwrap_or_default();
    let offers: Vec<Offer> = common_lengths(statements)
        .filter_map(|duration| {
            let length = lasts(duration)?;
            Some(Offer {
                option: YES.to_owned(),
                choice: Choice {
                    id: duration.as_str().to_owned(),
                    lasts: Some(length),
                    workers: Some(workers),
                    reach: Reach::OnlyVault {
                        vault: visible(vault),
                    },
                    reaches_far: workers || length == Lasts::UntilRevoked,
                    grant_id: None,
                },
                what: What::Statements {
                    set: set.clone(),
                    duration,
                    permissions: Vec::new(),
                },
            })
        })
        .collect();
    let nothing = offers.is_empty().then_some(NothingOn::NoLengthInCommon);
    (offers, nothing)
}

/// The end of the requests that are on.
pub(crate) fn end(on: &[&Usable]) -> Option<i64> {
    (on.iter())
        .filter_map(|one| Window::of(std::slice::from_ref(&one.statement), None))
        .map(|window| window.until_ms)
        .min()
}

fn covers_workers(statement: &Statement) -> bool {
    let coverage = match statement.body() {
        Body::AgentSecret(asked) => asked.coverage,
        Body::LocalProgram(asked) => asked.coverage,
        _ => return false,
    };
    coverage == Coverage::AgentAndWorkers
}

fn request(item: &Json, around: &Around<'_>) -> (Request, Option<Usable>) {
    let id = item.member("request_id").and_then(Json::text);
    let encoded = item.member(PART).and_then(Json::text);
    let read = (encoded.ok_or(OnlyNo::Unreadable(PART)))
        .and_then(|encoded| Statement::decode_b64url(encoded).map_err(|why| unreadable(why, PART)))
        .and_then(|statement| Ok((says(&statement, around)?, statement)));
    let (says, only_no, statement) = match read {
        Ok((says, statement)) => {
            let why = wrong(&statement, id).or_else(|| {
                // A program receives the password itself. Don't infer who requested
                // that run from a Fonso id attached to an unfamiliar role.
                (matches!(says.wants, Wants::Program { .. })
                    && matches!(says.asks.part, Part::Other(_)))
                .then_some(OnlyNo::UnknownWord("scope.kind"))
            });
            (Some(says), why, Some(statement))
        }
        Err(why) => (None, Some(why), None),
    };
    let usable = match (id, encoded, statement, only_no) {
        (Some(id), Some(encoded), Some(statement), None) => Some(Usable {
            id: id.to_owned(),
            encoded: encoded.to_owned(),
            statement,
        }),
        _ => None,
    };
    let request = Request {
        id: id.map(visible),
        says,
        only_no,
    };
    (request, usable)
}

/// Why this request can't be allowed although it can be read.
fn wrong(statement: &Statement, id: Option<&str>) -> Option<OnlyNo> {
    if hides_something(statement) {
        return Some(OnlyNo::HiddenCharacters);
    }
    if id != Some(statement.request_id()) {
        return Some(OnlyNo::Contradiction("request_id"));
    }
    // The program runs on the computer that stores the password, once only.
    if let Body::LocalProgram(asked) = statement.body()
        && matches!(asked.program, LocalProgram::File { .. })
        && (asked.asking_member_id.is_some() || statement.durations() != [Duration::Once])
    {
        return Some(OnlyNo::Contradiction(PART));
    }
    if let Body::AgentSecret(asked) = statement.body()
        && !fits(&asked.secret.kind, &asked.destination)
    {
        return Some(OnlyNo::Contradiction("secret"));
    }
    // The vault gives access to all workers only until it's revoked. A shorter one would promise what it doesn't keep.
    if covers_workers(statement) && statement.durations() != [Duration::Permanent] {
        return Some(OnlyNo::Contradiction("durations"));
    }
    None
}

fn says(statement: &Statement, around: &Around<'_>) -> Result<Use, OnlyNo> {
    let (scope, agent_id, member_id, asked_from, wants) = match statement.body() {
        Body::AgentSecret(asked) => (
            &asked.scope,
            &asked.agent_id,
            &asked.member_id,
            &asked.asking_member_id,
            secret(asked),
        ),
        Body::LocalProgram(asked) => (
            &asked.scope,
            &asked.agent_id,
            &asked.member_id,
            &asked.asking_member_id,
            program(asked),
        ),
        _ => return Err(OnlyNo::Contradiction(PART)),
    };
    let lengths = common_lengths(std::slice::from_ref(statement));
    // The statement authenticates the id, not the label. Use the same local name
    // on the card and in the identity prompt as in the list of requests.
    let fonso = agent_id.as_deref().map(|id| around.place.fonso(id, None));
    Ok(Use {
        wants,
        signs_in: matches!(statement.body(), Body::AgentSecret(asked) if asked.sign_in),
        asks: asker(scope, fonso),
        workers: covers_workers(statement),
        vault: around.vault(member_id),
        asked_from: asked_from.as_deref().map(visible),
        lengths: lengths.filter_map(lasts).collect(),
        ends_at_ms: ends_at_ms(statement),
    })
}

fn secret(asked: &AgentSecret) -> Wants {
    Wants::Secret {
        name: visible(&asked.secret.name),
        secret_version: visible(&asked.secret.incarnation),
        goes_to: destination(&asked.destination).0,
    }
}

fn program(asked: &LocalUse) -> Wants {
    let folder = visible(&asked.workdir);
    match &asked.program {
        LocalProgram::File {
            secret,
            run,
            purpose,
            expects,
            undoable,
        } => Wants::Program {
            name: visible(&secret.name),
            secret_version: visible(&secret.incarnation),
            program: visible(run.name()),
            path: visible(&run.path),
            file: run.file.as_deref().map(visible),
            argument_lines: run.argument_lines(),
            folder,
            purpose: visible(purpose),
            expects: visible(expects),
            undoable: *undoable,
        },
        LocalProgram::Sudo {
            secret,
            user,
            command,
            purpose,
            expects,
            undoable,
        } => Wants::Sudo {
            name: visible(&secret.name),
            secret_version: visible(&secret.incarnation),
            user: visible(user),
            command: visible(command),
            folder,
            purpose: visible(purpose),
            expects: visible(expects),
            undoable: *undoable,
        },
        LocalProgram::Ssh {
            key,
            user,
            host,
            port,
            command,
        } => Wants::Ssh {
            key: visible(&key.credential_id),
            key_version: visible(&key.incarnation),
            fingerprint: visible(&key.fingerprint),
            user: visible(user),
            host: visible(host),
            port: *port,
            command: visible(command),
            folder,
        },
    }
}

fn asker(scope: &Scope, fonso: Option<Named>) -> Asker {
    Asker {
        fonso,
        part: match scope.kind.as_str() {
            "head" => Part::Itself,
            "worker" => Part::Worker,
            other => Part::Other(visible(other)),
        },
        chat_owner: visible(&scope.owner),
        chat: visible(&scope.reference),
        chat_epoch: scope.epoch,
    }
}

/// What stands on the card beside the requests: who they say asks, and how the vault's computer is called. None of it is
/// signed. It gives names to signed ids, and it must not be about somebody else.
struct Around<'a> {
    place: &'a Place,
    subject: Option<Json>,
    computer: Option<Json>,
}

impl<'a> Around<'a> {
    fn of(frame: &mut Frame<'_>, body: &Members<'_>, place: &'a Place) -> Self {
        let parts = [
            ("subject", frame.members.json("subject")),
            ("computer", body.json("computer")),
        ];
        let [subject, computer] = parts.map(|(name, read)| {
            read.unwrap_or_else(|_| {
                frame.only_no.push(OnlyNo::Unreadable(name));
                None
            })
        });
        Self {
            place,
            subject,
            computer,
        }
    }

    /// The ids that the card has for who asks. For a worker it can name the worker and its Fonso.
    fn agents(&self) -> [Option<&str>; 2] {
        ["agentId", "headAgentId"].map(|name| text(self.subject.as_ref(), name))
    }

    fn vault(&self, id: &str) -> Vault {
        let part = |name| text(self.computer.as_ref(), name);
        let known = part("member_id") == Some(id)
            && part("name_source").is_some_and(|source| source != "unknown");
        let name = part("name")
            .filter(|name| known && is_plain(name) && !name.trim().is_empty())
            .map(str::to_owned);
        Vault {
            id: visible(id),
            name,
        }
    }

    /// Whether the card is drawn about somebody or something else than this statement.
    fn contradicts(&self, statement: &Statement) -> Vec<OnlyNo> {
        let mut why = Vec::new();
        let agents = self.agents();
        // If the vault knows no Fonso, the card's word for who asks isn't used, and so it can't contradict anything.
        if let Some(id) = fonso(statement)
            && agents.iter().any(Option::is_some)
            && !agents.contains(&Some(id))
        {
            why.push(OnlyNo::Contradiction("subject"));
        }
        // Without an id it only says nothing about the vault.
        if let Some(id) = text(self.computer.as_ref(), "member_id")
            && Some(id) != crate::statement::vault(statement)
        {
            why.push(OnlyNo::Contradiction("computer"));
        }
        why
    }
}

fn text<'a>(of: Option<&'a Json>, name: &str) -> Option<&'a str> {
    of?.member(name)?.text()
}
