//! Words on a card whose yes is a signature. Only the signed facts describe what is allowed.

use phone_approval::{
    KeyNote, NoDoes, NoYes, NotHere, Page, Place, SignWords, Signed, SignedLine, State, StaysOff,
    Switch, Yes,
};
use phone_signed::{
    Asker, Choice, Computer, Decision, Destination, Effect, Facts, Holder, Install, InstallRequest,
    InstallWants, Lasts, Named, NothingOn, OnlyNo, Part as AskerPart, Permission, Reach, Request,
    ResourceKind, Row, RunsOn, SecretUse, SubjectKind, Undoable, Use, VaultAccess, VaultChange,
    VaultEntries, VaultGrant, VaultRight, Wants, Who,
};
use service_answers::VaultCode;

use crate::{
    App, CheckBy, Device,
    approval::{CheckTitle, CheckWords, ComparisonWords, Heading, compared, computer_of, source},
    parts::{
        FillSentence, Filling, Requester, address, home_name, marked, name, quoted, render,
        render1, unnamed,
    },
    settings, transfer, w,
};
use sentences::{Language, Of, Piece, Sentence};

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
    /// The checked recovery transfer details, present only when the whole description renders.
    pub transfer: Option<transfer::RecoveryTransferWords>,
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
    /// The labels for a single program that gets a saved password, when the full description can be shown.
    pub program: Option<RequestProgramWords>,
}

/// The labels beside every destination. The actual addresses remain whole in the facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestinationWords {
    /// What the listed destinations mean.
    pub title: Sentence,
    /// Where the key goes in a request, if it is a key.
    pub key_place: Option<Sentence>,
}

/// Words beside a local program's details. Paths and argument lines stay in `Wants::Program`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestProgramWords {
    /// Beside the requested program path.
    pub path: Sentence,
    /// Beside the resolved file when different from the requested path.
    pub file: Sentence,
    /// Above the arguments, or the whole line when there are none.
    pub arguments: Sentence,
    /// Beside the working folder.
    pub folder: Sentence,
    /// Beside the computer's name.
    pub computer: Sentence,
    /// The paired computer's name from the page.
    pub computer_name: Sentence,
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
    /// What each ability is, in the order of [`effects`](Self::effects). Show it in place of the ability's `label`, which is signed in English.
    /// `None` where the words here wouldn't be sure to say the same: then show the `label` as it came.
    pub abilities: Vec<Option<Sentence>>,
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

pub(crate) fn show(
    signed: &Signed,
    page: &Page,
    description: Option<transfer::Description>,
    app: &App<'_>,
) -> SignedWords {
    let lang = crate::language(app.language);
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
            let said = only_no(lang, *why, app.device);
            if !reasons.contains(&said) {
                reasons.push(said);
            }
        }
        reasons
    } else {
        signed
            .no_yes
            .as_ref()
            .map(|why| no_yes(lang, why, signed, computer_name, app.device))
            .into_iter()
            .collect()
    };
    let mut result = SignedWords {
        question: Heading::new(
            if signed.only_no.iter().any(no_device_can_allow) {
                w::approval::approval_only_no(lang)
            } else {
                w::approval::approval_elsewhere(lang)
            },
            None,
        ),
        asker_note: None,
        requests: Vec::new(),
        lengths: signed
            .lengths
            .iter()
            .map(|one| length(lang, one, signed))
            .collect(),
        lengths_title: (signed.lengths.len() > 1).then(|| w::signed::how_long(lang)),
        reach,
        covers: chosen
            .and_then(|choice| workers(lang, choice))
            .into_iter()
            .collect(),
        lasts_long: None,
        yes: signed
            .yes
            .as_ref()
            .map(|one| yes(lang, one, signed, app.check)),
        no_yes,
        open_settings: matches!(
            signed.no_yes,
            Some(NoYes::NotHere(NotHere::NoScreenLock | NotHere::NoFinger))
        )
        .then(|| w::signed::open_settings(lang)),
        permissions: Vec::new(),
        settings: None,
        install: None,
        vault: None,
        transfer: None,
    };
    let Some(facts) = facts else { return result };
    if !matches!(facts, Facts::RecoveryTransfer(_)) {
        result.question = question(lang, facts, signed.no_does, computer_name, app.device);
    }
    if matches!(facts, Facts::Settings(_)) && matches!(page.state, State::Settled(_)) {
        // "It doesn't count until you approve it" is over with the answer.
        result.question.line = None;
    }
    match facts {
        Facts::Permission(permission) => result
            .permissions
            .push(permission_words(lang, permission, signed, true, app.device)),
        Facts::Permissions(permissions) => {
            result.permissions = permissions
                .iter()
                .map(|p| permission_words(lang, p, signed, false, app.device))
                .collect()
        }
        Facts::Settings(settings) => {
            let mut its = settings::show(
                lang,
                settings,
                &signed.changes,
                signed.no_does,
                computer_name,
            );
            if matches!(page.state, State::Settled(_)) || page.key_note == Some(KeyNote::NotListed)
            {
                // There's no button that it could explain.
                its.no_note = None;
            }
            result.settings = Some(its);
        }
        Facts::Install(install) => {
            result.permissions = install
                .permissions
                .iter()
                .map(|one| permission_words(lang, &one.permission, signed, false, app.device))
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
            if use_.requests.iter().any(is_program) {
                if let [shown] = result.requests.as_mut_slice()
                    && let Some((heading, words)) =
                        program_request(lang, use_, &page.place, app.device)
                {
                    result.question = heading;
                    result.reach =
                        chosen.map(|_| w::signed::reach_only(lang, home_name(computer_name, None)));
                    shown.program = Some(words);
                } else {
                    result.question = Heading::new(w::signed::no_unreadable(lang), None);
                    if result.yes.take().is_some() {
                        result.no_yes.push(w::signed::no_unreadable(lang));
                    }
                }
            }
            // The program heading already says when the device does not know the
            // Fonso. A missing local name does not prove it belongs to someone else.
            result.asker_note = use_
                .requests
                .iter()
                .filter(|request| !is_program(request))
                .filter_map(|one| one.says.as_ref())
                .any(|one| {
                    one.asks
                        .fonso
                        .as_ref()
                        .is_some_and(|who| named_fonso(who).is_none())
                })
                .then(|| w::signed::asker_not_yours(lang));
            result.lasts_long = signed
                .yes
                .as_ref()
                .and_then(|yes| lasts_long(lang, yes, use_, app.device));
            result.covers.clear();
            if chosen.is_some() {
                for one in use_
                    .requests
                    .iter()
                    .filter_map(|one| one.says.as_ref())
                    .map(|value| covers(lang, value))
                {
                    if !result.covers.contains(&one) {
                        result.covers.push(one);
                    }
                }
            }
        }
        Facts::VaultAccess(access) => result.vault = Some(vault_words(lang, access)),
        Facts::RecoveryTransfer(_) => {
            result.reach = None;
            if let Some(description) = description {
                result.question = Heading::new(description.question, None);
                result.transfer = Some(description.details);
                result.yes = signed.yes.as_ref().map(|_| description.give);
            } else {
                result.question = Heading::new(w::signed::no_unreadable(lang), None);
                result.yes = None;
            }
        }
    }
    result
}

