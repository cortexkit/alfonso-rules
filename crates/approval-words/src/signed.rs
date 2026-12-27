//! Words on a card whose yes is a signature. Only the signed facts describe what is allowed.

use phone_approval::{
    NoDoes, NoYes, NotHere, Page, Place, SignWords, Signed, SignedLine, State, StaysOff, Switch,
    Yes,
};
use phone_signed::{
    Asker, Choice, Computer, Decision, Destination, Effect, Facts, Holder, Install, InstallRequest,
    InstallWants, Lasts, Named, NothingOn, OnlyNo, Part as AskerPart, Permission, Reach, Request,
    ResourceKind, Row, RunsOn, SecretUse, SubjectKind, TimeState, Undoable, Use, VaultAccess,
    VaultChange, VaultEntries, VaultGrant, VaultRight, Wants, Who,
};
use service_answers::VaultCode;

use crate::{
    App, CheckBy, Device, Key, Moment, Part, Sentence, Whose,
    approval::{CheckTitle, CheckWords, ComparisonWords, Heading, compared, computer_of, source},
    en::{count, say, words},
    parts::{
        Filling, computer, device_words, listed, lock_words, marked, moment, name, number,
        plain_address_or_marked, quoted, settings_words,
    },
    settings,
};

/// The app's words for a signed approval. Names, ids, commands and other data remain in the corresponding facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedWords {
    /// What is being requested and what a yes does.
    pub question: Heading,
    /// That this phone doesn't know who asks.
    pub asker_note: Option<Sentence>,
    /// What can and can't be allowed in each request.
    pub requests: Vec<RequestWords>,
    /// The labels on the available lengths, in the order of `Signed::lengths`.
    pub lengths: Vec<Option<Sentence>>,
    /// The heading when there is a choice of length.
    pub lengths_title: Option<Sentence>,
    /// Where the chosen answer counts, when the permissions don't name its scope.
    pub reach: Option<Sentence>,
    /// Whom the chosen answer covers.
    pub covers: Vec<Sentence>,
    /// The warning about allowing something until it is revoked.
    pub lasts_long: Option<Heading>,
    /// What stands on the yes button.
    pub yes: Option<Sentence>,
    /// Why there's no yes. More than one reason can stand there.
    pub no_yes: Vec<Sentence>,
    /// The button to set up a screen lock, if one is needed.
    pub open_settings: Option<Sentence>,
    /// The permissions on the card, in fact order.
    pub permissions: Vec<SignedPermission>,
    /// What changes in the computer's settings.
    pub settings: Option<settings::SettingsWords>,
    /// The words around the automation and what it needs to run.
    pub install: Option<InstallWords>,
    /// The words around what a program would get in the vault.
    pub vault: Option<VaultWords>,
}

/// The words around a request to use a saved item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RequestWords {
    /// The title if there is no readable request to name.
    pub unreadable: Option<Sentence>,
    /// Why the switch stays off.
    pub switch: Option<Sentence>,
    /// Where a secret may go and where it goes in a request.
    pub destination: Option<DestinationWords>,
    /// What the Fonso says about undoing this request.
    pub undoable: Option<Sentence>,
    /// Heading above the Fonso's own purpose.
    pub why: Option<Sentence>,
    /// Heading above what the Fonso expects to happen.
    pub expects: Option<Sentence>,
    /// That the request came from another computer.
    pub asked_from: Option<Sentence>,
    /// That the computer also presses the sign-in button for this one, when it doesn't for every request on the card.
    pub signs_in: Option<Sentence>,
}

/// The labels beside every destination. The actual addresses remain whole in the facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestinationWords {
    /// What the listed destinations mean.
    pub title: Sentence,
    /// Where the key goes in a request, if it is a key.
    pub key_place: Option<Sentence>,
}

/// The words on one signed permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedPermission {
    /// What each row covers, in order.
    pub rows: Vec<PermissionRow>,
    /// On which computers the permission counts, when that isn't said by a choice.
    pub computers: Option<Sentence>,
    /// How long it lasts, when that isn't said by a choice.
    pub lasts: Option<Sentence>,
    /// That it replaces other permissions.
    pub replaces: Option<Sentence>,
}

/// The app's words beside a row's signed data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionRow {
    /// Who may do it.
    pub holder: Sentence,
    /// The kind of thing they may use.
    pub subject: Sentence,
    /// That the app has no name it can show for the subject, if so.
    pub unnamed: Option<Sentence>,
    /// The kind of resource it covers, if one is named.
    pub resource: Option<Sentence>,
    /// The app's word for each ability.
    pub effects: Vec<Sentence>,
    /// The limit on the HTTP methods, if one is named.
    pub methods: Option<Sentence>,
    /// Where a saved item may go, if given.
    pub destination: Option<DestinationWords>,
    /// What the computer does with the password when it signs in with this login by itself, the sign-in button included.
    pub signs_in: Option<Sentence>,
}

/// What the page says about installing an automation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallWords {
    /// Where the automation runs.
    pub runs_on: Sentence,
    /// What version is installed.
    pub version: Sentence,
    /// The heading above what it may use, if there is anything.
    pub allows: Option<Sentence>,
    /// Each request to the vault in fact order.
    pub requests: Vec<InstallRequestWords>,
    /// The heading that separates unsigned claims from facts.
    pub says_itself: Option<Sentence>,
    /// The title above the unsigned source.
    pub source: Option<Sentence>,
    /// The title above the unsigned trial.
    pub trial: Option<Sentence>,
    /// The words around the unsigned account of what is different from the version before.
    pub comparison: Option<ComparisonWords>,
    /// The heading above the unsigned account of what it can do.
    pub capabilities: Option<Sentence>,
}

/// The app's labels for a thing an automation needs from the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallRequestWords {
    /// The kind of thing.
    pub subject: Sentence,
    /// Where it may be used.
    pub destination: DestinationWords,
    /// The limit on the HTTP methods, if there is one.
    pub methods: Option<Sentence>,
    /// How long it may be used.
    pub lasts: Sentence,
}

/// The app's words on a vault access card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultWords {
    /// What access the program gets, in order.
    pub grants: Vec<Sentence>,
    /// That the plugin asked for a different name, when it did.
    pub asked_name: Option<Sentence>,
    /// How long the access lasts.
    pub lasts: Sentence,
}