fn question(
    lang: Language,
    facts: &Facts,
    no_does: NoDoes,
    computer_name: Option<&str>,
    device: Device,
) -> Heading {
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
                        lang,
                        name.name.as_deref().or(Some(&name.id)),
                        row.subject.destination.as_ref(),
                    )
                }
                _ => None,
            };
            (
                login.unwrap_or_else(|| permission_title(lang, permission.decision, 1)),
                None,
            )
        }
        Facts::Permissions(permissions) => {
            let first = permissions
                .first()
                .map_or(Decision::Use, |one| one.decision);
            (permission_title(lang, first, permissions.len()), None)
        }
        Facts::Settings(settings) => {
            return settings::question(lang, settings, no_does, computer_name);
        }
        Facts::Install(install) => (
            quoted(lang, Some(&install.automation.flow_id)).map_or_else(
                || w::signed::permission_install(lang),
                |flow| w::signed::install_title(lang, flow),
            ),
            Some(w::signed::install_text(lang)),
        ),
        Facts::SecretUse(use_) => (
            wants(lang, use_, computer_name, device),
            never_seen(lang, use_),
        ),
        Facts::VaultAccess(access) => (
            access_title(
                lang,
                &access.who,
                matches!(access.change, VaultChange::TakesIn { .. }),
            ),
            Some(render(
                lang,
                match &access.change {
                    VaultChange::TakesIn { gets, .. } if gets.is_empty() => {
                        w::signed::access_nothing
                    }
                    VaultChange::TakesIn { .. } | VaultChange::Gives(_) => w::signed::access_can,
                },
            )),
        ),
        Facts::RecoveryTransfer(transfer) => (
            transfer
                .names
                .as_ref()
                .and_then(|names| transfer::question(lang, names))
                .unwrap_or_else(|| w::signed::no_unreadable(lang)),
            None,
        ),
    };
    Heading::new(title, line)
}

/// The question for one permission or for several.
pub(crate) fn permission_title(lang: Language, decision: Decision, count: usize) -> Sentence {
    if count == 1 {
        return render(
            lang,
            match decision {
                Decision::Install => w::signed::permission_install,
                Decision::Use => w::signed::permission_use,
                Decision::InstallAndUse => w::signed::permission_install_use,
                Decision::KeepExisting => w::signed::permission_keep,
            },
        );
    }
    let key = match decision {
        Decision::Use => w::signed::permission_many,
        Decision::KeepExisting => w::signed::permission_many_keep,
        Decision::Install | Decision::InstallAndUse => w::signed::permission_many_install,
    };
    key(lang, count as u64)
}

fn named_fonso(fonso: &Named) -> Option<Filling> {
    name(fonso.name.as_deref(), Of::Fonso, Some(&fonso.id))
}

fn is_program(request: &Request) -> bool {
    request
        .says
        .as_ref()
        .is_some_and(|one| matches!(one.wants, Wants::Program { .. }))
}

fn program_request(
    lang: Language,
    requests: &SecretUse,
    place: &Place,
    device: Device,
) -> Option<(Heading, RequestProgramWords)> {
    let [request] = requests.requests.as_slice() else {
        return None;
    };
    let use_ = request.says.as_ref()?;
    let Wants::Program {
        name: password,
        program,
        argument_lines,
        ..
    } = &use_.wants
    else {
        return None;
    };
    if request.only_no.is_some() {
        return None;
    }
    let Place::On(computer) = place else {
        return None;
    };
    let computer = full_name(computer, Of::Computer, None)?;
    let program = full_name(program, Of::Program, None)?;
    let password = quoted(lang, Some(full_text(password)?))?;
    let title = program_title(
        lang,
        &use_.asks.part,
        use_.asks.fonso.as_ref(),
        device,
        program.clone(),
        computer.clone(),
    )?;
    let line = w::signed::program_gets_password(lang, password, program);
    Some((
        Heading::new(title, Some(line)),
        RequestProgramWords {
            path: w::signed::program_path(lang),
            file: w::signed::program_file(lang),
            arguments: if argument_lines.is_empty() {
                w::signed::program_no_arguments(lang)
            } else {
                w::signed::program_arguments(lang)
            },
            folder: w::signed::resource_folder(lang),
            computer: w::signed::program_computer(lang),
            computer_name: Sentence {
                language: lang,
                pieces: computer.pieces().to_vec(),
            },
        },
    ))
}

fn full_text(text: &str) -> Option<&str> {
    let rendered = sentences::outside(text)?;
    // Ignore only the Unicode direction markers the renderer adds around the name.
    let plain = rendered
        .strip_prefix('\u{2068}')
        .and_then(|value| value.strip_suffix('\u{2069}'))
        .unwrap_or(&rendered);
    (plain == text).then_some(text)
}

pub(crate) fn full_name(text: &str, of: Of, id: Option<&str>) -> Option<Filling> {
    name(Some(full_text(text)?), of, id)
}

fn program_fonso(fonso: &Named) -> Option<Filling> {
    full_name(fonso.name.as_deref()?, Of::Fonso, Some(&fonso.id))
}

pub(crate) fn program_title(
    lang: Language,
    part: &AskerPart,
    fonso: Option<&Named>,
    device: Device,
    program: Filling,
    computer: Filling,
) -> Option<Sentence> {
    let who = match (part, fonso) {
        // Knowing the Fonso’s name does not identify who an unfamiliar requester role represents.
        (AskerPart::Other(_), _) => return None,
        (AskerPart::Worker, Some(fonso)) if !fonso.needs_id => {
            Requester::new(w::Asker::Worker, Some(program_fonso(fonso)?))
        }
        (AskerPart::Worker, _) => Requester::new(w::Asker::UnknownWorker, None),
        (AskerPart::Itself, Some(fonso)) if !fonso.needs_id => {
            Requester::new(w::Asker::Fonso, Some(program_fonso(fonso)?))
        }
        (AskerPart::Itself, Some(_)) => Requester::new(w::Asker::UnknownFonso, None),
        (AskerPart::Itself, None) => Requester::new(w::Asker::ProgramOnHome, None),
    };
    Some(w::signed::wants_program(
        lang,
        who.kind,
        device.into(),
        who.fonso,
        computer,
        program,
    ))
}