type VaultName<'a> = (Option<&'a str>, Option<&'a str>);

pub(crate) fn show(signed: &Signed, page: &Page, app: &App<'_>) -> SignedWords {
    let computer_name = Some(computer_of(&page.place));
    let facts = signed.facts.as_deref();
    let chosen = signed
        .lengths
        .iter()
        .find(|one| Some(&one.id) == signed.length.as_ref());
    let reach = chosen.and_then(|choice| reach(choice, facts, computer_name, signed, app));
    let no_yes = if signed.yes.is_some() {
        Vec::new()
    } else if signed.no_yes == Some(NoYes::OnlyNo) && !signed.only_no.is_empty() {
        let mut reasons = Vec::new();
        for why in &signed.only_no {
            let said = only_no(*why, app.device);
            if !reasons.contains(&said) {
                reasons.push(said);
            }
        }
        reasons
    } else {
        signed
            .no_yes
            .as_ref()
            .map(|why| no_yes(why, signed, computer_name, app.device))
            .into_iter()
            .collect()
    };
    let mut result = SignedWords {
        question: Heading::new(words(Key::ApprovalElsewhere), None),
        asker_note: None,
        requests: Vec::new(),
        lengths: signed
            .lengths
            .iter()
            .map(|one| length(one, signed))
            .collect(),
        lengths_title: (signed.lengths.len() > 1).then(|| words(Key::HowLong)),
        reach,
        covers: chosen.and_then(workers).into_iter().collect(),
        lasts_long: None,
        yes: signed.yes.as_ref().map(|one| yes(one, signed, app.check)),
        no_yes,
        open_settings: matches!(
            signed.no_yes,
            Some(NoYes::NotHere(NotHere::NoScreenLock | NotHere::NoFinger))
        )
        .then(|| words(Key::OpenSettings)),
        permissions: Vec::new(),
        settings: None,
        install: None,
        vault: None,
    };
    let Some(facts) = facts else { return result };
    result.question = question(facts, computer_name, app.device);
    if matches!(facts, Facts::Settings(_)) && matches!(page.state, State::Settled(_)) {
        // "It doesn't count until you approve it" is over with the answer.
        result.question.line = None;
    }
    match facts {
        Facts::Permission(permission) => result
            .permissions
            .push(permission_words(permission, signed, true, app.device)),
        Facts::Permissions(permissions) => {
            result.permissions = permissions
                .iter()
                .map(|p| permission_words(p, signed, false, app.device))
                .collect()
        }
        Facts::Settings(settings) => {
            let mut its = settings::show(settings, &signed.changes, signed.no_does, computer_name);
            if matches!(page.state, State::Settled(_)) {
                // There's no button any more that it could explain.
                its.no_note = None;
            }
            result.settings = Some(its);
        }
        Facts::Install(install) => {
            result.permissions = install
                .permissions
                .iter()
                .map(|one| permission_words(&one.permission, signed, false, app.device))
                .collect();
            result.install = Some(install_words(install, computer_name, signed, app));
        }
        Facts::SecretUse(use_) => {
            result.requests = use_
                .requests
                .iter()
                .enumerate()
                .map(|(index, request)| {
                    request_words(
                        request,
                        signed.things.get(index),
                        all_sign_in(use_),
                        signed,
                        app,
                    )
                })
                .collect();
            result.asker_note = use_
                .requests
                .iter()
                .filter_map(|one| one.says.as_ref())
                .any(|one| {
                    one.asks
                        .fonso
                        .as_ref()
                        .is_some_and(|who| named_fonso(who).is_none())
                })
                .then(|| words(Key::AskerNotYours));
            result.lasts_long = signed
                .yes
                .as_ref()
                .and_then(|yes| lasts_long(yes, use_, app.device));
            result.covers.clear();
            if chosen.is_some() {
                for one in use_
                    .requests
                    .iter()
                    .filter_map(|one| one.says.as_ref())
                    .map(covers)
                {
                    if !result.covers.contains(&one) {
                        result.covers.push(one);
                    }
                }
            }
        }
        Facts::VaultAccess(access) => result.vault = Some(vault_words(access)),
    }
    result
}

fn question(facts: &Facts, computer_name: Option<&str>, device: Device) -> Heading {
    let (title, line) = match facts {
        Facts::Permission(permission) => {
            let login = match permission.rows.as_slice() {
                [row]
                    if permission.decision == Decision::Use
                        && row.subject.kind == SubjectKind::Secret =>
                {
                    // Mostly nobody gives a secret another name than its id, which is the word that it's kept under.
                    let name = &row.subject.name;
                    signs_in(
                        name.name.as_deref().or(Some(&name.id)),
                        row.subject.destination.as_ref(),
                    )
                }
                _ => None,
            };
            (
                login.unwrap_or_else(|| permission_title(permission.decision, 1)),
                None,
            )
        }
        Facts::Permissions(permissions) => {
            let first = permissions
                .first()
                .map_or(Decision::Use, |one| one.decision);
            (permission_title(first, permissions.len()), None)
        }
        Facts::Settings(settings) => {
            let n = settings.changes.len();
            if n > 0
                && settings
                    .effect
                    .as_ref()
                    .is_none_or(|effect| effect.rolls_back_to.is_none())
            {
                (
                    count(Key::SettingsChangedInFiles, n),
                    Some(count(Key::SettingsNotYet, n)),
                )
            } else {
                (
                    say(Key::SettingsOn, [computer(computer_name, None, false)]),
                    None,
                )
            }
        }
        Facts::Install(install) => (
            quoted(Some(&install.automation.flow_id)).map_or_else(
                || words(Key::PermissionInstall),
                |flow| say(Key::InstallTitle, [flow]),
            ),
            Some(words(Key::InstallText)),
        ),
        Facts::SecretUse(use_) => (wants(use_, computer_name, device), never_seen(use_)),
        Facts::VaultAccess(access) => (
            access_title(
                &access.who,
                matches!(access.change, VaultChange::TakesIn { .. }),
            ),
            Some(words(match &access.change {
                VaultChange::TakesIn { gets, .. } if gets.is_empty() => Key::AccessNothing,
                VaultChange::TakesIn { .. } | VaultChange::Gives(_) => Key::AccessCan,
            })),
        ),
    };
    Heading::new(title, line)
}