fn asker(asker: &Asker, computer_name: Option<&str>) -> Requester {
    match asker.part {
        AskerPart::Itself | AskerPart::Other(_) => asker.fonso.as_ref().map_or_else(
            || Requester {
                home: home_name(computer_name, None),
                ..Requester::new(w::Asker::ProgramOnHome, None)
            },
            |fonso| {
                named_fonso(fonso).map_or_else(
                    || Requester::new(w::Asker::UnknownFonso, None),
                    |name| Requester::new(w::Asker::Fonso, Some(name)),
                )
            },
        ),
        AskerPart::Worker => asker.fonso.as_ref().map_or_else(
            || Requester::new(w::Asker::UnknownWorker, None),
            |fonso| Requester::new(w::Asker::Worker, named_fonso(fonso)),
        ),
    }
}

fn wants(
    lang: Language,
    use_: &SecretUse,
    computer_name: Option<&str>,
    device: Device,
) -> Sentence {
    let mut readable = use_.requests.iter().filter_map(|one| one.says.as_ref());
    let first = readable.next();
    let who = first
        .map(|one| asker(&one.asks, computer_name))
        .filter(|who| {
            readable.all(|one| {
                let other = asker(&one.asks, computer_name);
                who.kind == other.kind
                    && same_filling(&who.fonso, &other.fonso)
                    && same_filling(&who.home, &other.home)
            })
        })
        .unwrap_or_else(|| Requester::new(w::Asker::Fonso, None));
    if use_.requests.len() > 1 {
        return secrets_title(lang, who, device, use_.requests.len());
    }
    match first.map(|one| &one.wants) {
        Some(Wants::Secret { name, goes_to, .. }) => signs_in(lang, Some(name), Some(goes_to))
            .unwrap_or_else(|| secrets_title(lang, who, device, 1)),
        Some(Wants::Sudo { user, .. }) => sudo_title(lang, who, device, user),
        Some(Wants::Ssh { host, .. }) => ssh_title(lang, who, device, host),
        Some(Wants::Program { .. }) | None => secrets_title(lang, who, device, 1),
    }
}

pub(crate) fn secrets_title(
    lang: Language,
    who: Requester,
    device: Device,
    count: usize,
) -> Sentence {
    if count > 1 {
        w::signed::wants_secrets(
            lang,
            who.kind,
            count as u64,
            device.into(),
            who.fonso,
            who.home,
        )
    } else {
        w::signed::wants_secret(lang, who.kind, device.into(), who.fonso, who.home)
    }
}

pub(crate) fn sudo_title(lang: Language, who: Requester, device: Device, user: &str) -> Sentence {
    match (user != "root").then(|| quoted(lang, Some(user))).flatten() {
        Some(user) => {
            w::signed::wants_sudo_as(lang, who.kind, device.into(), who.fonso, who.home, user)
        }
        None => w::signed::wants_sudo(lang, who.kind, device.into(), who.fonso, who.home),
    }
}

pub(crate) fn ssh_title(lang: Language, who: Requester, device: Device, host: &str) -> Sentence {
    w::signed::wants_ssh(
        lang,
        who.kind,
        device.into(),
        who.fonso,
        who.home,
        marked(lang, Some(host)),
    )
}

fn same_filling(left: &Filling, right: &Filling) -> bool {
    // The title can say one name when the displayed names agree, even if the rows have separate ids beside them.
    left.pieces().len() == right.pieces().len()
        && left
            .pieces()
            .iter()
            .zip(right.pieces())
            .all(|(left, right)| match (left, right) {
                (Piece::Name { text: left, .. }, Piece::Name { text: right, .. }) => left == right,
                _ => left == right,
            })
}

fn signs_in(
    lang: Language,
    name: Option<&str>,
    destination: Option<&Destination>,
) -> Option<Sentence> {
    let Some(Destination::Login { origins }) = destination else {
        return None;
    };
    sign_in_title(lang, name?, origins)
}

/// "Sign in to example.com with the saved login “work”?" `None` if the login has no name that can be shown.
pub(crate) fn sign_in_title(lang: Language, login: &str, origins: &[String]) -> Option<Sentence> {
    let login = quoted(lang, Some(login))?;
    let [site] = origins else {
        return Some(w::signed::wants_login_several(lang, login));
    };
    // A non-HTTPS origin must show its scheme; a port other than the HTTPS default is part of the address.
    let site = site.strip_prefix("https://").map_or(site.as_str(), |rest| {
        rest.strip_suffix(":443").unwrap_or(rest)
    });
    Some(match address(site) {
        Some(site) => w::signed::wants_login(lang, login, site),
        None => w::signed::wants_login_quoted_site(lang, login, marked(lang, Some(site))),
    })
}

/// The computer presses the sign-in button for every request on the card. Then one sentence above them is enough.
fn all_sign_in(use_: &SecretUse) -> bool {
    use_.requests
        .iter()
        .all(|request| request.says.as_ref().is_some_and(|one| one.signs_in))
}