/// The question for one permission or for several.
pub(crate) fn permission_title(decision: Decision, count: usize) -> Sentence {
    if count == 1 {
        return words(match decision {
            Decision::Install => Key::PermissionInstall,
            Decision::Use => Key::PermissionUse,
            Decision::InstallAndUse => Key::PermissionInstallUse,
            Decision::KeepExisting => Key::PermissionKeep,
        });
    }
    let key = match decision {
        Decision::Use => Key::PermissionMany,
        Decision::KeepExisting => Key::PermissionManyKeep,
        Decision::Install | Decision::InstallAndUse => Key::PermissionManyInstall,
    };
    say(key, [number(count)])
}

fn named_fonso(fonso: &Named) -> Option<Filling> {
    name(fonso.name.as_deref(), Whose::Fonso(Some(fonso.id.clone())))
}

fn asker(asker: &Asker, computer_name: Option<&str>, device: Device) -> Filling {
    match asker.part {
        AskerPart::Itself | AskerPart::Other(_) => asker.fonso.as_ref().map_or_else(
            || say(Key::AskerOther, [computer(computer_name, None, false)]).parts,
            |fonso| {
                named_fonso(fonso)
                    .unwrap_or_else(|| say(Key::AskerUnknown, [device_words(device, false)]).parts)
            },
        ),
        AskerPart::Worker => asker.fonso.as_ref().map_or_else(
            || words(Key::AskerWorker).parts,
            |fonso| {
                say(
                    Key::BellWorker,
                    [named_fonso(fonso).unwrap_or_else(|| words(Key::AFonso).parts)],
                )
                .parts
            },
        ),
    }
}

fn wants(use_: &SecretUse, computer_name: Option<&str>, device: Device) -> Sentence {
    let mut readable = use_.requests.iter().filter_map(|one| one.says.as_ref());
    let first = readable.next();
    let who = first
        .map(|one| asker(&one.asks, computer_name, device))
        .filter(|who| {
            readable.all(|one| same_filling(who, &asker(&one.asks, computer_name, device)))
        })
        .unwrap_or_else(|| words(Key::AFonsoFirst).parts);
    if use_.requests.len() > 1 {
        return say(Key::WantsSecrets, [who, number(use_.requests.len())]);
    }
    match first.map(|one| &one.wants) {
        Some(Wants::Secret { name, goes_to, .. }) => {
            signs_in(Some(name), Some(goes_to)).unwrap_or_else(|| say(Key::WantsSecret, [who]))
        }
        Some(Wants::Sudo { user, .. }) => sudo_title(who, user),
        Some(Wants::Ssh { host, .. }) => ssh_title(who, host),
        None => say(Key::WantsSecret, [who]),
    }
}

pub(crate) fn sudo_title(who: Filling, user: &str) -> Sentence {
    match (user != "root").then(|| quoted(Some(user))).flatten() {
        Some(user) => say(Key::WantsSudoAs, [who, user]),
        None => say(Key::WantsSudo, [who]),
    }
}

pub(crate) fn ssh_title(who: Filling, host: &str) -> Sentence {
    say(Key::WantsSsh, [who, marked(Some(host))])
}

fn same_filling(left: &Filling, right: &Filling) -> bool {
    // The title can say one name when the displayed names agree, even if the rows have separate ids beside them.
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(left, right)| match (left, right) {
                (Part::Name { text: left, .. }, Part::Name { text: right, .. }) => left == right,
                _ => left == right,
            })
}

fn signs_in(name: Option<&str>, destination: Option<&Destination>) -> Option<Sentence> {
    let Some(Destination::Login { origins }) = destination else {
        return None;
    };
    sign_in_title(name?, origins)
}

/// "Sign in to example.com with the saved login “work”?" `None` if the login has no name that can be shown.
pub(crate) fn sign_in_title(login: &str, origins: &[String]) -> Option<Sentence> {
    let login = quoted(Some(login))?;
    let [site] = origins else {
        return Some(say(Key::WantsLoginSeveral, [login]));
    };
    // A non-HTTPS origin must show its scheme; a port other than the HTTPS default is part of the address.
    let site = site.strip_prefix("https://").map_or(site.as_str(), |rest| {
        rest.strip_suffix(":443").unwrap_or(rest)
    });
    Some(say(Key::WantsLogin, [plain_address_or_marked(site), login]))
}

/// The computer presses the sign-in button for every request on the card. Then one sentence above them is enough.
fn all_sign_in(use_: &SecretUse) -> bool {
    use_.requests
        .iter()
        .all(|request| request.says.as_ref().is_some_and(|one| one.signs_in))
}

fn never_seen(use_: &SecretUse) -> Option<Sentence> {
    let places = use_
        .requests
        .iter()
        .map(
            |request| match request.says.as_ref().map(|one| &one.wants) {
                Some(Wants::Secret { goes_to, .. }) => Ok(Some(goes_to)),
                Some(Wants::Sudo { .. } | Wants::Ssh { .. }) => Err(()),
                None => Ok(None),
            },
        )
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    Some(words(
        if places
            .iter()
            .all(|one| matches!(one, Some(Destination::Login { .. })))
        {
            if all_sign_in(use_) {
                Key::LoginPressed
            } else {
                Key::LoginNeverSeen
            }
        } else if !places
            .iter()
            .all(|one| matches!(one, Some(Destination::Key { .. })))
        {
            Key::NeitherNeverSeen
        } else if places.len() > 1 {
            Key::SecretsNeverSeen
        } else {
            Key::SecretNeverSeen
        },
    ))
}