fn never_seen(lang: Language, use_: &SecretUse) -> Option<Sentence> {
    let places = use_
        .requests
        .iter()
        .map(
            |request| match request.says.as_ref().map(|one| &one.wants) {
                Some(Wants::Secret { goes_to, .. }) => Ok(Some(goes_to)),
                Some(Wants::Sudo { .. } | Wants::Ssh { .. } | Wants::Program { .. }) => Err(()),
                None => Ok(None),
            },
        )
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    Some(render(
        lang,
        if places
            .iter()
            .all(|one| matches!(one, Some(Destination::Login { .. })))
        {
            if all_sign_in(use_) {
                w::signed::login_pressed
            } else {
                w::signed::login_never_seen
            }
        } else if !places
            .iter()
            .all(|one| matches!(one, Some(Destination::Key { .. })))
        {
            w::signed::neither_never_seen
        } else if places.len() > 1 {
            w::signed::secrets_never_seen
        } else {
            w::signed::secret_never_seen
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
    let lang = crate::language(app.language);
    let mut result = RequestWords {
        switch: switch.and_then(|one| switch_words(lang, one, app.device)),
        ..RequestWords::default()
    };
    let Some(use_) = &request.says else {
        result.unreadable = Some(w::signed::no_unreadable(lang));
        return result;
    };
    result.signs_in = (use_.signs_in && !all_sign_in).then(|| w::signed::login_presses(lang));
    match &use_.wants {
        Wants::Secret { goes_to, .. } => result.destination = Some(destination(lang, goes_to)),
        Wants::Program {
            undoable,
            purpose,
            expects,
            ..
        }
        | Wants::Sudo {
            undoable,
            purpose,
            expects,
            ..
        } => {
            let who = use_.asks.fonso.as_ref().and_then(|fonso| {
                if matches!(use_.wants, Wants::Program { .. }) {
                    (!fonso.needs_id).then(|| program_fonso(fonso)).flatten()
                } else {
                    named_fonso(fonso)
                }
            });
            result.undoable = Some(render1(
                lang,
                match undoable {
                    Undoable::Yes => w::signed::undo_yes,
                    Undoable::No => w::signed::undo_no,
                    Undoable::Unknown => w::signed::undo_unknown,
                },
                who.clone().unwrap_or_else(unnamed),
            ));
            if !purpose.trim().is_empty() {
                result.why = Some(w::approval::why_in_words(
                    lang,
                    who.clone().unwrap_or_else(unnamed),
                ));
            }
            if !expects.trim().is_empty() {
                result.expects = Some(w::signed::expects_in_words(
                    lang,
                    who.unwrap_or_else(unnamed),
                ));
            }
        }
        Wants::Ssh { .. } => (),
    }
    result.asked_from = use_.asked_from.as_deref().map(|id| {
        let name_ = resolve_vault(id, signed, app);
        let computer = home_name(name_.as_deref(), Some(id));
        w::signed::asked_from(lang, computer)
    });
    result
}

fn switch_words(lang: Language, switch: &Switch, device: Device) -> Option<Sentence> {
    if switch.left_out.is_some() {
        return Some(w::signed::thing_left_out(lang));
    }
    match switch.stays_off {
        None => None,
        Some(StaysOff::CannotBeAllowed(why)) => Some(only_no(lang, why, device)),
        Some(StaysOff::Over) => Some(w::signed::thing_over(lang)),
    }
}

fn destination(lang: Language, destination: &Destination) -> DestinationWords {
    let (title, key_place) = match destination {
        Destination::Key { location, .. } => (
            w::signed::secret_sent_only(lang),
            Some(key_place(lang, location)),
        ),
        Destination::Login { .. } => (w::signed::secret_signs_in(lang), None),
        Destination::Sudo {
            computer: target, ..
        } => (
            w::signed::secret_sudo_on(
                lang,
                called(target).unwrap_or_else(|| home_name(None, None)),
            ),
            None,
        ),
    };
    DestinationWords { title, key_place }
}

fn key_place(lang: Language, location: &str) -> Sentence {
    let (place, arg) = location
        .split_once(':')
        .map_or((location, None), |(left, right)| {
            (left, quoted(lang, Some(right)))
        });
    match (place, arg) {
        ("authorization_bearer", _) => w::signed::key_bearer(lang),
        ("header", Some(arg)) => w::signed::key_header(lang, arg),
        ("query", Some(arg)) => w::signed::key_query(lang, arg),
        ("authorization_basic", Some(arg)) => w::signed::key_basic(lang, arg),
        ("json_pointer", Some(arg)) => w::signed::key_json(lang, arg),
        _ => w::signed::key_place_unknown(lang),
    }
}

fn called(one: &Computer) -> Option<Filling> {
    let id = Some(one.machine_id.as_str());
    let named = name(one.name.as_deref(), Of::Computer, id);
    if one.needs_id {
        marked_computer(one.name.as_deref(), &one.short_id, id)
            .or_else(|| name(Some(&one.short_id), Of::Computer, id))
    } else {
        named
    }
}

fn marked_computer(name: Option<&str>, mark: &str, id: Option<&str>) -> Option<Filling> {
    Filling::name_with_mark(name?, mark, Of::Computer, id)
}

pub(crate) fn lasts(lang: Language, lasts: Lasts) -> Sentence {
    match lasts {
        Lasts::Once => w::signed::lasts_once(lang),
        Lasts::Day => w::signed::lasts_day(lang),
        Lasts::Hour { .. } => w::signed::lasts_hour(lang),
        Lasts::HourFromNow => w::signed::lasts_hour_from_now(lang),
        Lasts::Until { ends_at_ms } => w::signed::lasts_until(lang, Filling::time(ends_at_ms)),
        Lasts::UntilRevoked => w::signed::lasts_revoked(lang),
        Lasts::WhileInstalled => w::signed::lasts_installed(lang),
    }
}

fn length(lang: Language, one: &Choice, signed: &Signed) -> Option<Sentence> {
    let Some(duration) = one.lasts else {
        return (signed.lengths.len() > 1).then(|| w::signed::how_long(lang));
    };
    let said = lasts(lang, duration);
    // Choices of equal length can only be told apart by whom they cover.
    if signed
        .lengths
        .iter()
        .filter(|other| other.lasts == one.lasts)
        .take(2)
        .count()
        > 1
        && let Some(workers) = workers(lang, one)
    {
        return Some(w::approval::parts(lang, said.fill(), workers.fill()));
    }
    Some(said)
}

fn workers(lang: Language, choice: &Choice) -> Option<Sentence> {
    choice.workers.map(|workers| {
        render(
            lang,
            if workers {
                w::signed::covers_workers
            } else {
                w::signed::covers_fonso
            },
        )
    })
}

fn covers(lang: Language, use_: &Use) -> Sentence {
    render(
        lang,
        if use_.workers {
            w::signed::covers_workers
        } else {
            match use_.asks.part {
                AskerPart::Itself if use_.asks.fonso.is_some() => w::signed::covers_fonso,
                AskerPart::Itself | AskerPart::Other(_) => w::signed::covers_what_asked,
                AskerPart::Worker => w::signed::covers_worker,
            }
        },
    )
}

fn reach(
    choice: &Choice,
    facts: Option<&Facts>,
    home: Option<&str>,
    signed: &Signed,
    app: &App<'_>,
) -> Option<Sentence> {
    let lang = crate::language(app.language);
    if matches!(facts, Some(Facts::Settings(_))) {
        return None;
    }
    let who = match &choice.reach {
        Reach::ListedComputers | Reach::EachPart => return None,
        Reach::ThisComputer => home_name(home, None),
        Reach::OnlyVault { vault } => {
            if signed.vault.as_ref().is_none_or(|place| place.id.is_none()) {
                home_name(home, None)
            } else if let Some(known) = resolve_vault(vault, signed, app) {
                home_name(Some(&known), Some(vault))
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
                        | Facts::VaultAccess(_)
                        | Facts::RecoveryTransfer(_),
                    )
                    | None => None,
                };
                let short: String = vault
                    .split_once(':')
                    .map_or(vault.as_str(), |(_, raw)| raw)
                    .chars()
                    .take(8)
                    .collect();
                marked_computer(called, &short, Some(vault))
                    .unwrap_or_else(|| home_name(Some(&short), Some(vault)))
            }
        }
    };
    Some(w::signed::reach_only(lang, who))
}

fn resolve_vault(id: &str, signed: &Signed, app: &App<'_>) -> Option<String> {
    signed
        .vault
        .as_ref()
        .filter(|vault| vault.id.as_deref() == Some(id))
        .and_then(|vault| vault.name.clone())
        .or_else(|| (app.computer)(id))
}

fn lasts_long(lang: Language, yes: &Yes, use_: &SecretUse, device: Device) -> Option<Heading> {
    if yes.choice.lasts != Some(Lasts::UntilRevoked) {
        return None;
    }
    let mut chosen = use_
        .requests
        .iter()
        .filter(|one| one.id.as_ref().is_some_and(|id| yes.things.contains(id)))
        .filter_map(|one| one.says.as_ref());
    let first = chosen.next()?;
    let who = asker(&first.asks, None);
    let secret = match (&first.wants, chosen.next()) {
        (Wants::Secret { name, .. }, None) => quoted(lang, Some(name)),
        _ => None,
    };
    let line = if let Some(secret) = secret {
        w::signed::far_text(lang, who.kind, device.into(), who.fonso, who.home, secret)
    } else {
        w::signed::far_text_many(lang, who.kind, device.into(), who.fonso, who.home)
    };
    Some(Heading::new(w::signed::far_title(lang), Some(line)))
}

fn yes(lang: Language, yes: &Yes, signed: &Signed, check: CheckBy) -> Sentence {
    if yes.is_armed {
        return w::approval::offer_armed(lang);
    }
    if yes.choice.lasts == Some(Lasts::UntilRevoked) {
        return w::signed::act_allow_revoked(lang);
    }
    let (on, all) = (yes.things.len(), signed.things.len());
    let action = if matches!(signed.facts.as_deref(), Some(Facts::Settings(_))) {
        if signed.no_does == NoDoes::LeavesTheFile {
            w::Action::UseNew
        } else {
            w::Action::Approve
        }
    } else if all > 1 && on < all {
        w::Action::AllowSome
    } else if all == 2 {
        w::Action::AllowBoth
    } else if all > 2 {
        w::Action::AllowAll
    } else if yes.choice.lasts == Some(Lasts::Once) {
        w::Action::AllowOnce
    } else {
        w::Action::Allow
    };
    let check_by = match check {
        CheckBy::Icon => w::CheckBy::Icon,
        CheckBy::Fingerprint => w::CheckBy::Fingerprint,
        CheckBy::Face => w::CheckBy::Face,
        CheckBy::ScreenLock => w::CheckBy::ScreenLock,
        CheckBy::FaceId => w::CheckBy::FaceId,
        CheckBy::TouchId => w::CheckBy::TouchId,
        CheckBy::WindowsHello => w::CheckBy::WindowsHello,
        CheckBy::Password => w::CheckBy::Password,
        CheckBy::ThenVerify => w::CheckBy::ThenVerify,
    };
    w::signed::confirm_action(lang, action, check_by, on as u64, all as u64)
}

fn permission_words(
    lang: Language,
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
        rows: permission
            .rows
            .iter()
            .map(|one| row(lang, one, device))
            .collect(),
        computers: if counts {
            on(lang, &permission.computers, true)
        } else {
            None
        },
        lasts: match permission.records.as_slice() {
            [record] if !has_length => Some(lasts(
                lang,
                record
                    .ends_at_ms
                    .map_or(Lasts::UntilRevoked, |ends_at_ms| Lasts::Until {
                        ends_at_ms,
                    }),
            )),
            _ => None,
        },
        replaces: replaces(lang, permission),
    }
}

pub(crate) fn replaces(lang: Language, permission: &Permission) -> Option<Sentence> {
    (!permission.replaces.is_empty())
        .then(|| w::signed::permission_replaces(lang, permission.replaces.len() as u64))
}

pub(crate) fn on(lang: Language, computers: &[Computer], are_all: bool) -> Option<Sentence> {
    listed(lang, computers, are_all).map(|names| w::signed::perm_sheet_on(lang, names))
}

/// The computers as a list inside a sentence, with the marks that tell them apart.
pub(crate) fn listed(lang: Language, computers: &[Computer], are_all: bool) -> Option<Filling> {
    let mut names: Vec<_> = computers
        .iter()
        .map(|one| {
            let another = || sentences::text(&w::signed::another_computer(lang));
            let unnamed = || Filling::unnamed(&another(), &another());
            let id = Some(one.machine_id.as_str());
            if one.needs_id {
                marked_computer(one.name.as_deref(), &one.short_id, id)
                    .or_else(|| marked_computer(Some(&another()), &one.short_id, id))
                    .unwrap_or_else(unnamed)
            } else {
                name(one.name.as_deref(), Of::Computer, id).unwrap_or_else(unnamed)
            }
        })
        .collect();
    let more = if are_all || names.len() <= 3 {
        0
    } else {
        let more = names.len() - 2;
        names.truncate(2);
        more as u64
    };
    Filling::named_list(lang, names, more)
}