fn request_words(
    request: &Request,
    switch: Option<&Switch>,
    all_sign_in: bool,
    signed: &Signed,
    app: &App<'_>,
) -> RequestWords {
    let mut result = RequestWords {
        switch: switch.and_then(|one| switch_words(one, app.device)),
        ..RequestWords::default()
    };
    let Some(use_) = &request.says else {
        result.unreadable = Some(words(Key::NoUnreadable));
        return result;
    };
    result.signs_in = (use_.signs_in && !all_sign_in).then(|| words(Key::LoginPresses));
    match &use_.wants {
        Wants::Secret { goes_to, .. } => result.destination = Some(destination(goes_to)),
        Wants::Sudo {
            undoable,
            purpose,
            expects,
            ..
        } => {
            let who = use_.asks.fonso.as_ref().and_then(named_fonso);
            result.undoable = Some(say(
                match undoable {
                    Undoable::Yes => Key::UndoYes,
                    Undoable::No => Key::UndoNo,
                    Undoable::Unknown => Key::UndoUnknown,
                },
                [who.clone()
                    .unwrap_or_else(|| words(Key::TheFonsoFirst).parts)],
            ));
            if !purpose.trim().is_empty() {
                result.why = Some(say(
                    Key::WhyInWords,
                    [who.clone().unwrap_or_else(|| words(Key::TheFonso).parts)],
                ));
            }
            if !expects.trim().is_empty() {
                result.expects = Some(say(
                    Key::ExpectsInWords,
                    [who.unwrap_or_else(|| words(Key::TheFonso).parts)],
                ));
            }
        }
        Wants::Ssh { .. } => (),
    }
    result.asked_from = use_.asked_from.as_deref().map(|id| {
        let name_ = resolve_vault(id, signed, app);
        let computer = name(name_.as_deref(), Whose::Computer(Some(id.to_owned())))
            .unwrap_or_else(|| words(Key::AnotherComputer).parts);
        say(Key::AskedFrom, [computer])
    });
    result
}

fn switch_words(switch: &Switch, device: Device) -> Option<Sentence> {
    if switch.left_out.is_some() {
        return Some(words(Key::ThingLeftOut));
    }
    match switch.stays_off {
        None => None,
        Some(StaysOff::CannotBeAllowed(why)) => Some(only_no(why, device)),
        Some(StaysOff::Over) => Some(words(Key::ThingOver)),
    }
}

fn destination(destination: &Destination) -> DestinationWords {
    let (title, key_place) = match destination {
        Destination::Key { location, .. } => {
            (words(Key::SecretSentOnly), Some(key_place(location)))
        }
        Destination::Login { .. } => (words(Key::SecretSignsIn), None),
        Destination::Sudo {
            computer: target, ..
        } => (
            say(
                Key::SecretSudoOn,
                [called(target).unwrap_or_else(|| computer(None, None, false))],
            ),
            None,
        ),
    };
    DestinationWords { title, key_place }
}

fn key_place(location: &str) -> Sentence {
    let (place, arg) = location
        .split_once(':')
        .map_or((location, None), |(left, right)| {
            (left, quoted(Some(right)))
        });
    let arg = arg.map(|name| say(Key::Quoted, [name]).parts);
    match (place, arg) {
        ("authorization_bearer", _) => words(Key::KeyBearer),
        ("header", Some(arg)) => say(Key::KeyHeader, [arg]),
        ("query", Some(arg)) => say(Key::KeyQuery, [arg]),
        ("authorization_basic", Some(arg)) => say(Key::KeyBasic, [arg]),
        ("json_pointer", Some(arg)) => say(Key::KeyJson, [arg]),
        _ => words(Key::KeyPlaceUnknown),
    }
}

fn called(one: &Computer) -> Option<Filling> {
    let who = Whose::Computer(Some(one.machine_id.clone()));
    let mark = one
        .needs_id
        .then(|| name(Some(&one.short_id), Whose::Thing))
        .flatten();
    match (name(one.name.as_deref(), who.clone()), mark) {
        (Some(name), Some(mark)) => Some(say(Key::ComputerMarked, [name, mark]).parts),
        (Some(name), None) => Some(name),
        (None, Some(_)) => name(Some(&one.short_id), who),
        (None, None) => None,
    }
}

pub(crate) fn lasts(lasts: Lasts) -> Sentence {
    match lasts {
        Lasts::Once => words(Key::LastsOnce),
        Lasts::Day => words(Key::LastsDay),
        Lasts::Hour { .. } => words(Key::LastsHour),
        Lasts::HourFromNow => words(Key::LastsHourFromNow),
        Lasts::Until { ends_at_ms } => {
            say(Key::LastsUntil, [moment(Moment::At { at: ends_at_ms })])
        }
        Lasts::UntilRevoked => words(Key::LastsRevoked),
        Lasts::WhileInstalled => words(Key::LastsInstalled),
    }
}

fn length(one: &Choice, signed: &Signed) -> Option<Sentence> {
    let Some(duration) = one.lasts else {
        return (signed.lengths.len() > 1).then(|| words(Key::HowLong));
    };
    let said = lasts(duration);
    // Choices of equal length can only be told apart by whom they cover.
    if signed
        .lengths
        .iter()
        .filter(|other| other.lasts == one.lasts)
        .take(2)
        .count()
        > 1
        && let Some(workers) = workers(one)
    {
        return Some(say(Key::Parts, [said.parts, workers.parts]));
    }
    Some(said)
}

fn workers(choice: &Choice) -> Option<Sentence> {
    choice.workers.map(|workers| {
        words(if workers {
            Key::CoversWorkers
        } else {
            Key::CoversFonso
        })
    })
}

fn covers(use_: &Use) -> Sentence {
    words(if use_.workers {
        Key::CoversWorkers
    } else {
        match use_.asks.part {
            AskerPart::Itself if use_.asks.fonso.is_some() => Key::CoversFonso,
            AskerPart::Itself | AskerPart::Other(_) => Key::CoversWhatAsked,
            AskerPart::Worker => Key::CoversWorker,
        }
    })
}

fn reach(
    choice: &Choice,
    facts: Option<&Facts>,
    home: Option<&str>,
    signed: &Signed,
    app: &App<'_>,
) -> Option<Sentence> {
    if matches!(facts, Some(Facts::Settings(_))) {
        return None;
    }
    let who = match &choice.reach {
        Reach::ListedComputers | Reach::EachPart => return None,
        Reach::ThisComputer => computer(home, None, false),
        Reach::OnlyVault { vault } => {
            if signed.vault.as_ref().is_none_or(|place| place.id.is_none()) {
                computer(home, None, false)
            } else if let Some(known) = resolve_vault(vault, signed, app) {
                computer(Some(&known), Some(vault), false)
            } else {
                let called = match facts {
                    Some(Facts::SecretUse(use_)) => use_
                        .requests
                        .iter()
                        .filter_map(|one| one.says.as_ref())
                        .find_map(|one| {
                            (one.vault.id == *vault)
                                .then_some(one.vault.name.as_deref())
                                .flatten()
                        }),
                    Some(
                        Facts::Permission(_)
                        | Facts::Permissions(_)
                        | Facts::Settings(_)
                        | Facts::Install(_)
                        | Facts::VaultAccess(_),
                    )
                    | None => None,
                };
                let short: String = vault
                    .split_once(':')
                    .map_or(vault.as_str(), |(_, raw)| raw)
                    .chars()
                    .take(8)
                    .collect();
                let mark = computer(Some(&short), Some(vault), false);
                called.map_or_else(
                    || mark.clone(),
                    |called| {
                        say(
                            Key::ComputerMarked,
                            [computer(Some(called), Some(vault), false), mark.clone()],
                        )
                        .parts
                    },
                )
            }
        }
    };
    Some(say(Key::ReachOnly, [who]))
}