fn row(lang: Language, row: &Row, device: Device) -> PermissionRow {
    let secret_id_is_name =
        row.subject.kind == SubjectKind::Secret && row.subject.name.name.is_none();
    PermissionRow {
        holder: holder(lang, &row.holder, device),
        subject: render(
            lang,
            match row.subject.kind {
                SubjectKind::Bot => w::signed::subject_bot,
                SubjectKind::Connection => w::signed::subject_connection,
                SubjectKind::Package => w::signed::subject_package,
                SubjectKind::Ability => w::signed::subject_ability,
                SubjectKind::Credential => w::signed::subject_credential,
                SubjectKind::Secret => w::signed::subject_secret,
            },
        ),
        unnamed: (!secret_id_is_name
            && row
                .subject
                .name
                .name
                .as_deref()
                .is_none_or(|name| name.trim().is_empty()))
        .then(|| w::signed::unnamed_thing(lang, device.into())),
        resource: row.resource.as_ref().map(|one| {
            render(
                lang,
                match one.kind {
                    ResourceKind::Repository => w::signed::resource_repository,
                    ResourceKind::Account => w::signed::resource_account,
                    ResourceKind::MailDomain => w::signed::resource_mail_domain,
                    ResourceKind::Host => w::signed::resource_host,
                    ResourceKind::Folder => w::signed::resource_folder,
                    ResourceKind::Target => w::signed::resource_target,
                    ResourceKind::Email => w::signed::resource_email,
                    ResourceKind::Website => w::signed::resource_website,
                },
            )
        }),
        effects: row
            .abilities
            .iter()
            .map(|ability| {
                render(
                    lang,
                    match ability.effect {
                        Effect::Read => w::signed::effect_read,
                        Effect::Change => w::signed::effect_change,
                        Effect::Send => w::signed::effect_send,
                    },
                )
            })
            .collect(),
        abilities: row
            .abilities
            .iter()
            .map(|ability| card_words::action(lang, &ability.id, &ability.label))
            .collect(),
        methods: methods(lang, &row.methods),
        destination: row
            .subject
            .destination
            .as_ref()
            .map(|value| destination(lang, value)),
        signs_in: row.signs_in.then(|| w::signed::login_pressed(lang)),
    }
}

fn holder(lang: Language, holder: &Holder, device: Device) -> Sentence {
    let named = |key: fn(Language, Filling) -> Sentence, one: &Named| {
        quoted(lang, one.name.as_deref()).map_or_else(
            || w::signed::unnamed_thing(lang, device.into()),
            |name| key(lang, name),
        )
    };
    match holder {
        Holder::Fonso { name, workers } => {
            let workers = match workers {
                Some(true) => w::signed::HolderFonsoWorkers::WithWorkers,
                Some(false) => w::signed::HolderFonsoWorkers::Only,
                None => w::signed::HolderFonsoWorkers::Other,
            };
            w::signed::holder_fonso(
                lang,
                device.into(),
                named_fonso(name).unwrap_or_else(unnamed),
                workers,
            )
        }
        Holder::Project(project) => named(w::signed::holder_project, project),
        Holder::Package(package) => named(w::signed::holder_package, package),
        Holder::Computer => w::signed::holder_computer(lang),
        Holder::Automation(flow) => quoted(lang, Some(&flow.flow_id)).map_or_else(
            || w::signed::unnamed_thing(lang, device.into()),
            |name| w::signed::holder_automation(lang, name, version(flow.version)),
        ),
    }
}

fn methods(lang: Language, methods: &[String]) -> Option<Sentence> {
    super::outside::methods(lang, methods.iter().map(String::as_str))
}

fn version(version: i64) -> Filling {
    match u64::try_from(version) {
        Ok(number) => Filling::count(number),
        Err(_) => name(Some(&version.to_string()), Of::Address, None).unwrap_or_else(unnamed),
    }
}

fn install_words(
    install: &Install,
    home: Option<&str>,
    signed: &Signed,
    app: &App<'_>,
) -> InstallWords {
    let lang = crate::language(app.language);
    let runs_on = match &install.runs_on {
        RunsOn::ThisComputer => Some(home_name(home, None)),
        RunsOn::OtherComputer => None,
        RunsOn::NotKnown => install.automation.computer.as_ref().and_then(called),
        RunsOn::Member(id) => name(
            resolve_vault(id, signed, app).as_deref(),
            Of::Computer,
            Some(id),
        ),
    };
    let says = signed.says_itself.as_ref();
    InstallWords {
        runs_on: runs_on.map_or_else(
            || w::signed::install_runs_elsewhere(lang),
            |name| w::signed::install_runs_on(lang, name),
        ),
        version: w::signed::install_version(lang, version(install.automation.version)),
        allows: (!install.permissions.is_empty() || !install.requests.is_empty())
            .then(|| w::approval::install_you_allow(lang)),
        requests: install
            .requests
            .iter()
            .map(|value| install_request(lang, value))
            .collect(),
        says_itself: says.map(|_| w::signed::install_says_itself(lang)),
        source: says
            .and_then(|said| said.source.as_ref())
            .map(|one| source(lang, one)),
        trial: says
            .filter(|said| said.dry_run.is_some())
            .map(|_| w::approval::approval_trial(lang)),
        comparison: says
            .and_then(|said| said.comparison.as_ref())
            .map(|one| compared(lang, one, None)),
        capabilities: says
            .filter(|said| !said.capabilities.is_empty())
            .map(|_| w::approval::capabilities_title(lang)),
    }
}

fn install_request(lang: Language, request: &InstallRequest) -> InstallRequestWords {
    InstallRequestWords {
        subject: render(
            lang,
            match request.wants {
                InstallWants::Secret { .. } => w::signed::subject_secret,
                InstallWants::SavedKey { .. } => w::signed::subject_credential,
                InstallWants::Connection { .. } => w::signed::subject_connection,
            },
        ),
        destination: destination(lang, &request.goes_to),
        methods: methods(lang, &request.methods),
        lasts: lasts(lang, request.lasts),
    }
}

fn access_name(who: &Who) -> &str {
    match who {
        Who::Plugin(name) | Who::Module(name) => name,
    }
}

pub(crate) fn access_title(lang: Language, who: &Who, new_plugin: bool) -> Sentence {
    if new_plugin {
        return w::signed::access_add(lang, marked(lang, Some(access_name(who))));
    }
    match who {
        Who::Plugin(name) => w::signed::access_give(lang, marked(lang, Some(name))),
        Who::Module(name) => match settings::module(name) {
            w::Module::OtherService => {
                w::signed::access_give_unknown(lang, marked(lang, Some(name)))
            }
            module => w::signed::access_give_part(lang, module),
        },
    }
}

fn vault_words(lang: Language, access: &VaultAccess) -> VaultWords {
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
        grants: grants.iter().map(|value| grant(lang, value)).collect(),
        asked_name: quoted(lang, asked_name).map(|name| w::signed::access_asked_name(lang, name)),
        lasts: w::signed::lasts_revoked(lang),
    }
}

fn grant(lang: Language, grant: &VaultGrant) -> Sentence {
    let (key, name): (fn(Language, Filling) -> Sentence, &str) = match (&grant.entries, grant.right)
    {
        (VaultEntries::One(name), VaultRight::Read) => (w::signed::access_read_one, name),
        (VaultEntries::One(name), VaultRight::List) => (w::signed::access_list_one, name),
        (VaultEntries::Category(name), VaultRight::Read) => (w::signed::access_read_all, name),
        (VaultEntries::Category(name), VaultRight::List) => (w::signed::access_list_all, name),
    };
    key(lang, marked(lang, Some(name)))
}