fn resolve_vault(id: &str, signed: &Signed, app: &App<'_>) -> Option<String> {
    signed
        .vault
        .as_ref()
        .filter(|vault| vault.id.as_deref() == Some(id))
        .and_then(|vault| vault.name.clone())
        .or_else(|| (app.computer)(id))
}

fn lasts_long(yes: &Yes, use_: &SecretUse, device: Device) -> Option<Heading> {
    if yes.choice.lasts != Some(Lasts::UntilRevoked) {
        return None;
    }
    let mut chosen = use_
        .requests
        .iter()
        .filter(|one| one.id.as_ref().is_some_and(|id| yes.things.contains(id)))
        .filter_map(|one| one.says.as_ref());
    let first = chosen.next()?;
    let who = asker(&first.asks, None, device);
    let secret = match (&first.wants, chosen.next()) {
        (Wants::Secret { name, .. }, None) => quoted(Some(name)),
        _ => None,
    };
    let line = if let Some(secret) = secret {
        say(Key::FarText, [who, secret])
    } else {
        say(Key::FarTextMany, [who])
    };
    Some(Heading::new(words(Key::FarTitle), Some(line)))
}

fn yes(yes: &Yes, signed: &Signed, check: CheckBy) -> Sentence {
    if yes.is_armed {
        return words(Key::OfferArmed);
    }
    if yes.choice.lasts == Some(Lasts::UntilRevoked) {
        return words(Key::ActAllowRevoked);
    }
    let (on, all) = (yes.things.len(), signed.things.len());
    let action = if matches!(signed.facts.as_deref(), Some(Facts::Settings(_))) {
        words(if signed.no_does == NoDoes::LeavesTheFile {
            Key::SettingsUseNew
        } else {
            Key::ActApprove
        })
    } else if all > 1 && on < all {
        say(Key::ActAllowSome, [number(on), number(all)])
    } else if all == 2 {
        words(Key::ActAllowBoth)
    } else if all > 2 {
        say(Key::ActAllowAll, [number(all)])
    } else if yes.choice.lasts == Some(Lasts::Once) {
        words(Key::ActAllowOnce)
    } else {
        words(Key::ActAllow)
    };
    let with = match check {
        CheckBy::Fingerprint => Key::WithFingerprint,
        CheckBy::Face => Key::WithFace,
        CheckBy::ScreenLock => Key::WithScreenLock,
        CheckBy::FaceId => Key::WithFaceId,
        CheckBy::TouchId => Key::WithTouchId,
        CheckBy::WindowsHello => Key::WithWindowsHello,
        CheckBy::Password => Key::WithPassword,
        CheckBy::ThenVerify => Key::WithThenVerify,
    };
    say(with, [action.parts])
}

fn permission_words(
    permission: &Permission,
    signed: &Signed,
    alone: bool,
    device: Device,
) -> SignedPermission {
    let counts = signed.lengths.is_empty()
        || signed
            .lengths
            .iter()
            .any(|one| matches!(one.reach, Reach::ListedComputers | Reach::EachPart));
    let has_length = alone && signed.lengths.iter().any(|one| one.lasts.is_some());
    SignedPermission {
        rows: permission.rows.iter().map(|one| row(one, device)).collect(),
        computers: if counts {
            on(&permission.computers, true)
        } else {
            None
        },
        lasts: match permission.records.as_slice() {
            [record] if !has_length => Some(lasts(
                record
                    .ends_at_ms
                    .map_or(Lasts::UntilRevoked, |ends_at_ms| Lasts::Until {
                        ends_at_ms,
                    }),
            )),
            _ => None,
        },
        replaces: replaces(permission),
    }
}

pub(crate) fn replaces(permission: &Permission) -> Option<Sentence> {
    (!permission.replaces.is_empty())
        .then(|| count(Key::PermissionReplaces, permission.replaces.len()))
}

pub(crate) fn on(computers: &[Computer], are_all: bool) -> Option<Sentence> {
    let names: Vec<_> = computers
        .iter()
        .map(|one| {
            let name_ = name(
                one.name.as_deref(),
                Whose::Computer(Some(one.machine_id.clone())),
            )
            .unwrap_or_else(|| words(Key::AnotherComputer).parts);
            if one.needs_id
                && let Some(mark) = name(Some(&one.short_id), Whose::Thing)
            {
                say(Key::ComputerMarked, [name_, mark]).parts
            } else {
                name_
            }
        })
        .collect();
    let names = if are_all || names.len() <= 3 {
        listed(names)?
    } else {
        let more = number(names.len() - 2);
        let mut first_two = names.into_iter();
        let first = match (first_two.next(), first_two.next()) {
            (Some(one), Some(two)) => say(Key::ListComma, [one, two]).parts,
            (Some(one), None) => one,
            (None, _) => Vec::new(),
        };
        say(Key::PermSheetAndMore, [first, more]).parts
    };
    Some(say(Key::PermSheetOn, [names]))
}