fn no_yes(
    lang: Language,
    no: &NoYes,
    signed: &Signed,
    home: Option<&str>,
    device: Device,
) -> Sentence {
    let vault = signed
        .vault
        .as_ref()
        .map_or((None, None), |one| (one.name.as_deref(), one.id.as_deref()));
    match no {
        NoYes::OnlyNo => signed.only_no.first().map_or_else(
            || w::signed::no_unreadable(lang),
            |why| only_no(lang, *why, device),
        ),
        NoYes::WordsNotReadable => w::signed::no_words_unreadable(lang),
        NoYes::NoComputerName => w::approval::only_no_computer(lang, device.into()),
        NoYes::VaultRefused(code_) => {
            w::signed::nothing_allowed(lang, code(lang, code_, vault, device).fill())
        }
        NoYes::RequestOver => w::signed::no_request_over(lang),
        NoYes::ComputerTooOld => w::approval::no_too_old(lang, home_name(home, None)),
        NoYes::NotReadYet => w::approval::no_not_read_yet(lang, home_name(home, None)),
        NoYes::NotHere(why) => not_here(lang, why, home, vault, device),
        NoYes::NothingOn(why) => render(
            lang,
            match why {
                NothingOn::NoneOn => w::signed::on_none,
                NothingOn::NoLengthInCommon => w::signed::on_no_length,
                NothingOn::NotUsable => w::signed::on_not_usable,
            },
        ),
    }
}

pub(crate) fn not_here(
    lang: Language,
    why: &NotHere,
    home: Option<&str>,
    vault: VaultName<'_>,
    device: Device,
) -> Sentence {
    let (name, id) = vault;
    match why {
        NotHere::Preparing => w::signed::here_preparing(lang, device.into(), home_name(home, None)),
        NotHere::NoScreenLock => w::signed::here_no_lock(lang, device.into()),
        NotHere::NoFinger => w::signed::here_no_finger(lang, device.into()),
        NotHere::NoSensor => w::signed::here_no_sensor(lang, device.into()),
        NotHere::NotAccepted => {
            w::signed::here_not_accepted(lang, device.into(), home_name(home, None))
        }
        NotHere::NotAcceptedAtTheVault => {
            w::signed::here_not_accepted(lang, device.into(), home_name(name, id))
        }
        NotHere::VaultTakesNoPhones => {
            w::signed::here_no_phones(lang, home_name(name.or(home), id))
        }
        NotHere::VaultRefusesThisPhone => w::signed::here_refused(lang, device.into()),
        NotHere::VaultWantsAWord { .. } => {
            w::signed::here_confirm(lang, device.into(), home_name(name.or(home), id))
        }
        NotHere::VaultIsElsewhere => w::signed::here_elsewhere(lang, device.into()),
        NotHere::VaultIsAway => w::signed::here_away(lang, home_name(name, id)),
    }
}

/// Whether it's the request itself that is wrong. Then another device or a newer app can't allow it either.
fn no_device_can_allow(why: &OnlyNo) -> bool {
    matches!(why, OnlyNo::Contradiction(_) | OnlyNo::NoFonso)
}

pub(crate) fn only_no(lang: Language, why: OnlyNo, device: Device) -> Sentence {
    match why {
        OnlyNo::Unreadable(_) | OnlyNo::Choices => w::signed::no_unreadable(lang),
        OnlyNo::Contradiction(_) => w::signed::no_contradicts(lang),
        OnlyNo::HiddenCharacters => w::approval::only_hidden(lang, device.into()),
        OnlyNo::HiddenValue => w::signed::no_hidden_value(lang, device.into()),
        OnlyNo::UnknownWord(_) | OnlyNo::NewerVersion => w::signed::no_newer(lang),
        OnlyNo::MoreThanShown => w::signed::no_more_than_shown(lang),
        OnlyNo::NeedsMore => w::signed::no_needs_more(lang),
        OnlyNo::TooManyThings(number_) => w::signed::no_too_many(lang, number_ as u64),
        OnlyNo::OtherComputer => w::signed::no_other_computer(lang),
        OnlyNo::OtherVault => w::signed::no_other_vault(lang),
        OnlyNo::NoFonso => w::signed::no_fonso(lang),
    }
}

pub(crate) fn line(
    lang: Language,
    line: &SignedLine,
    home: Option<&str>,
    vault: VaultName<'_>,
    device: Device,
) -> Sentence {
    match line {
        SignedLine::ChangedMeanwhile => w::signed::signed_changed(lang),
        SignedLine::WrongSignature => w::signed::signed_wrong(lang),
        SignedLine::CannotBeWritten => w::signed::signed_cannot(lang, device.into()),
        SignedLine::Time(timing) => super::outside::time(lang, timing.state, device),
        SignedLine::NotVerified => w::signed::signed_not_verified(lang),
        SignedLine::TapNotSetUp => w::signed::signed_tap_not_set_up(lang, home_name(home, None)),
        SignedLine::VaultNotAllowed { granted, .. } => render(
            lang,
            if granted.is_empty() {
                w::signed::signed_vault_refused
            } else {
                w::signed::signed_vault_not_all
            },
        ),
        SignedLine::VaultRefused(code_) => {
            w::signed::nothing_allowed(lang, code(lang, code_, vault, device).fill())
        }
        SignedLine::VaultNotReached => w::signed::signed_vault_away(lang),
    }
}