fn row(row: &Row, device: Device) -> PermissionRow {
    let secret_id_is_name =
        row.subject.kind == SubjectKind::Secret && row.subject.name.name.is_none();
    PermissionRow {
        holder: holder(&row.holder, device),
        subject: words(match row.subject.kind {
            SubjectKind::Bot => Key::SubjectBot,
            SubjectKind::Connection => Key::SubjectConnection,
            SubjectKind::Package => Key::SubjectPackage,
            SubjectKind::Ability => Key::SubjectAbility,
            SubjectKind::Credential => Key::SubjectCredential,
            SubjectKind::Secret => Key::SubjectSecret,
        }),
        unnamed: (!secret_id_is_name
            && row
                .subject
                .name
                .name
                .as_deref()
                .is_none_or(|name| name.trim().is_empty()))
        .then(|| say(Key::UnnamedThing, [device_words(device, false)])),
        resource: row.resource.as_ref().map(|one| {
            words(match one.kind {
                ResourceKind::Repository => Key::ResourceRepository,
                ResourceKind::Account => Key::ResourceAccount,
                ResourceKind::MailDomain => Key::ResourceMailDomain,
                ResourceKind::Host => Key::ResourceHost,
                ResourceKind::Folder => Key::ResourceFolder,
                ResourceKind::Target => Key::ResourceTarget,
                ResourceKind::Email => Key::ResourceEmail,
                ResourceKind::Website => Key::ResourceWebsite,
            })
        }),
        effects: row
            .abilities
            .iter()
            .map(|ability| {
                words(match ability.effect {
                    Effect::Read => Key::EffectRead,
                    Effect::Change => Key::EffectChange,
                    Effect::Send => Key::EffectSend,
                })
            })
            .collect(),
        methods: methods(&row.methods),
        destination: row.subject.destination.as_ref().map(destination),
        signs_in: row.signs_in.then(|| words(Key::LoginPressed)),
    }
}

fn holder(holder: &Holder, device: Device) -> Sentence {
    let named = |key, one: &Named| {
        quoted(one.name.as_deref()).map_or_else(
            || say(Key::UnnamedThing, [device_words(device, false)]),
            |name| say(key, [name]),
        )
    };
    match holder {
        Holder::Fonso { name, workers } => {
            let name = named_fonso(name)
                .unwrap_or_else(|| say(Key::AskerUnknown, [device_words(device, false)]).parts);
            say(
                match workers {
                    Some(true) => Key::HolderWithWorkers,
                    Some(false) => Key::HolderOnly,
                    None => Key::NameAlone,
                },
                [name],
            )
        }
        Holder::Project(project) => named(Key::HolderProject, project),
        Holder::Package(package) => named(Key::HolderPackage, package),
        Holder::Computer => words(Key::HolderComputer),
        Holder::Automation(flow) => quoted(Some(&flow.flow_id)).map_or_else(
            || say(Key::UnnamedThing, [device_words(device, false)]),
            |name| say(Key::HolderAutomation, [name, version(flow.version)]),
        ),
    }
}

fn methods(methods: &[String]) -> Option<Sentence> {
    listed(
        methods
            .iter()
            .filter_map(|method| name(Some(method), Whose::Thing))
            .collect(),
    )
    .map(|methods| say(Key::OnlyMethods, [methods]))
}

fn version(version: i64) -> Filling {
    match u64::try_from(version) {
        Ok(number) => vec![Part::Number(number)],
        Err(_) => vec![Part::Plain(version.to_string())],
    }
}

fn install_words(
    install: &Install,
    home: Option<&str>,
    signed: &Signed,
    app: &App<'_>,
) -> InstallWords {
    let runs_on = match &install.runs_on {
        RunsOn::ThisComputer => Some(computer(home, None, false)),
        RunsOn::OtherComputer => None,
        RunsOn::NotKnown => install.automation.computer.as_ref().and_then(called),
        RunsOn::Member(id) => name(
            resolve_vault(id, signed, app).as_deref(),
            Whose::Computer(Some(id.clone())),
        ),
    };
    let says = signed.says_itself.as_ref();
    InstallWords {
        runs_on: runs_on.map_or_else(
            || words(Key::InstallRunsElsewhere),
            |name| say(Key::InstallRunsOn, [name]),
        ),
        version: say(Key::InstallVersion, [version(install.automation.version)]),
        allows: (!install.permissions.is_empty() || !install.requests.is_empty())
            .then(|| words(Key::InstallYouAllow)),
        requests: install.requests.iter().map(install_request).collect(),
        says_itself: says.map(|_| words(Key::InstallSaysItself)),
        source: says.and_then(|said| said.source.as_ref()).map(source),
        trial: says
            .filter(|said| said.dry_run.is_some())
            .map(|_| words(Key::ApprovalTrial)),
        comparison: says.and_then(|said| said.comparison.as_ref()).map(compared),
        capabilities: says
            .filter(|said| !said.capabilities.is_empty())
            .map(|_| words(Key::CapabilitiesTitle)),
    }
}

fn install_request(request: &InstallRequest) -> InstallRequestWords {
    InstallRequestWords {
        subject: words(match request.wants {
            InstallWants::Secret { .. } => Key::SubjectSecret,
            InstallWants::SavedKey { .. } => Key::SubjectCredential,
            InstallWants::Connection { .. } => Key::SubjectConnection,
        }),
        destination: destination(&request.goes_to),
        methods: methods(&request.methods),
        lasts: lasts(request.lasts),
    }
}

fn access_name(who: &Who) -> &str {
    match who {
        Who::Plugin(name) | Who::Module(name) => name,
    }
}

pub(crate) fn access_title(who: &Who, new_plugin: bool) -> Sentence {
    if new_plugin {
        return say(Key::AccessAdd, [marked(Some(access_name(who)))]);
    }
    match who {
        Who::Plugin(name) => say(Key::AccessGive, [marked(Some(name))]),
        Who::Module(name) => settings::known_part(name).map_or_else(
            || say(Key::AccessGiveUnknown, [marked(Some(name))]),
            |module| say(Key::AccessGivePart, [words(module).parts]),
        ),
    }
}

fn vault_words(access: &VaultAccess) -> VaultWords {
    let (grants, asked_name) = match &access.change {
        VaultChange::TakesIn {
            gets, asked_name, ..
        } => (
            gets.as_slice(),
            (asked_name != access_name(&access.who)).then_some(asked_name.as_str()),
        ),
        VaultChange::Gives(grant) => (std::slice::from_ref(grant), None),
    };
    VaultWords {
        grants: grants.iter().map(grant).collect(),
        asked_name: quoted(asked_name).map(|name| say(Key::AccessAskedName, [name])),
        lasts: words(Key::LastsRevoked),
    }
}

fn grant(grant: &VaultGrant) -> Sentence {
    let (key, name) = match (&grant.entries, grant.right) {
        (VaultEntries::One(name), VaultRight::Read) => (Key::AccessReadOne, name),
        (VaultEntries::One(name), VaultRight::List) => (Key::AccessListOne, name),
        (VaultEntries::Category(name), VaultRight::Read) => (Key::AccessReadAll, name),
        (VaultEntries::Category(name), VaultRight::List) => (Key::AccessListAll, name),
    };
    say(key, [marked(Some(name))])
}

fn no_yes(no: &NoYes, signed: &Signed, home: Option<&str>, device: Device) -> Sentence {
    let vault = signed
        .vault
        .as_ref()
        .map_or((None, None), |one| (one.name.as_deref(), one.id.as_deref()));
    match no {
        NoYes::OnlyNo => signed
            .only_no
            .first()
            .map_or_else(|| words(Key::NoUnreadable), |why| only_no(*why, device)),
        NoYes::WordsNotReadable => words(Key::NoWordsUnreadable),
        NoYes::NoComputerName => say(Key::OnlyNoComputer, [device_words(device, true)]),
        NoYes::VaultRefused(code_) => say(Key::NothingAllowed, [code(code_, vault, device).parts]),
        NoYes::RequestOver => words(Key::NoRequestOver),
        NoYes::ComputerTooOld => say(Key::NoTooOld, [computer(home, None, false)]),
        NoYes::NotReadYet => say(Key::NoNotReadYet, [computer(home, None, false)]),
        NoYes::NotHere(why) => not_here(why, home, vault, device),
        NoYes::NothingOn(why) => words(match why {
            NothingOn::NoneOn => Key::OnNone,
            NothingOn::NoLengthInCommon => Key::OnNoLength,
            NothingOn::NotUsable => Key::OnNotUsable,
        }),
    }
}

pub(crate) fn not_here(
    why: &NotHere,
    home: Option<&str>,
    vault: VaultName<'_>,
    device: Device,
) -> Sentence {
    let (name, id) = vault;
    match why {
        NotHere::Preparing => say(
            Key::HerePreparing,
            [device_words(device, false), computer(home, None, false)],
        ),
        NotHere::NoScreenLock => say(
            Key::HereNoLock,
            [device_words(device, false), lock_words(device)],
        ),
        NotHere::NoFinger => say(
            Key::HereNoFinger,
            [
                settings_words(device),
                device_words(device, false),
                lock_words(device),
            ],
        ),
        NotHere::NoSensor => say(Key::HereNoSensor, [device_words(device, true)]),
        NotHere::NotAccepted => say(
            Key::HereNotAccepted,
            [device_words(device, true), computer(home, None, false)],
        ),
        NotHere::NotAcceptedAtTheVault => say(
            Key::HereNotAccepted,
            [device_words(device, true), computer(name, id, false)],
        ),
        NotHere::VaultTakesNoPhones => say(Key::HereNoPhones, [computer(name.or(home), id, false)]),
        NotHere::VaultRefusesThisPhone => say(Key::HereRefused, [device_words(device, true)]),
        NotHere::VaultWantsAWord { .. } => say(
            Key::HereConfirm,
            [
                device_words(device, false),
                computer(name.or(home), id, false),
            ],
        ),
        NotHere::VaultIsElsewhere => say(Key::HereElsewhere, [device_words(device, false)]),
        NotHere::VaultIsAway => say(Key::HereAway, [computer(name, id, true)]),
    }
}

pub(crate) fn only_no(why: OnlyNo, device: Device) -> Sentence {
    match why {
        OnlyNo::Unreadable(_) | OnlyNo::Choices => words(Key::NoUnreadable),
        OnlyNo::Contradiction(_) => words(Key::NoContradicts),
        OnlyNo::HiddenCharacters => say(Key::OnlyHidden, [device_words(device, false)]),
        OnlyNo::HiddenValue => say(Key::NoHiddenValue, [device_words(device, false)]),
        OnlyNo::UnknownWord(_) | OnlyNo::NewerVersion => words(Key::NoNewer),
        OnlyNo::MoreThanShown => words(Key::NoMoreThanShown),
        OnlyNo::NeedsMore => words(Key::NoNeedsMore),
        OnlyNo::TooManyThings(number_) => say(Key::NoTooMany, [number(number_)]),
        OnlyNo::OtherComputer => words(Key::NoOtherComputer),
        OnlyNo::OtherVault => words(Key::NoOtherVault),
        OnlyNo::NoFonso => words(Key::NoFonso),
    }
}

pub(crate) fn line(
    line: &SignedLine,
    home: Option<&str>,
    vault: VaultName<'_>,
    device: Device,
) -> Sentence {
    match line {
        SignedLine::ChangedMeanwhile => words(Key::SignedChanged),
        SignedLine::WrongSignature => words(Key::SignedWrong),
        SignedLine::CannotBeWritten => say(Key::SignedCannot, [device_words(device, false)]),
        SignedLine::Time(timing) => match timing.state {
            TimeState::CheckClock => say(Key::SignedCheckClock, [device_words(device, false)]),
            TimeState::PermissionOver => words(Key::SignedPermissionOver),
            TimeState::DeliveryOver => words(Key::SignedDeliveryOver),
            TimeState::Open => words(Key::LineNotAnswered),
            TimeState::RequestOver => words(Key::CodeExpired),
        },
        SignedLine::NotVerified => words(Key::SignedNotVerified),
        SignedLine::TapNotSetUp => say(Key::SignedTapNotSetUp, [computer(home, None, false)]),
        SignedLine::VaultNotAllowed { granted, .. } => words(if granted.is_empty() {
            Key::SignedVaultRefused
        } else {
            Key::SignedVaultNotAll
        }),
        SignedLine::VaultRefused(code_) => {
            say(Key::NothingAllowed, [code(code_, vault, device).parts])
        }
        SignedLine::VaultNotReached => words(Key::SignedVaultAway),
    }
}