fn code(lang: Language, code: &VaultCode, vault: VaultName<'_>, device: Device) -> Sentence {
    match code {
        VaultCode::ApprovalInvalid => w::signed::code_invalid(lang),
        VaultCode::PhoneNotRegistered => w::signed::code_no_keys(lang, device.into()),
        VaultCode::PhoneNotAttested => w::signed::code_not_genuine(lang),
        VaultCode::PhoneKeyConflict => w::signed::code_other_keys(lang, device.into()),
        VaultCode::ApprovalKeyUnproven => w::signed::code_key_unproven(lang, device.into()),
        VaultCode::PairingUnavailable => w::signed::code_no_pairing(lang, device.into()),
        VaultCode::StoreError => w::signed::code_store(lang),
        VaultCode::NotFound => w::signed::code_not_found(lang, device.into()),
        VaultCode::PhoneAccessOff => w::signed::here_no_phones(lang, home_name(vault.0, vault.1)),
        VaultCode::SyncNotReady => {
            w::signed::code_sync_not_ready(lang, home_name(vault.0, vault.1))
        }
        VaultCode::LocalProgramsDisabled => {
            w::signed::code_no_programs(lang, home_name(vault.0, vault.1))
        }
        VaultCode::HomeElsewhere => w::signed::code_home_elsewhere(lang),
        VaultCode::SetupIncomplete => w::signed::code_setup(lang),
        VaultCode::RemoteSetupIncomplete => w::signed::code_remote_setup(lang),
        VaultCode::AlreadyDecided => w::signed::code_decided(lang),
        VaultCode::Expired => w::signed::code_expired(lang),
        VaultCode::StatementChanged | VaultCode::PrincipalNotEnrolled => {
            w::signed::code_changed(lang)
        }
        VaultCode::EnrollmentNameInUse | VaultCode::EnrollmentNameHasGrants => {
            w::signed::code_name_used(lang)
        }
        VaultCode::GrantConflict => w::signed::code_grant_conflict(lang),
        VaultCode::CredentialReplaced => w::signed::code_replaced(lang),
        VaultCode::GrantRevocationsPending => w::signed::code_revoking(lang),
        VaultCode::LimitExceeded => w::signed::code_too_large(lang),
        VaultCode::InvalidParams | VaultCode::UnknownMethod => w::signed::code_not_understood(lang),
        VaultCode::Other(_) => w::signed::code_other(lang),
    }
}

/// The system's prompt for a signature. The title says what is allowed and the line says who
/// gets it, how long, and where, in that order so a prompt cut from the end loses the place first.
/// A recovery transfer or program request has no prompt if the complete warning cannot be rendered.
/// On `None`, end the signing without a signature and do not open a system prompt.
/// The title of a rendered prompt is never `CheckTitle::Card`.
pub fn sign(words: &SignWords, app: &App<'_>) -> Option<CheckWords> {
    let lang = crate::language(app.language);
    let computer_name = Some(computer_of(&words.place));
    let facts = words.facts.as_deref();
    let title = match facts {
        Some(Facts::SecretUse(use_)) if use_.requests.iter().any(is_program) => {
            // Use the same verified requester and paired computer as the page.
            // A generic saved-key prompt could repeat an unverified requester label.
            let (heading, _) = program_request(lang, use_, &words.place, app.device)?;
            let [request] = use_.requests.as_slice() else {
                return None;
            };
            let vault = &request.says.as_ref()?.vault.id;
            if words.choice.lasts != Some(Lasts::Once)
                || !matches!(&words.choice.reach, Reach::OnlyVault { vault: id } if id == vault)
            {
                return None;
            }
            let place = w::approval::check_on(lang, home_name(computer_name, None));
            return Some(CheckWords {
                title: CheckTitle::App(heading.title),
                line: w::approval::parts(lang, lasts(lang, Lasts::Once).fill(), place.fill()),
            });
        }
        Some(Facts::Settings(_)) => w::signed::sign_settings_title(lang),
        Some(
            facts @ (Facts::Permission(_)
            | Facts::Permissions(_)
            | Facts::Install(_)
            | Facts::SecretUse(_)
            | Facts::VaultAccess(_)),
        ) => {
            // Settings have a title of their own above, so what a no does isn't asked here.
            question(lang, facts, NoDoes::NotSaid, computer_name, app.device).title
        }
        Some(Facts::RecoveryTransfer(transfer)) => {
            return transfer::prompt(lang, transfer.names.as_ref()?);
        }
        None => w::approval::check_title(lang),
    };
    let duration = words
        .choice
        .lasts
        .map(|value| lasts(lang, value))
        .or_else(|| {
            facts
                .is_some_and(|facts| matches!(facts, Facts::VaultAccess(_)))
                .then(|| lasts(lang, Lasts::UntilRevoked))
        });
    let segments: Vec<Filling> = [
        facts.and_then(|facts| who_gets_it(lang, facts, computer_name, app.device)),
        duration.map(|sentence| sentence.fill()),
        Some(sign_where(words, app)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut segments = segments.into_iter();
    let line = match segments.next() {
        Some(first) => segments.fold(w::approval::name_alone(lang, first), |left, right| {
            w::approval::parts(lang, left.fill(), right)
        }),
        None => w::signed::check_everywhere(lang),
    };
    Some(CheckWords {
        title: CheckTitle::App(title),
        line,
    })
}

/// Who gets what is signed, when the title doesn't say it. [`SignWords::who`] is not used: it's who
/// asks, and a Fonso can ask for a permission that another one gets.
fn who_gets_it(
    lang: Language,
    facts: &Facts,
    computer_name: Option<&str>,
    device: Device,
) -> Option<Filling> {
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
                .map(|one| holder(lang, &one.holder, device).fill())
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
                .map(|one| {
                    let who = asker(&one.asks, computer_name);
                    w::signed::requester_label(lang, who.kind, device.into(), who.fonso, who.home)
                        .fill()
                })
                .collect(),
        ),
        // These titles name the automation or the plugin that gets it, and a settings change has nobody.
        Facts::Install(_)
        | Facts::VaultAccess(_)
        | Facts::Settings(_)
        | Facts::RecoveryTransfer(_) => None,
    }
}

fn sign_where(words: &SignWords, app: &App<'_>) -> Filling {
    let lang = crate::language(app.language);
    let on = |who| w::approval::check_on(lang, who).fill();
    match &words.choice.reach {
        Reach::ThisComputer => on(home_name(Some(computer_of(&words.place)), None)),
        Reach::OnlyVault { vault } => {
            let known = words
                .vault
                .as_ref()
                .filter(|place| place.id.as_deref() == Some(vault.as_str()))
                .and_then(|place| place.name.as_deref())
                .map(str::to_owned)
                .or_else(|| (app.computer)(vault));
            match known {
                Some(known) => on(home_name(Some(&known), Some(vault))),
                None => {
                    let short: String = vault
                        .split_once(':')
                        .map_or(vault.as_str(), |(_, raw)| raw)
                        .chars()
                        .take(8)
                        .collect();
                    on(home_name(Some(&short), Some(vault)))
                }
            }
        }
        Reach::ListedComputers | Reach::EachPart => match &words.place {
            Place::On(name_) => on(home_name(Some(name_), None)),
            Place::EveryComputer { .. } => w::signed::check_everywhere(lang).fill(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_version_is_plain_and_nonnegative_is_number() {
        assert_eq!(version(4).pieces(), [Piece::Count(4)]);
        let negative = version(-12);
        assert!(
            matches!(negative.pieces(), [Piece::Name { text, of: Of::Address, .. }] if text == "-12")
        );
        assert_eq!(
            sentences::text(&w::signed::install_version(Language::English, negative)),
            "Version -12"
        );
    }
}