fn code(code: &VaultCode, vault: VaultName<'_>, device: Device) -> Sentence {
    match code {
        VaultCode::ApprovalInvalid => words(Key::CodeInvalid),
        VaultCode::PhoneNotRegistered => say(Key::CodeNoKeys, [device_words(device, false)]),
        VaultCode::PhoneNotAttested => words(Key::CodeNotGenuine),
        VaultCode::PhoneKeyConflict => say(
            Key::CodeOtherKeys,
            [device_words(device, false), device_words(device, true)],
        ),
        VaultCode::ApprovalKeyUnproven => say(Key::CodeKeyUnproven, [device_words(device, false)]),
        VaultCode::PairingUnavailable => say(Key::CodeNoPairing, [device_words(device, false)]),
        VaultCode::StoreError => words(Key::CodeStore),
        VaultCode::NotFound => say(Key::CodeNotFound, [device_words(device, false)]),
        VaultCode::PhoneAccessOff => say(Key::HereNoPhones, [computer(vault.0, vault.1, false)]),
        VaultCode::SyncNotReady => say(Key::CodeSyncNotReady, [computer(vault.0, vault.1, true)]),
        VaultCode::LocalProgramsDisabled => {
            say(Key::CodeNoPrograms, [computer(vault.0, vault.1, true)])
        }
        VaultCode::HomeElsewhere => words(Key::CodeHomeElsewhere),
        VaultCode::SetupIncomplete => words(Key::CodeSetup),
        VaultCode::RemoteSetupIncomplete => words(Key::CodeRemoteSetup),
        VaultCode::AlreadyDecided => words(Key::CodeDecided),
        VaultCode::Expired => words(Key::CodeExpired),
        VaultCode::StatementChanged | VaultCode::PrincipalNotEnrolled => words(Key::CodeChanged),
        VaultCode::EnrollmentNameInUse | VaultCode::EnrollmentNameHasGrants => {
            words(Key::CodeNameUsed)
        }
        VaultCode::GrantConflict => words(Key::CodeGrantConflict),
        VaultCode::CredentialReplaced => words(Key::CodeReplaced),
        VaultCode::GrantRevocationsPending => words(Key::CodeRevoking),
        VaultCode::LimitExceeded => words(Key::CodeTooLarge),
        VaultCode::InvalidParams | VaultCode::UnknownMethod => words(Key::CodeNotUnderstood),
        VaultCode::Other(_) => words(Key::CodeOther),
    }
}

/// The system's prompt for a signature. The title says what is allowed and the line says who
/// gets it, how long, and where, in that order so a prompt cut from the end loses the place first.
/// Everything comes from what is signed, except the names of computers that the app itself knows.
/// The title is never `CheckTitle::Card`.
pub fn sign(words: &SignWords, app: &App<'_>) -> CheckWords {
    match app.language {
        crate::Language::English => {}
    }
    let computer_name = Some(computer_of(&words.place));
    let facts = words.facts.as_deref();
    let title = match facts {
        Some(Facts::Settings(_)) => crate::en::words(Key::SignSettingsTitle),
        Some(
            facts @ (Facts::Permission(_)
            | Facts::Permissions(_)
            | Facts::Install(_)
            | Facts::SecretUse(_)
            | Facts::VaultAccess(_)),
        ) => question(facts, computer_name, app.device).title,
        None => crate::en::words(Key::CheckTitle),
    };
    let duration = words.choice.lasts.map(lasts).or_else(|| {
        facts
            .is_some_and(|facts| matches!(facts, Facts::VaultAccess(_)))
            .then(|| lasts(Lasts::UntilRevoked))
    });
    let segments: Vec<Filling> = [
        facts.and_then(|facts| who_gets_it(facts, computer_name, app.device)),
        duration.map(|sentence| sentence.parts),
        Some(sign_where(words, app)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut segments = segments.into_iter();
    let line = match segments.next() {
        Some(first) => segments.fold(
            Sentence {
                key: Key::Parts,
                parts: first,
            },
            |left, right| say(Key::Parts, [left.parts, right]),
        ),
        None => crate::en::words(Key::CheckEverywhere),
    };
    CheckWords {
        title: CheckTitle::App(title),
        line,
    }
}

/// Who gets what is signed, when the title doesn't say it. [`SignWords::who`] is not used: it's who
/// asks, and a Fonso can ask for a permission that another one gets.
fn who_gets_it(facts: &Facts, computer_name: Option<&str>, device: Device) -> Option<Filling> {
    let same = |all: Vec<Filling>| {
        let mut all = all.into_iter();
        let first = all.next()?;
        all.all(|one| first == one).then_some(first)
    };
    let holders = |permissions: &[Permission]| {
        same(
            permissions
                .iter()
                .flat_map(|one| &one.rows)
                .map(|one| holder(&one.holder, device).parts)
                .collect(),
        )
    };
    match facts {
        Facts::Permission(permission) => holders(std::slice::from_ref(permission)),
        Facts::Permissions(permissions) => holders(permissions),
        Facts::SecretUse(use_) => same(
            use_.requests
                .iter()
                .filter_map(|one| one.says.as_ref())
                .map(|one| asker(&one.asks, computer_name, device))
                .collect(),
        ),
        // These titles name the automation or the plugin that gets it, and a settings change has nobody.
        Facts::Install(_) | Facts::VaultAccess(_) | Facts::Settings(_) => None,
    }
}

fn sign_where(words: &SignWords, app: &App<'_>) -> Filling {
    let on = |who| say(Key::CheckOn, [who]).parts;
    match &words.choice.reach {
        Reach::ThisComputer => on(computer(Some(computer_of(&words.place)), None, false)),
        Reach::OnlyVault { vault } => {
            let known = words
                .vault
                .as_ref()
                .filter(|place| place.id.as_deref() == Some(vault.as_str()))
                .and_then(|place| place.name.as_deref())
                .map(str::to_owned)
                .or_else(|| (app.computer)(vault));
            match known {
                Some(known) => on(computer(Some(&known), Some(vault), false)),
                None => {
                    let short: String = vault
                        .split_once(':')
                        .map_or(vault.as_str(), |(_, raw)| raw)
                        .chars()
                        .take(8)
                        .collect();
                    on(computer(Some(&short), Some(vault), false))
                }
            }
        }
        Reach::ListedComputers | Reach::EachPart => match &words.place {
            Place::On(name_) => on(computer(Some(name_), None, false)),
            Place::EveryComputer { .. } => crate::en::words(Key::CheckEverywhere).parts,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text;

    #[test]
    fn negative_version_is_plain_and_nonnegative_is_number() {
        assert_eq!(version(4), vec![Part::Number(4)]);
        let negative = version(-12);
        assert_eq!(negative, vec![Part::Plain("-12".to_owned())]);
        assert_eq!(text(&say(Key::InstallVersion, [negative])), "Version -12");
    }
}
