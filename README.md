# Rules that the Alfonso apps share

[Alfonso](https://cortexkit.io) is the app for your Fonsos, the long-lived AI partners that run on your own computers. There is one for computers, one for [iPhone](https://github.com/cortexkit/alfonso-ios) and one for [Android](https://github.com/cortexkit/alfonso-android). What a computer's answer means, what a yes allows and what may be sent twice has to be the same in all of them. Those rules are here, in Rust. Each app only draws.

> [!NOTE]
> These crates are made for the Alfonso apps. They aren't on crates.io, and a type can change with any commit. An app names one commit and moves on when it wants.

## The crates

| Crate | What it decides | Who uses it |
|---|---|---|
| [`phone-signed`](crates/phone-signed) | Approvals that a phone answers with a signature: what they say as facts, whether they can be allowed, the exact bytes to sign, and the answer | iPhone, Android |
| [`approval-marks`](crates/approval-marks) | Which Unicode characters in a command or path need a visible code or can combine with another character | `phone-approval` |
| [`phone-approval`](crates/phone-approval) | The page of one approval: what it shows, what can be tapped, when a yes counts, and what goes to the computer. Also the one line that a list shows about it | Android; iPhone next |
| [`approval-words`](crates/approval-words) | The sentences for all of that: on the page of an approval, in the system's prompt and in a list. It decides nothing | iPhone first |
| [`signed-answers`](crates/signed-answers) | A signed yes on its way: it's kept before it leaves, goes out again with the same bytes as long as nobody knows its end, and the card hears of it only after the vault has granted it. Signed permission records go the same way | Android; the iPhone next |
| [`service-answers`](crates/service-answers) | What the answers of several services have in common: JSON kept byte for byte, how a request stands, what a vault says to a signed yes, and a path that can be shown | `phone-approval`, `signed-answers` |
| [`phone-signed-fakes`](crates/phone-signed-fakes) | Only for tests: a computer that prepares permissions and takes the signed ones, and the recorded cards | the tests of the apps |
| [`phone-approval-fakes`](crates/phone-approval-fakes) | Only for tests: a pretend phone with a clock, invented cards, and the recorded answers for an approval page | the tests of the apps |
| [`chat-outbox`](crates/chat-outbox) | Messages to a Fonso and posts in a room that have to arrive, and only once: what is stored, what is sent when, what is shown, and what a person can still do with a message | computers, Android; the iPhone next |
| [`upload-pieces`](crates/upload-pieces) | How large the next piece is, how much is already there, when to try again, and what the computer says about uploaded files and photos | `chat-files`, the apps |
| [`chat-files`](crates/chat-files) | Files that go with messages and photos that go with answers: what to store, what to send next, and what has arrived | Android; the iPhone next |
| [`chat-files-fakes`](crates/chat-files-fakes) | Only for tests: computers that take messages, their files, and photos for answers | the tests of the apps |
| [`chat-own`](crates/chat-own) | Which of the person's messages in an open chat to report to the outbox, read by id, take back, or hide | Android, iPhone |
| [`outbox-words`](crates/outbox-words) | The words for messages and posts that wait or have stopped, and for the actions the outbox offers | iPhone, Android, computers |
| [`phone-restore`](crates/phone-restore) | Reads or watches one open computer's restore and keeps its checklist ticks with the right run | Connected Devices on iPhone and Android |
| [`automation-review`](crates/automation-review) | Reads the review and reminders for one restored computer, and follows a person's choice until its outcome is known | Automations on iPhone and Android |
| [`automations-page`](crates/automations-page) | What stands where on the page with everything that Fonsos have set up to run by itself: what needs the person, what runs, the page of one kind, a search, and when the page changes next. With its words in six languages. It reads nothing | iPhone, Android |
| [`restore-words`](crates/restore-words) | The words for those restore views in six languages; it decides nothing and sends nothing | Connected Devices and Automations on iPhone and Android |
| [`remove-computer`](crates/remove-computer) | How a phone removes a lost, sold or given away computer from the person’s account: what to ask, sign and send next, the page in six languages, and the list of keys and passwords that it had. The signature and its check stay with the app | The account’s push service (`removals-other`) on iPhone and Android |
| [`mail-page`](crates/mail-page) | The Mail page of a Fonso: which addresses it has, whose mail counts, which computer is asked, and what became of a change whose answer was lost. With its words. The connection, the check of the person and the storage stay with the app | iPhone, Android |
| [`add-computer-page`](crates/add-computer-page) | The page on which a person adds a new computer by the code that it shows: which page stands there, when a yes counts, what the app does next, also after a restart, and the card about it on the other devices. With its words in six languages. The exchange, the signatures and the check stay with the app | iPhone, Android, computers |
| [`all-computers`](crates/all-computers) | The parts of CortexKit on all of a person’s computers: what each computer says about itself, which versions lag behind, which parts need attention and why, what an update brings, with the notes of each version, whether it can be started from here, and how several computers are updated one after the other with one confirmation. With its words in six languages. It reads and sends nothing itself | computers, iPhone, Android |
| [`bot-links`](crates/bot-links) | A Fonso’s own bots on GitHub, Slack, Discord and Telegram: what stands on the page “Bot links”, how a bot is connected step by step, who can write to the Fonso, what a press sends, and what became of it when no answer came. With its words in six languages. The connection, the check of the person, the form for the tokens and the setup on GitHub stay with the app | computers, iPhone, Android |
| [`country-names`](crates/country-names) | The names of countries in six languages, by their two letters, for an app whose system has none to ask. They are from Unicode's CLDR | computers |
| [`computer-devices`](crates/computer-devices) | The devices of one computer: reading them, renaming, pairing and unpairing one at a time, and which answer still counts after a reconnect | iPhone, Android |
| [`devices-page`](crates/devices-page) | The rows, questions and results of that page in six languages. It decides nothing | iPhone, Android |
| [`presence-results`](crates/presence-results) | Whether a computer accepted a signed answer to “Verify it’s you”, and what to say if it didn’t | iPhone, Android |
| [`approval-standing`](crates/approval-standing) | Whether a computer counts approvals from this phone, so that a page can say it before the person answers: when to ask, which answer counts, and "Ask again". Its sentences are in `approval-words` | iPhone, Android |
| [`review-news`](crates/review-news) | Whether a Fonso answered the person’s notes on a question’s document, or replaced it, since this device showed it last, and the line that says so | iPhone and Android |
| [`permission-words`](crates/permission-words) | The words for permissions, the history of answers, and folder approvals | iPhone, Android, computers |
| [`settings-words`](crates/settings-words) | What the settings of CortexKit are called, with their choices, the headings of a page and what a safety level means for them, in six languages. It answers only for exactly the published English | iPhone, Android, computers |
| [`phone-catalog`](crates/phone-catalog) | The Catalog of plugins, personas, skills and automations: the list, its search and filters, the page of a package, and the switch for automatic updates | Android; the iPhone and computers next |
| [`phone-install`](crates/phone-install) | What a package may do, before a person installs, updates or approves it, and what became of the request | Android; the iPhone and computers next |
| [`phone-project`](crates/phone-project) | The page of a project on one computer: its folders, Fonsos, kind and memory pack, and changing the last two | Android; the iPhone and computers next |
| [`project-move`](crates/project-move) | Moving a project into another workspace from its page: the row, the list of workspaces, what the move does before the person presses, when a press counts, and what became of it when no answer came. With its words in six languages. The connection and the check of the person stay with the app | iPhone, Android, computers |
| [`new-fonso`](crates/new-fonso) | Where a new Fonso works: the rows in which a person picks a workspace and a project or makes new ones, their order, the search and the words, in six languages. It makes nothing itself | iPhone, Android, computers |
| [`package-words`](crates/package-words) | The words for these three, in six languages. It decides nothing | iPhone, Android, computers |
| [`alfonso-chat`](crates/alfonso-chat) | The state of an open chat: what is held, how a screen follows it, and how the words appear. It also gives apps the rows and facts below. | computers, Android |
| [`alfonso-chat-rows`](crates/chat-rows) | The rows a chat has and the words they show, from its messages and calls | `alfonso-chat` |
| [`alfonso-chat-facts`](crates/chat-facts) | What a chat's records say: messages, calls, activity, limits and time | `alfonso-chat`, `alfonso-chat-rows` |
| [`chat-words`](crates/chat-words) | The app’s own words in a chat: dates and times, waits, steps, folded work and the list | `alfonso-chat` and the chat rule crates |
| [`phone-worker`](crates/phone-worker) | Pausing, resuming and stopping a Fonso's worker: what can be pressed, what a stop would lose, and which answers still count | Android; the iPhone next |
| [`phone-merge`](crates/phone-merge) | One list out of what several computers say: where each Fonso is, what waits and which computer gets the answer, which computer serves a room, and the order of the dock | Android; the iPhone next |
| [`phone-permissions`](crates/phone-permissions) | What Fonsos and programs may do without asking, on all computers of a person, and how that ends: the rows, the question before a revoke, what became of it, and what has to be signed | Android; the iPhone next |
| [`key-edit`](crates/key-edit) | Editing the websites or replacing the value of one saved key, with the same rules and words on both phones | iPhone and Android |
| [`phone-history`](crates/phone-history) | Who allowed what, when, and from where: the answers of all computers in one list, and deleting them | Android; the iPhone next |
| [`phone-folders`](crates/phone-folders) | Which folders of a computer Fonsos may work in, and approving one | Android; the iPhone next |
| [`model-change`](crates/model-change) | What a model change costs, when the person can apply it, and the words for the sheet and the waiting row | iPhone, Android, computers |
| [`tick-list`](crates/tick-list) | What a tap does in a list of things to tick, also where a thing lies inside another, as a mailbox in its account | `phone-approval`; the iPhone for its page of abilities |
| [`link-words`](crates/link-words) | Whether a link's words name a site other than the web page its address leads to, so the app asks first | iPhone, Android, computers |
| [`speech-hints`](crates/speech-hints) | For one recording, puts supplied spellings found in the visible question first and adds only recognized public product names | the apps |
| [`cause-words`](crates/cause-words) | What went wrong in a part of CortexKit, said in the person's language, from the facts that the part has sent | the apps and the command line |
| [`card-words`](crates/card-words) | All the texts an approval card, a notice or a permission carries in the person's language, or none. Also the folders that a person can choose on a card about a file | any Alfonso app that draws approval cards, notices or permissions |
| [`sentences`](crates/sentences) | What every sentence is made of: its pieces, the six languages and how each counts, and the door through which names and quotes from outside come in | everything here that makes sentences |
| [`sentences-build`](crates/sentences-build) | Checks files with words in several languages and writes them as a table. Only a build needs it, and nothing of it is in an app | `cause-words`, and an app with words of its own |
| [`cause-check`](crates/cause-check) | Checks a release's cause list and compares the English made from the facts of a card or a notice with the English that came | the release of an app |

[Words in every language](docs/words.md) is for whoever writes a sentence or translates one.

More follow, each when a second app takes it.

## What holds for every crate here

- **No connection, clock, file, thread or storage.** The time, the randomness and what a computer said come in; what is true and what is to be sent comes out. So every rule can be tried in a test.
- **What isn't understood allows nothing.** A card with something unknown or hidden in it can only be declined, and the crate says why.
- **No crate can end the app.** A panic ends the whole app on a phone, so `unwrap`, `expect`, `panic!` and an index that nobody has checked are errors outside of tests.
- **Nobody but the app speaks in a sentence of the app.** Names and quotes from outside are pieces of their own, on one line and without anything invisible.
- **The recorded answers of the services are the contract.** They lie in `fixtures/` of the crate that reads them, unchanged, with the place that they're from. Everything in them is invented.

## Use one

```toml
phone-signed = { git = "https://github.com/cortexkit/alfonso-rules.git", rev = "<commit>" }
```

Name one commit for all crates from here.

### Follow a restore

**Connected Devices.** Keep one `phone_restore::Restore` per open computer. Use `connection` to give it the current session and operations: `callosum.restore_read` is required, and `callosum.restore_watch` can follow the live status while the page is open. Give back the order's number with `answered`, `frame` or `watch_ended`; drive any `wake_at` deadline with the app's monotonic clock. Draw `card()` and `notice()` separately. The run and checklist can have different run ids, and history alone is not a card.

`callosum.restore_todo_set` is a separate change and needs to be offered before the app can tick. Pass the displayed `TaskKey` to `tick`, then check the key against the current card again just before dispatch. If it is gone, return `End::Stale` through `tapped` instead of sending. Only `{id, done}` goes out. Report a possible send with no answer as `End::MayHaveRun`, not `NotSent`. The machine reads back after uncertainty instead of resending. This page cannot start, stop or undo a restore.

**Automations.** Keep one `automation_review::Review` per paired computer. Give `event` the offered operations, opening, closing and reconnect events; draw `page()`. Read `flow.restore_status` on open or refresh when it is offered. A valid pending status supplies a card; it does not come from ordinary disabled rows. Details and choices take the displayed `Key`. The separate change, `flow.restore_resume`, requires both operations to be offered, a current actionable review and the app's ordinary Resume check. Give the operation number back on every `Event::Answer`. If the choice may have reached the computer, the review checks its recorded result, even after close or reconnect, and never resends the choice. Use `Row::read` for restore facts on overview rows, `Review::can_go_on` to join the app's own rows, and `restore_pending` to route held rows to review rather than ordinary Resume. The button count comes from status, not from those rows.

Keep `buttons` visible while a request is pending. Use `sending` for the busy indicator and `can_press` to enable the buttons. Immediately before sending a queued tick or review choice, check `may_dispatch` on its original handle with the order number. Do not send a retired order.

**Words.** Call `restore_words::computer`, `automations` and `automation_row` only for the corresponding facts supplied by these machines. Pass the current paired computer's display name, the app's `cause_words::Names` and the language. Draw the finished sentences as pieces, using local time for `Day` and `Moment`; keep ids and actions separate and never use a label as permission. `list_label` is only for a restore known from a held part's refusal. The chat and outbox already have their own restore wait. `restore-words` neither reads nor changes a computer.

### Draw a sentence

`approval-words` gives a `sentences::Sentence`: the app's own words, names, quotes, and values such as numbers, money and times. Draw its
pieces in order and add nothing between them, because spaces and quotation marks are in the app's words already. A name keeps its kind and
id, so a face or symbol can stand beside it. Use the sentence's language to draw numbers and times. Keep all the digits of money that matter,
even for a fraction of a cent. What a card says itself, such as its title or the label of a button, is no sentence of the app. It is drawn
separately, from the card's words or the original text in the page of `phone-approval`. How each recorded card reads as a whole is in
[`tests/pages`](crates/approval-words/tests/pages).

### Recovery-key transfers on a phone (not yet enabled)

This is a staged reader and approval flow. `CLIENT_FEATURES` does not advertise `vault-recovery-transfer`, so the path is unreachable
against a real service until the list changes. Before that change, every host must implement the durable log and dispatch rules below
and prove them end to end, including for approvals opened from notifications. Replace the synthetic service replies in the
[`vault-recovery-transfer-served-v1` fixtures](crates/phone-signed/fixtures/vault-recovery-transfer-served-v1) with the final recorded
replies before activation. The recovery-transfer release owner coordinates two separate language gates: independent second reading and
human language approval.

**Restore before opening any approval.** A host that can ever have stored an unresolved transfer must read its complete account-scoped
durable waiting log before it opens or dispatches **any** approval, even one that looks ordinary. Rebuild each `TransferAttempt` through
`TransferAttempt::new`: it holds the giving computer's route, the card ID, the statement and envelope SHA-256 digests, and the signing
pairing fingerprint, not the signed bytes. Pass the read result to `Approval::with_transfer_attempts`. A verified empty log is valid;
an unread, unavailable, malformed or conflicting log must leave the app with no controller and no way to dispatch an answer. Don't
substitute an empty set or fall back to `Approval::new`; `new` is for hosts that cannot have stored transfer data. A restored lock applies to
the route and card ID even if the card now looks ordinary. Don't deliver callbacks from before the restart; a restored attempt settles by a read.

**Keep the attempt until settlement.** For a signed transfer, get the marker from `Approval::transfer_attempt(number)` on `Action::Answer`
and write it to the account-scoped durable waiting log **before** dispatch. If the write fails, don't send. Return `Answered::NotSent`
to the issuing controller under the live number, even if the page has closed. Keep at most one marker per route and card ID. Read the
unresolved markers with `transfer_attempts()` and observe settlement with `take_settled_transfer_attempts()`, including when the page is
closed. Delete only after observing settlement, and only if every field still equals the settled marker. Serialize this durable
compare-and-delete with replacement. Before writing a replacement, finish or cancel **all** pending cleanups for that route and card ID:
two envelopes made in the same millisecond can yield identical markers, so comparing the fields alone isn't enough. An unclear result calls
for a read, not a resubmission. “Approval recorded” is not a receipt for delivery of the key.

**Authenticate the route and check dispatch.** Keep `Opening.computer` stable for the same giving computer across restarts and re-pairing;
it is the host's route identity, not a vault ID or pairing fingerprint. Authenticate the connection for each call and return its reply
only under the number of that call; never give another computer that route's identity. Send `Event::LookAgain` on reconnection even if
the signer, list and route are unchanged. Schedule `Approval::wake_at()` and hand in any due `Event::Tick` before checking dispatch. Right
before sending, check `Approval::may_leave(number)` and the original `Action::Answer` `until` separately. A fresh read can show that the
signed request has expired by the giving computer's time, regardless of the countdown on screen. This can permanently block a queued
signed Allow or unsigned Decline before `until`. Report `NotSent` only when dispatch is proven not to
have happened. Never resubmit or reopen a signing prompt automatically.

**Use the interactive approval key.** The key must be registered with the giving computer under the phone's current direct pairing;
don't use the vault key. The envelope names the direct pairing, not the approval-key fingerprint. Signal lost pairing with a blank
`Names.computer`, missing or changed `Place.this_vault`, or removal of the signer. `SIGNATURE_WAITS_FOR` does not limit a transfer prompt;
it ends at trusted expiry. The device check still expires after ten seconds. The signature starts a fresh read: for transfers, handle
the answer released on `Event::Read` as strongly verified, just as a strong-key answer released on `Event::Signed` for other cards.

**Render before offering or signing.** Draw transfer text from `approval-words`, not the original card or values extracted from `Page`,
`Glance` or `SignWords`. If the transfer text can't be rendered, don't offer Allow or open the system prompt. If a signing was requested,
return `Event::Signed` with `SignEnd::NotPossible(NoCheck::Other)`. Don't draw any name, ID or place from the typed values yourself. Decline
stays available only if offered and its label renders. Verify both the withheld button and the withheld system prompt end to end before
activation in every host. Never log `Call::params`, `Sign::bytes`, the map from `ToSign::answer`, or incoming replies; raw values can
contain the statement, signature, request body or envelope.

### Moving to 0.72.0

**The name by which an app finds Chat Bots has changed** to `chat-bots-page/v1` (`bot-links`, `CHAT_BOTS_PAGE`). The service can’t start with the one that stood here before, so no computer has it. An app that looks for the old name never shows the bots in Slack, Discord and Telegram.

**A plugin that is limited to a Fonso’s Mail page can say so** (`mail-page`). Service Connections marks Gmail in a Fonso’s list of plugins with `limited` when it can read only the mail of the assigned addresses. Its state is “on” all the same, so the row looks like full access. Put `words::only_assigned` below the name of such a plugin while it’s on: “Only the addresses on the Mail page”. A tap opens that page, if the computer offers it.

**A press that surely never left the device has a sentence of its own** (`bot-links`). Call `Change::not_sent` only when that’s certain, for example because there was no connection: “That didn’t reach the computer, so nothing has changed.” Whatever may have arrived stays `Change::lost`.

New sentences: an automation that waits for its package after a restore (Automations 0.1.10), and computers that can’t sync yet because a part of CortexKit is too old (CortexKit from 0.25.85 on); why a theme from the Catalog can’t be used (Fonsos and Projects 0.1.193); and from which accounts a Fonso writes emails with Apple Mail, on the two cards that allow it.

### Moving to 0.71.0

**A Fonso can rest** (`phone-merge`). When a computer was removed from the person’s account, its Fonsos do nothing there until somebody lets them work again, from Fonsos and Projects 0.1.193 on.

- `Place::rests` is new: hand in the member `rests` of the answer as it came, or `None`.
- `Location::Resting(computer)` is new. The computer is only for what the app says. **Nothing may be sent to such a Fonso,** and everything else treats it like one that is `Elsewhere`: it has no holder and no run, and the approvals of that computer stay.
- `SavedMemory::rests` is new. Write it to the disk with the rest of the memory. For one from an older version it’s empty.
- `all_computers::words::rests_on` is the line below its name, and `rests_because` the sentences for its empty chat; hand in the same `rests`.

**A link from the Catalog’s website opens a package** (`phone-catalog`, `package-words`). `linked(address)` reads exactly `https://cortexkit.io/catalog/@scope/name` and nothing else, and `Catalog::named(name)` says which package that is, that the list is still being read, or that it isn’t there. `package_words::catalog::named` has the line and the button for it. Such a link only shows the page. It never installs anything, and it never covers a question or a text that somebody is writing.

**A project can be moved into another workspace from its page** (`project-move`, new). The crate says what the row, the list and the sheet show, what to send and when, and what became of a press whose answer got lost. It needs Fonsos and Projects 0.1.193 on the computer; without it there’s no button.

**An update that did a part of it says what to do** (`all-computers`). If nothing is worse than before, the computer’s line says “Not finished yet. Start the update once more.” instead of “Didn’t finish. Look at it there.” `RunState::NotFinished` has `once_more` for that; an app that only matches it with `..` has nothing to do.

**A phone shows the question of “Verify it’s you” as a whole one** (`card-words`). Some services write the end of a sentence that macOS begins, such as “let Mila use the tool Search without asking”, and a phone showed it like that. Call `question_beside` in the place of `read_beside`, with the same arguments: it gives “Let Mila use the tool Search without asking?”. `read_beside` is as it was, for comparing a question.

**Removing a bot on a phone shows the check** (`bot-links`). The vault asks a phone before it deletes the bot’s saved token, so `asks_check` is true for the yes of that question and of “Stop setting up…”. The removal itself isn’t asked about: `Change::asks_check` stays false, and `Change::asks_afterwards` says that a question follows with `After::delete`. The text says that the token is deleted on all computers.

**New in six languages,** with nothing to do for an app:

- Slack, Discord and Telegram always ask before a Fonso writes there, and the two widest permissions name them as exceptions (Browser and Computer Use, after 0.6.0).
- The question before a new computer is added says that it may add others later (`add_computer_that_may_add`, Connected Devices 0.1.27).
- The history of permissions names the level that somebody chose on a plugin’s page (Approvals 0.104.0).
- Why a Fonso doesn’t work on a computer that was removed from the account, in Fonsos and Projects 0.1.193 and Automations 0.1.10, and the question before a project moves away from a Fonso to whom others report.
- The seven questions that Chat Bots asks before it lets somebody in, such as “Let Pat Ellis on Telegram ask all Fonsos?” (Chat Bots 0.1.0).

### Moving to 0.70.0

**An update of several computers can be stopped after the one that is being updated** (`all-computers`). `Stand::stop` is new:

- `Stop::Possible(computer)`: the button can stand there, with `words::stop_after`. When it’s pressed, take `Run::stops(&computer.id)` and store the run. Nothing has to be sent.
- `Stop::After { computer, others }`: it was pressed, and this one is finished first. `words::stops_after` stands in the place of `words::may_close` until then, and there’s no button.
- `Stop::No`: neither.

The others say “Not started.” at once, and no question comes any more. Then the run is `Over`. If the one at work stays away, it’s `Done`, so that others can be confirmed meanwhile. It also holds after the app was closed. The yes that the others keep ends by itself. An app that makes a `Stand` itself, for example in a test, needs the new field.

**The page that adds a computer says one thing more** (`add-computer-page`): “It also connects with computers that you add later.” The new computer keeps that with the person’s yes, from Connected Devices 0.1.27 on, and doesn’t ask about each of them. `Text::LaterOnes` stands below the list, before and after the yes. An app that draws the sentences of `page.below` has nothing to do; one that matches `Text` needs the new case.

**A part that is still coming up after an update is no trouble yet** (`all-computers`). For a minute after the update’s end, the computer’s line says “Checking…” and the run waits, instead of asking whether to go on without it. A part that surely doesn’t run counts at once. It’s `RunState::Working` with `Phase::Check`, so there’s no new type.

**Computers are “in sync” or “out of sync”** in all sentences (`cause-words`, `card-words`, `settings-words`, `outbox-words`). They share Fonsos, projects, rooms, memories and permissions through the main computer, and no sentence speaks of shared lists or a hub any more. The question of Connected Devices for choosing the main computer has the English of 0.1.27. A card of an older version has another English, so it’s shown as it came. Codes, operations and commands have their old names.

### Moving to 0.69.0

**A run of updates no longer says “Didn’t finish” about a computer on which nothing began** (`all-computers`). For some minutes after a release, a computer still shows its old list. It finds the new one when its update starts, and then ends with `plan_stale` before it has changed anything.

- Its line is `NotStarted` with `Refusal::PlanChanged` now: “Not started.”, and below it “Birch has different updates now. Look at them and confirm once more.”
- **`Next::AskAgain` can come before the first start now,** and then it also names the computers that could begin. So one check is enough for all, and the computer that the app runs on doesn’t restart the app before the others were updated. Show the question as before, with the ids that it names. If the person leaves one out, the others go on, and it’s asked about at the end.
- As long as the computer still looks for its new list, for a minute at most, the run says `Wait`.
- After “Update all computers” has sent every yes, a computer that refuses it with `plan_stale` is asked about first as well.

There’s no new type. An app that shows `AskAgain` only when all lines have ended has to change that.

**A damaged database of Connected Devices can be repaired,** from Connected Devices 0.1.24 on, and the devices nearly always stay paired. The sentence said that everybody has to start with an empty one; now it names the command first, and the page for the rare rest. It has a command and a link, as some others do. Nothing else to do.

**After an update that stopped or broke a part, no sentence sends people back to the old version any more.** One that stopped goes on with the command `ck upgrade`. For a part that doesn’t work since an update, the advice is to restart it, and then to ask for help. An undo that somebody has begun can still be finished. Nothing to do.

**New in six languages,** with nothing to do for an app:

- Some parts of CortexKit wait for permissions that only the main computer can hand out (`permissions_wait_for_main`, Connected Devices, from 0.1.27 on).
- The database with the memories is damaged or can’t be found (`database_damaged`, `database_missing`, Context and Memory Manager, from 1.0.0-beta.3 on).

### Moving to 0.68.0

**A computer can ask its person first whether this device may update it** (`all-computers`, CortexKit from 0.25.84 on, with Connected Devices from 0.1.26 on). The same yes counts as soon as somebody has allowed the device there, for ten minutes.

- `Seen::counts_there` is a `CountsThere` now. Get it with `CountsThere::of` from the member `approving` of `callosum.approval_key_standing`, and take `NotKnown` as long as nobody has said it. That the computer knows this device's key isn't enough. With `AsksFirst` a computer can be ticked if both are new enough there, and `words::asks_first` has the sentence for below its line.
- **`RunState::AllowThere` is new.** While a line says so, send that computer the same `updates.accept` again every ten seconds, report each answer and read it after that. It's in nobody's way, and it gets its turn once it has taken the yes. After ten minutes, or if the app doesn't have the signed bytes any more, the person is asked once more.
- `Refusal::AllowThere` and `Then::SendAgain` are the same for a single update.

**Two rare cases in which a second update could begin too early,** both only after somebody had unpaired a computer in the middle of a run. A lost start doesn't go out once more now while a computer that was started after it is gone, or hasn't said yet how it is. Nothing to do.

### Moving to 0.67.0

**The Catalog says “at least” while a computer hasn't heard from the others** (`uses_behind`, from Fonsos and Projects 0.1.192 on), and never that nobody uses a package. Nothing to do.

**New sentences in six languages,** with nothing to do for an app:

- The cards on which a Fonso asks to create a workspace, to add a project or to install packages (Fonsos and Projects, from 0.1.192 on). A card for a package of an outside publisher names that publisher.
- Three reasons why a chat can't move to another program: its history needs a newer summary first, older messages are missing or damaged, or it can't be done right now (Agent Coordination, from 0.1.25 on).
- When an account has no room for another computer (Backup and Restore).
- What Chat Bots does, in the list of parts that Setup offers (CortexKit, from 0.25.83 on).

### Moving to 0.66.0

**More cases in which a run of updates asks the person** (`all-computers`):

- A computer that was updated well and is gone afterwards counts as gone again, as long as another one can still begin: “Restarting…” for five minutes, then the question whether the next one is updated all the same. Before, its line stayed at “Updated”, and the next one began.
- **`RunState::DoesntStart` is new,** so an app that lists the states has one more. A computer that answers and keeps the yes, and shows nothing after fifteen starts, has the line “Oak server hasn’t started its update yet.”, and the person is asked. Before, the same start went out for up to two hours, and nobody could do anything.
- If nobody knows what became of the starts of two computers, the one that was started last goes first. A start that goes out once more never passes a computer that was started after it and is away or isn't well, unless the person says so. Before, it began at once, because it “was decided already”, and two could be at work.
- After “Undo” on the app's own computer the same plan is offered again. A run that still goes on doesn't take it for the one that was confirmed, and the app doesn't update itself a second time.
- “Go on all the same” about a computer that's away ends when it comes back. For that, call `Run::read_anew` with **every** answer of a computer of the run that was asked for after its last start, and not only with the first one. If the run is the same afterwards, there's nothing to store.

**`Seen::is_current` is for 90 seconds at most.** Otherwise a computer that hangs after its update counts as well until the app gives it up. One that is connected and silent for three minutes is `Reach::Off`, counted from its last answer.

**A run of updates knows its own update also when the computer leaves out the plan.** The service may say only who confirmed it and when. Before, such an update looked like somebody else's: its line ended at “Not started.”, and after one that wasn't finished the next computer began without a question. Nothing to do.

**A run of updates passes by a computer that no longer lets this device start one,** for example because somebody has switched that off there meanwhile. Its line says “Not started.”, and the next one gets its turn. Nothing to do, as long as `updates_from_here` is always the present one.

### Moving to 0.65.0

**A run of updates on several computers remembers itself.** What `all-computers` can’t learn from the computers now stands in `Run`, and your app stores that as one text. So a second computer never begins while nobody knows whether an earlier one is at work.

Remove `Seen::start_sent`, `Seen::start_refused`, `run_in_sight` and the parameter `past` of `where_it_stands`, with everything that your app kept for them. Then:

1. Give every `Seen` its `is_current`: whether the answer was asked for and came since the app was opened or came back to the front, and since this connection began. Until every connected computer has answered, nothing begins. Hand in all computers that your app knows, also those that are off: without one of the run, nothing new begins any more.
2. Store `Run::to_kept` after every change of the run, and read it with `Run::from_kept` when the app is opened. Store a new confirmation before the first `updates.accept` goes out, and report each refusal with `accept_refused`.
3. **Call `starts` and store the run before you send a start. If it can’t be stored, send nothing.** Report the end with `start_ended`, also if no answer came, then read that computer and call `read_anew`. `Next::Start` can name the same computer again; wait ten seconds before that. The computer that the app runs on is part of this, only without a call.
4. When the person says “go on all the same”, hand the line that stood there to `goes_on`.
5. Before `confirmed_again`, ask `where_it_stands` once more, after the signature, too. If it says neither `Done` nor `AskAgain` nor `AskToGoOn`, send nothing and show the run as it stands.
6. At `Next::Over`, forget what you have stored. The next confirmation is a new run. Below a line, draw `words::refused` for `RunLine::refusal`, if it’s there.

This needs CortexKit 0.25.82 on the other computers: from then on each says which devices have confirmed its update (`approvals`). `accepted` isn’t read any more.

**Chat Bots is called like every other part,** with `{"method": …, "params": {…}}`. `Request::body` has that form now, so send it as it is, to this computer and to another one. The call for the list has it, too: `{"method": "chat_bots.list", "params": {}}`.

**The body of a refused call goes to `Change::refused_body`,** or its code to `refused`, and never to `answered`: a body without a code would count as done there, and after a removal you would delete the saved key.

**A bot goes together with its token.** On the page on which saved keys are deleted, ask `token_in_use` before you delete one. If it’s a bot’s, `words::deleting_token` has the text above the button, and `SavedToken::remove` is what to send first: a running bot keeps its token in memory and would go on answering until its next start.

**The Catalog names the package that couldn’t be prepared.** From Fonsos and Projects 0.1.191 on, a computer says which one it is. `package-words` has it in the line that the page shows already, so there’s nothing to do. `Blocker` has the new member `package`. What the phone has stored of a computer’s packages is read anew once.

### Moving to 0.64.0

**A Fonso’s own bots have a page of their own.** `bot-links` is new and changes nothing in the other crates. It reads what Service Connections says about the bot on GitHub (`github::Bot::read`) and what Chat Bots says about Slack, Discord and Telegram (`chats::List::read`). `page` has the rows of the page, `bot` and `github_bot` what stands behind one, `setup` the steps that connect a bot, and `stay_behind` what the move of a Fonso has to say about them. Every button says what it does (`Does`) and whether it has the check “Verify it’s you” (`asks_check`). For your app:

1. Keep apart what you didn’t ask, what is being read, what didn’t answer and what did (`Source`). An answer that can’t be read never means “no bot”, and then nothing can be connected.
2. Send a `Change` once. Hand its answer to `answered`, and the code of a refused call to `refused`. If none came, read the list on a fresh connection and hand it to `lost`. `After` then says whether a button is back, whether to read anew, and which token has to go out of the vault. **Nothing is sent again without a press.**
3. A token never comes into the crate. `Tokens::form` names the vault’s provider and fields, your vault form saves them, and the id that the vault answers goes into `Tokens::connect`. If the person leaves in between, `Tokens::leave` takes the token back.
4. Draw `BotPage::switch_on` if it’s there: that bot came back with a restore and stays off until the person switches it on, because the old computer may still be using it.
5. At the end of the row that leads to the page stands `PageWords::needs_you`, if there is something: bots that are switched off, or how many people wait for a yes. Put it nowhere else. Strangers can be among those people, so it’s no reason for a notice.

**Updating other computers takes the clocks and a refused start into account.** `Seen` has two more members:

- `clock_ahead_ms`: the `read_at_ms` of an answer less your device’s time when it came, and `None` for an answer that was kept. A computer refuses what was confirmed by a clock that differs by more than five minutes. So from four minutes on, its row says that and can’t be ticked (`Why::ClocksDiffer`). If it refuses all the same, that’s `Refusal::ClocksDiffer`.
- `start_refused`: set it with every refusal of a start but `not_ready`, which is a lost answer, and take it away when that computer accepts a new yes. Without it, a computer that keeps the yes and refuses to start would be asked over and over, and no other one would get its turn. `Why::StartThere` is such a reason.

**One computer with updates has a button, too.** `opens` says which one stands below the computers: the one for all, the one for a single computer, or none. `words::open` and `words::open_title` have its text and the window’s title. If your app has a button in each computer’s row, stay with `offers_all`.

**The chat’s own libraries are newer.** With `cortexkit-occipital-chat-list` 0.1.1, a chat that went on with another program isn’t asked for over and over any more. What’s on the screen stays. `cortexkit-occipital-call-view` 0.1.1 comes along. If your app names them itself, take the same versions.

**New reasons and questions, in six languages.** Connected Devices asks differently before a computer leaves the account, because saved keys stay on it. Backup and Restore says when an account has no cloud backup. Fonsos and Projects asks a phone before a project moves into another workspace, and has four more reasons for restoring and moving.

### Moving to 0.63.0

**One Alfonso can show the parts of CortexKit on all of a person’s computers.** `all-computers` is new and changes nothing in the other crates. Give it each computer as a `Seen`, with what it answered (`Snapshot::read_answer` for `callosum.computer_read`, `Snapshot::read` for the service itself), or what it said last if it’s off. `table` has the page with all computers side by side, `line` and `parts` the rows of a phone, `with_updates` the computers that the row “Updates” names, `updates` what’s new once for all of them, `offer` a computer’s line on the page with the updates, and `home_lags` whether the computer a Fonso lives on is behind. The sentences are in `all_computers::words`. Two things to keep in mind: a computer about which something isn’t known has no word below its name (`Line::Unclear`), so don’t put “Healthy” there, and a `Served` sentence is what that computer wrote, in English, so draw it apart from the app’s own words. For what is wrong with a part, always ask `words::says`: it has a sentence in the person’s language if the computer has sent a cause that `cause-words` knows, and the computer’s English otherwise. An update can be started only with the `plan_digest` in `Offer::Updates`; without one, show no button. For that, `Seen` takes two things that your app knows before the press: `updates_from_here`, whether that computer offers this device the operation, and `counts_there`, whether what the person confirms here counts there. Give `NotKnown` and `None` where you don’t know them.

**On a phone, read each computer when the page opens, when the person pulls it down, and once a minute while the page is open.** Don’t use the watch there. Memory and processor change all the time, so the whole answer would come every ten seconds, over mobile data too.

**The notes of a new version aren’t in that answer.** Fetch them only when the person opens a row of `updates`, for this one part, and keep them only while the page is open:

1. `ask_notes` says which computer to ask, `Which::id` has the `part` for `callosum.computer_notes`, and `Notes::read_answer` reads the answer. If the computer refuses, put its id into `without` and ask `ask_notes` again. After `no_update`, read that computer anew, too. If `ask_notes` names nobody, the row doesn’t open.
2. Each time you draw the row, show the notes only if `Notes::belongs_to` still says yes. A computer may have found a newer version in the meantime; then ask anew.
3. Draw each `VersionNotes::text` as Markdown, in English as it came, without links that lead anywhere and without pictures. `words::older_notes` is the last row below them. If there are no versions, say nothing: that doesn’t mean that nothing has changed.
4. If `Update::notes_in` or `Notes::notes_in` names CortexKit, the notes stand in the row of CortexKit. Show `words::notes_in` and lead there.

**The same crate updates several computers one after the other, with one “Verify it’s you”.** `offers_all` says whether the button “Update all computers…” stands there, and `ticks` has the rows of its window. For your app:

1. Sign the plans of the ticked computers in the order of `order`, send `updates.accept` to each, and read each anew after its answer. `Run::new` is then what was confirmed. If a run is still in sight, take `confirmed_again` of that one.
2. Ask `where_it_stands` with every answer of a computer, and about once a second while a connection is gone. It has a line for each computer and what comes next: `Start` one, `Wait`, `AskToGoOn`, `AskAgain` or `Done`. Start nothing that it doesn’t name. The ids for which the person said “go on all the same” stay in `past` as long as the app is open.
3. **Set `Seen::start_sent` before you send a start,** and keep it with the computer’s last answer. Without it, a computer whose connection is lost right after the start seems to have done nothing, and two are updated at once.
4. Keep nothing else. When the app is opened again, wait until each computer has answered or is known to be off, and call `run_in_sight`. It finds the run as long as it goes on. The computer that the app runs on is only in it once its own update has begun, because nobody else knows that it was ticked.
5. `refused` says what to do when a computer refuses the yes or the start, and `words` has every sentence. On a phone take `may_close` with `Device::Phone`: there nothing starts the next computer while the app is closed.

This needs CortexKit 0.25.81 on the other computers: from then on they say who confirmed an update, and when.

**The approval cards of Browser and Computer Use are shorter and calmer, in all six languages.** Its version after 0.5.0 asks “Let Cedar type on example.com?” with a few sentences below it that read as one text, and without most of the rows. Older versions go on sending the longer cards, and their words stay. An app that draws approval cards needs no change for it.

**Reasons are in line with the newest parts.** Backup and Restore says when a computer has left its account and when its own database is damaged. CortexKit has one for a computer that was added with a code and waits for “Continue”, and without PowerShell 7 on Windows it says what is true today: commands run, but not within their limits.

### Moving to 0.62.0

**The form for a new Fonso can say that it makes a project,** and why one couldn't be made: `new_fonso::making` and `new_fonso::Problem`, for each refusal that the computer knows. Where "No project" is chosen and the computer makes one all the same, `new_fonso::own_project` says so below the rows. A name that the person types for a new project or workspace is cut to 80 characters now (100 before), which is what the computers take.

**The Mail page has a sentence for its button while the boxes above it aren't read to their end:** `RuleWords::scroll`, such as "Scroll down to assign". Show it in place of `main` when the end really lies below the edge of the screen, never before the page was drawn once; such a press only scrolls. Where the end is in sight, `main` stands there from the beginning.

**The check of the person names the card's question, also where the title asks it.** A card such as "Let Cedar use Editor?" with "It can read this app and act in it." below it had the second sentence in the system's window. A prompt that asks itself still comes first. Nothing to do.

**A card that says "Let Cedar use Editor?" needs no line "Editor" below it.** `Target::is_named` says when the headline has the whole name; leave that line out then. "shop.example.com" doesn't name "example.com".

**On the Mail page, a sender that's still being typed counts as soon as it's an address.** The button works at once and keeps its key when the field is left, so hand in `EndedFrom` before or after the press, as it comes.

### Moving to 0.61.0

**A Fonso's Mail page has its rules and words: the new crate `mail-page`.** It decides which computer is asked, what a change does and what became of one whose answer was lost, and hands you finished sentences and buttons with keys. Events go in, orders come out, as in `add-computer-page`. Yours are the connection, the check of the person, the sealed storage, and saying honestly whether an order can have arrived. Send each `Do::Ask` once and never again. Name the computers by the id that the services use for them, the `computer_id` of their answers.

**A code that isn't shown now is called that.** On the page that adds a computer, "That code is no longer good" was wrong for a mistyped digit. Nobody can tell the two apart, so the sentence is true for both now, and it asks the person to look again or to scan. `Failure::CodeOver` stays; nothing to do.

**An account for which adding with a code isn't open** hears what to do instead: sign in on the new computer. That's `Failure::SwitchedOff`. Map your own service's refusal for it there.

**A computer that keeps a device away from its vault has its sentence in `approval-words`:** `standing::vault` gives the text and the command below it. Show it where sign-ins, keys and passwords would stand, for each computer whose `callosum.own_proof_read` says `vault_held`, and not "no vault".

### Moving to 0.60.0

**Folded work stays folded when a Fonso goes on.** Somebody opens a chat while it's quiet, and its last steps stand there as one line. When the Fonso goes on in the same stretch, that line stays shut, and the new steps stand below it. Once the stretch ends, the line takes them in. A press on the line opens the whole stretch. Until now the line opened by itself and pushed away what was in sight. For your window:

1. Say `ViewChange::Working` right after making a row view, also when the Fonso isn't working. The first one only says how things are.
2. When new parts and "the Fonso works" can reach you at the same moment, call `View::works_from_now(works)` before `View::update`. Otherwise the first step of a turn joins the shut line. The rows follow with that `update`, or with the next `set`.
3. If a pane stays in sight and you make its view anew, say what the person has opened, then `ViewChange::Remembers(old_view.memory())`, then `Working` with what holds now.

**A phone that never approved anything can remove a lost computer, too.** It has no approval key yet, and until now the page ended with "This phone can’t approve anything for your account yet." `remove-computer` has a new order for it: `Do::MakeKey` (`Operation::MakeKey` in `Managed`), answered with `key_made`. Make the phone's approval key and register it inside one check of the person; a key that exists already is the one, and one whose registration got no answer is registered again. Begin with `Removal::without_key` if the phone knows that it has none. **The order can come in every visit,** because the account may not know a key that the phone believes in. A `match` on `Do` or `Operation` stops compiling until it handles it.

**The list of a lost computer's keys comes more often.** Right after a computer has joined the account again, the vault doesn't know its list for a while. `copies_again` is true for `no_list` and `unknown` now. Ask again every few seconds while the page is open and nothing is signed, and never after an answer with a `check_id`.

### Moving to 0.59.0

**The pairing code of a computer that has Alfonso already works on the page that adds a computer.** Such a code begins with `ckpair:`. Whether it
was scanned, typed or pasted, the page ends with `Do::PairInstead(code)`: close it, and hand `code.into_pairing()` to your own pairing as if it
had been read there. A field that takes only digits must let such a text through as it is, and `typed()` says that “Continue” can be pressed.
`words::before()` has the sentence and the button for the page that leads here, for accounts with this way of adding a computer.

**The removal page speaks to somebody who has pressed “That wasn’t me: remove it”.** `Say` in `remove-computer` has a new field `why`. Set
`Why::NotMine { by }` with the device's name from the notice when that button has led to the page, and `Why::Gone` everywhere else.

### Moving to 0.58.0

**Adding a computer:** `Link::ConnectedWhenOn` is for a computer that knows the new one and is off at the moment. The row says “connects when it’s on again”, and it counts as the sign that somebody has pressed “Continue”, like
`Link::Connected`. If the new computer has the same name as another one, the page says so below the list, and that other one has a short mark.

**Nothing comes in above calls that stand there already.** Some programs give all calls of a reply their input at once, at its end. A call that may become a card hides until then, and now the calls below it that are known
only by their tool wait with it. `room` hides like `peer_send` until its action is known. An app has nothing to do for it.

### Moving to 0.57.0

**A reply's reminder has its own line.** When a Fonso ends its turn without answering, its program reminds it once. That note arrives with the code `answer_check` and reads "The Fonso hadn’t answered you
yet, so it was reminded." `HostNote` has the new form `AnswerCheck`; if your app matches over `HostNote`, add it.

**A message that the Spending Tracker ended says why,** at a full limit or while your other computers’ spending can’t be read, instead of "because of an error". Nothing to do for your app.

**Two workspaces with the same name can be told apart in the list for a new Fonso.** Two computers that were set up on their own can each have a workspace "Personal". `new_fonso::Workspace` has the new
member `known_by`: fill it with the names of its Fonsos as your app shows them, or with those of its projects if it has no Fonso. Only where two rows would have the same name, the first two stand before the
numbers: "Reedling, Clio · 1 project · 2 Fonsos". With an empty list everything stays as it was.

**The card for changed settings, under "When it takes effect".** A service that isn't a part of CortexKit has its name there now, as above its settings: "All new settings of “Example Tools” take effect
together." Nothing to do for that. **If your page draws `ModuleEffect::explanation`, take it out:** it's English for developers, and the sentences above it say the same.

**The chat of a quick session names no Fonso when its model is gone.** `alfonso_chat::…::Setting` and `transcript::Naming` have the new member `whose`: `Whose::Session` for a quick session, otherwise
`Whose::Fonso`. Then it reads "No key or sign-in is left for this session’s model."

**Adding a computer: a code that is refused before its computer has said its name** now gets the true reason, for example "The new computer belongs to another account. Take it out there first." Before, it read
"CortexKit refused this." Nothing to do.

**Adding a computer: `Do::Approve` comes only after the first answer to `Do::HandOut`,** or after five seconds without one. Before, both came in one turn and could overtake each other on the way; then the
person's other computers found no signed statement. So answer `HandOut` with `HandedOut` as soon as the service has said something, also a failure. An app that had its own pause there can take it out.

**A chat no longer jumps when a turn ends without a word.** With `Stretches::Collapsed` the list of steps that the Fonso worked in stays open until something else stands below it; before, it shut at the turn's end and
opened again when the next notice woke the Fonso. A `steps::View` remembers that by itself once it was given `ViewChange::Working(true)`. If you make a view anew for a pane that is still in sight, ask the old one
`has_worked()`, and give the new one `Working(true)` before what holds now. `rows_with` takes a `fold::Live` or, as before, a `bool`.

### Moving to 0.56.0

**Once a person has pressed “Remove”, taking a computer back is never forgotten.** In `add-computer-page` only three things end it: the service's word (taken back, joined, or a clear no), the person who stops
the check while they look at the page, or the end of the day. An app has to do some things differently:

- **Answer `Do::TakeBack` with `TakenBack::NotSent`, which is new, if nothing was signed and nothing left the device, and it wasn't the person who stopped it:** there was no network while the list was read, or
  the check can't be shown because the app is in the background. Or keep the order until the app is in front again. `Stopped` is only the person's own no, so a check that the system puts away when the app
  goes into the background is `NotSent`, too. The order comes again by itself after growing pauses, and at once after `Event::Online`, which you can also give when the app comes to the front.
- **Keep the `Adding` until `is_over()`, and show its page when the person comes back.** After `Stopped` or `NoScreenLock` behind a closed page, or after a lost answer, nothing is under way and it still isn't over:
  the page asks “Remove “…”?”, says what is known, and has its button again. `Event::Closed` has to come each time that the page goes away without a button, because a check that is stopped behind a closed page
  doesn't count as the person's no. The page counts as open again with the next press on “Remove”.
- **`Do::Store` for a removal comes again until it has worked.** So answer `Event::Stored` truthfully. There are no new steps in what is stored, and everything from 0.55.0 is still read.

**When the ten minutes are over, `Do::Approve` comes once more, and `Do::TakeIn` only after its answer.** Another device may have taken the computer back while this one slept. Keep the signed approval until `Do::Forget`, send the same
bytes, and give the answer of that moment, with `works_in_ms: 0` once the time is over. Without an answer it's tried again. Meanwhile the page keeps its button “Remove”, and it doesn't say that the computer works now. A computer
that only gets connected was never approved, so nothing changes for it.

**A computer can still be taken back elsewhere after it was taken in,** by any device and for up to a day, until it has joined the account. Call the new `add_computer_page::afterwards(standing, taken_in_ms_ago)` for each such
computer whenever you have read the account's list. It says `KeepLooking`, `LetGo` (it has joined, or the day is over) or `TakeOut` (it's gone).

- **Store three facts when you carry out `TakeIn`:** the request, which of this device's computers it is, and when that was, by the time of day. Delete them after `LetGo` and `TakeOut`. `TakeIn` can come twice: the first time counts.
  A computer that only got connected needs none of this.
- **If the day is over and the list has no row for it, look into the account's signed list of devices first.** The list of additions goes back seven days, so a device that was off for longer never
  reads there that the computer was taken back. A computer that has joined stands in the list of devices, with the request as its enrollment id: then give `Standing::Joined`. If it isn't there, give
  `Standing::Gone`. If that list can't be read, ask again the next time.
- **No network and a refusal never mean that it's gone.** They don't end the looking either, also after the day, because it may have been taken back while this device was offline.

**The card on the other devices comes back.** After “That wasn’t me: remove it” only a known end puts it away for good: taken back, joined, or not in the list any more.

- **Ask the new `Added::is_shown()` after each call of `handle`, before you carry out its orders, and show or hide the card by it.** A card that was closed is only hidden while it's still being taken back. It comes back when it needs the
  person: a check comes next, one was stopped or wasn't possible, the service has refused it, or a day has passed without an answer. So no check appears without the card that says what it's for.
- **Keep the `Added` and its timer until `is_over()`, and give it `Event::Online`.** After `NotSent` and `NoAnswer` it tries again by itself. It reads the list first, so a lost answer needs no second check.
- **Closing it is the person's own end** only when nothing is tried any more, and nothing may have gone out without an answer or the day is over.
- **The card stores nothing.** Keep its `News` until `is_over()`, and after a restart make the card anew with `Added::new`.

**One `Adding` can take up several codes, one after the other.** What your app keeps beside it for one code, such as the service's challenge, the exchange or a signature that isn't stored yet, has to be
dropped at each `Do::LookUp`. Otherwise it would sign for the second computer what the service has prepared for the first.

**Only a connection that began after the yes is `Link::Connected`.** With “Connect with your other computers” this device can be paired with the new computer already, and the earlier session may still stand. The page takes `Connected` as the sign that
somebody has pressed “Continue” there. For an earlier connection say `Link::Waiting`.

**A `match` of your own** has new cases: `Title::Remove`, `Text::NotRemovedYet`, `Text::MaybeRemoved` and `TakenBack::NotSent`.

**The vault has five new recovery-key reasons in six languages.** There's nothing to do in an app that already shows a cause's `help` and `command`.

- `recovery_key_earlier` and `restore_earlier_recovery_key`: the recovery key that the person entered for a restore was right, but the sign-ins and keys in the backup need an earlier one as
  well. If the vault knows the Key ID of that one, `help` has all its 32 characters. Never shorten it.
- `recovery_lock_needs_person`: the account's recovery key doesn't open a computer's sign-ins and keys in the cloud backup yet. If it's the person's key, they can ask the vault to accept it with the
  `command` in a terminal on that computer, but it doesn't always succeed. No app has a button for it yet.
- `recovery_lock_mismatch`: the entry in the cloud backup doesn't match the key it names. Nothing changes on that computer. Older vaults report this as `recovery_lock_needs_person` instead.
- `recovery_lock_wrong_entry` is a warning: somebody may control one of the person's computers. The vault and the backup say it with the same words. If the vault sends `own_words: open`,
  its warning also says that the person's 24 words still open that computer's backup. A missing value means the vault doesn't know, so the warning says nothing about the words.

**The program behind the app on a computer can say that an approval ended for good.** Answer `Do::Approve` with `Event::Approved(number, Approved::Ended(reason))` when that program knows that the
computer wasn't added and won't try again. The page says why, drops the stored approval and doesn't send it again. After `Adding::kept`, and when it asks once more after the ten minutes, give the same answer to the new `Do::Approve`. A phone or tablet
sends the approval itself and keeps using `Approved::Refused` for a service's refusal, and `Approved::NoAnswer` when it can't tell whether the approval arrived. Don't turn a doubt into `Ended`.

**The times on the page that adds a computer are pieces that the app writes.** They come as `Piece::Time` with `TimeForm::Clock`, like those on the page of automations, so somebody
who has set 12 hours reads 12 hours. `add_computer_page::words::notice` no longer takes a time zone. `words::page` still does, because the zone decides whether a moment is today.

**The review of an automation’s update says in the person's language what exactly it allows more,** for example “A Fonso can have up to 5 copies, before 2.” instead of “The automation
template changed.” It works with Automations 0.1.7 and an Agents and Projects that passes it on. Until then nothing changes, because older computers skip what they don't know in `accepts`.

- `package_words::install::page` does it by itself: there can be several `RightSays` for one entry. If you call `right` yourself, call `rights` now.
- `phone_install::More::TemplateSettingsChanged` and `TemplateChanged` have a value, `TemplateSays`.

**What Connected Devices 0.1.19 says when a computer is added is there in six languages:** eleven reasons, and five questions of “Verify it’s you”. There's nothing to do in an app that already shows a
question's `words`. Each question fits into the 200 characters of a system window with names of 16 characters. With longer names a translation can be longer than that, so show the filed English then, as before,
and never cut a text. `pair_introduced_computer` stays, because older versions still ask it.

**A code belongs to the computer on which somebody types it, and the page says so.** That computer shows a code of its own, and the person has typed that one. Give
`Refusal::ThisComputer`, which `Refusal::named` reads from `this_computer`, in `Found::Refused` or in `Exchanged::Refused`. The sentence stands above the field, the field is empty
again, and the next code works at once. It isn't one of the codes that didn't match: if you have added a moment to the list for `tries::wait_until`, take it out again.

**The page that adds a computer can say before the yes that one of the computers asks somebody there first.** `add_computer_page::Computer` has one more member for that, `asks_there`.
Set it on a computer, from the app's own data. Phones and tablets don't know it and give `false`. That computer still gets the new one. After the yes its row
goes on saying it until `Event::Links` says something about that computer, and from then on that counts, as before. If `takes_yes` is `false`, that wins. `Failure::ThisComputer` is new, too.

**The page that adds a computer can begin at the question, without a code: `Adding::question(on, Asked { … })`.** Use it when the code is used up already, and give the facts as they are
now. Like after `Adding::kept`, give it `Event::Woke` at once. Its first order is `Prepare`, and from there everything is as after `Event::Exchanged`.

- **Something about the new computer has changed,** and the program that keeps the state of the addition refuses the yes with the new facts: drop the open `Adding` and begin with this one. Don't give the
  old one `Event::Closed` and carry out nothing more of it, because that would be a no and would end the request. No button and no answer of the old one counts in the new one.
  The old one may still have been declining a computer before this one: if something is stored under another request, go on with that by `Adding::kept`.
- **The app was closed while the question stood,** and opens again: begin with it instead of `Adding::new`.
- **Only if that program says that no yes for this request counts:** after a clear refusal because something has changed, or while its own state is still the question. After a yes whose end nobody
  knows, never, because that one may still count: go on with the open `Adding`, or with `Adding::kept` after a restart. If the refused yes is stored, delete what is stored before you begin.
- **`Network::Same` only if nobody has ever said anything else about this request.** Later news about the networks come with the number `0`, because there was no `Exchange`.

**The names of countries have a crate of their own, `country-names`.** `country_names::name("US", language)` gives “United States” in the six languages, for the guess about where a new
computer is. Use it on a computer, and put what it gives into `Place::country`. Phones and tablets go on asking their system. The names are from Unicode's CLDR, so an app with this crate lists the
Unicode License among its licences; the text is in `crates/country-names/LICENSE-UNICODE`.

**The name of a new project or workspace is what a person sees of it.** `new_fonso` leaves out what nobody sees and keeps at most `LONGEST_NAME` characters (100), so the row shows exactly the name that
will be made. Let the field take no more than that.

### Moving to 0.55.0

**New and older names of settings are both translated.** Most parts of CortexKit give their settings clearer names these days, and computers get their updates on different days.
`settings_words` knows both, so there's nothing to do for that. It also knows the settings below a name that the person chose, such as one provider or one app: ask `path_at` with the
pointer first, as before. An entry that has no title of its own, such as one provider, is called by the name that the person chose.

**With `CheckBy::Icon`, `OptionWords::hint` no longer asks for the check.** The sign on the button is enough. For somebody who can't see it, the app says the sign's meaning, and the
hint for a second tap stays.

**`TimeForm::Clock` is new: only the time of day.** `automations_page::words::next` and `moment` give it instead of a finished "18:00", so that the app writes the time as the device
is set, with 12 or 24 hours, like every other time on the page.

**A new computer is added with one code and one yes, and the page for it is the same everywhere: the new crate `add-computer-page`.** The new computer shows a code. On a phone, a tablet or another
computer somebody scans or types it, sees what the new computer will be connected with, and says yes.

- **The loop:** make one `Adding::new(on)` for each time that the page opens. Give everything that happens to `handle`, with a steady clock, and carry out the orders that it gives, one after the other. After each call
  draw `page()` with `words::page`, and set one timer to `wakes_at()`, which gives `Event::Woke`. Keep the `Adding` until `is_over()`, also when the page is closed. It can be over
  while its page is still open, and the buttons of that page still work: let it go only when it’s over and the page is closed.
- **After sleep, first the answers, then `Event::Woke`.** Only that event lets a time run out. When the device has a network again, give `Event::Online`: what waits for its next try goes at once.
- **Each order with a number wants an answer with the same number,** also `NoAnswer`. While a person stands before the system's check (`Check`, `TakeBack`) nothing runs out.
- **Buttons:** hand back `button.key` with `Event::Pressed`. A key belongs to the page on which it stood, so don't build or keep one. Draw the sign of the check only where `button.checks` is true. “Continue” is
  the exception: hand in the text with `Event::Typed`, and ask `typed(text)` at each letter how the digits look and whether the button works.
- **Nothing moves from the question to “Done”.** The rows keep their keys and their order. Keep the height of the card, of `below` and of both buttons when their words change, and a free place for `note` above
  the buttons. Scroll a long list and never shorten it.
- **The network:** pass on what the service says with `Network::read`, in `Exchanged::Met` if it's there by then. Whatever is missing counts as another network. Look up the name of the country from the
  service's code yourself.
- **The paired computers:** give `Event::Paired` right before `Event::Exchanged`, when the new computer's machine id is known, and again at each change. `same_machine` marks an earlier entry of the same
  computer. A computer that can't take the yes from this device has `takes_yes: false`: it's named apart from the others and gets no connection.
- **Store what `Store` gives, with the bytes that belong to it, before anything is sent.** After a start, make an `Adding::kept` of each stored text and give it `Event::Woke` at once. `Kept::from_text` never
  fails. One without a `request()` can't be read any more, so delete it.
- **`TakeIn` and `TakeOut` say when the new computer is one of this device's own.** Both can come twice.
- **Secrets:** hand the scanned text over and keep no copy. `Code::into_exchange` gives a text that is wiped when it goes away. An address that opens the app is never a code: only the app's own camera counts.
- **Count the codes that didn't match** in a list that you store, and ask `tries::wait_until` before each exchange.
- **On the person's other devices** the news about a new computer is a card, `Added::new`, with the same orders, events and page. `words::notice` has the words for the system's notification, and
  `words::press_continue_there` stands beside the new computer in the list until somebody has pressed “Continue” on it.

### Moving to 0.54.0

**A changed setting is called by its name in the person's language.** The computer sends “Ask before restarting or stopping modules” in English, also to an app in Turkish.

- **On a card with changed settings:** `approval_words::ChangeWords` has a new member, `title`. Draw `Some(words)` in place of `phone_approval::ChangeWords::title`. For
  `None` draw the computer's title as before, with English for the screen reader. It's `None` for a setting that this version doesn't know, and when the computer's title
  isn't exactly the published one. A title with a heading before it, such as “Search: Enabled”, is translated as a whole or not at all.
- `from` and `to` now also have the label of a choice, such as “Ask me first”. There's nothing to change if you already draw `Some(words)` in place of the computer's words.
- **An app that builds a `ChangeWords` itself,** for example for a preview, has one more member to give: `title`. `None` is always right.

**The cards on which a Fonso asks to change one thing in Calendar, Contacts, Reminders or Notes can be read in all six languages.** The complete text of the change stays in English,
because it comes from the computer. So the sentences that protect somebody have to stand in the person's language beside it.

- **On the page of an approval:** `approval_words::TextWords` has a new member, `notes`. Draw all of them above the text that the person opens, each as a paragraph of its own. They
  say what a lasting yes allows from then on, that a deletion can't be undone, or that invited people may be notified. In English there are none, because the text has them itself. Other
  cards with such a text have them, too, such as an email of Service Connections.
- **An app that draws a card with `card-words` alone** finds the same sentences in `Words::preview_note`.
- **In the question before a permission is revoked,** the permission stands in the person's language as on its row, also for the other parts of CortexKit. An app that uses
  `permission_words::permissions::question` has nothing to do. One that draws `phone_permissions::Question` itself takes `read` first and `subject`, `sentence` and `removal_note` for what it
  lacks. One that builds a `Question` itself, for example for a preview, has this one more member to give: `None` is always right.

**The pages of settings get the same words from the new crate `settings-words`.** Ask with the id of the part, the path as the part publishes it, and the English that came from the computer:

| For | Ask |
|---|---|
| the name of a setting | `settings_words::title(language, part, path, english)` |
| the label of a choice | `settings_words::choice(language, part, path, english)` |
| a heading of the page | `settings_words::group(language, part, english)` |
| the line beside a safety level | `settings_words::safety(language, part, path, english)` |
| what a setting does | `settings_words::description(language, part, path, english)`, which has no translations yet |

Each gives `None` when the English isn't letter for letter the published one, because the part may mean something else by now. Then draw the English. `settings_words::path_at` finds the
path for a JSON pointer, as a plan has it.

**A notice whose details are still coming keeps its place.** `alfonso-chat` draws a module's notice with `awaitsRecord` as a card of its own from the start, so nothing in the chat
moves when the details come. There's nothing to change in an app.

**A step of the work doesn't guess any more.** While a Fonso is still writing what a call does, `alfonso-chat` names only the kind of thing, “Command…” or “Board…”, and the row takes its
own words once the input is there. Until now it said “bash” or “Update the board” for some seconds, and then something else. There's nothing to change in an app, unless it makes rows with
`chat_rows::rows::tools::row` itself: then `row_without_input` is for such a call.

**While only a message's files are going out, `outbox_words::message` gives `None`.** Until now it said “Sending its files…”, and an app that marks a message with words as waiting
marked nearly every one with a picture.

**Picking where a new Fonso works is the same on phones and computers with the new crate `new-fonso`.** Give `new_fonso::rows` what the app knows of the workspaces, projects and paired
computers, what it can do, the step and what is typed. Draw its sections, and what `new_fonso::above` gives above them: a question, the search hint, and the line for a list that is still read or
couldn't be. The steps' movement, the form and everything that is sent stay in the app. **Nothing is made before the last press on the form:** a pick is only ids and names until then.

- **Pass on what nobody has read as that,** with `List::Reading`, `List::Unread`, `Head::Unknown`, or `None` for a count. An empty list says that there is nothing, and a 0 that somebody has counted.
- **Each section says what its rows are,** in `kind`. The rows that make something have a section of their own, `SectionKind::New`. While nothing is typed, a phone can show it at the top. Once something is
  typed, keep the order that comes: then these rows stand below everything that matches.
- **For a form with a row for the project and one for the workspace** there are `Step::AnyProject` and `Step::AnyWorkspace`: the projects of all workspaces in one list, those of the chosen workspace first, and its head in the list of workspaces. Of two projects with the same name, each says where it is.
- **"No project"** stands among the new ones with `Abilities::without_project`. The app then makes a project without a folder in that workspace, called like the new Fonso. The computer app gives `false`.
- **What the computer lets this app make** is in `Abilities::can_make_project` and `can_make_workspace`. The computer app gives `true` for both. With `false`, only what is there can be picked, and the
  search hint asks for no new name.
- **For the computer app** some things are different from its own rules: “Create project …” and “New project from a folder…” stand below everything that matches, also below “Head of Studio”. “No workspace”
  has no row for another computer, and its search hint is “Pick a project”. While projects are read, the line speaks of projects.

**A build script with a `match` on `sentences_build::Schema`** has one more kind of folder, `Described`. A word of a list may have a dot, such as `events.edit`. Its form is then called
`[events_edit]`, because Fluent allows no dot there.

**With `CheckBy::Icon`, an install or update without a ticked permission says only “Install” or “Update”,** as with one. Until now it said “Install, then verify it’s you” there.

**The phones' page of automations gets its order and its words from the new crate `automations-page`.** An app keeps its reader, its watch and its taps. It no longer decides which row stands where.

- **What you give:** one `Automation` for each row of each computer, with its name, its short line, its kind, whether it runs (`Stands`), what it needs, and its times. One that reaches every Fonso has `reaches_everyone`, so that no filter hides it. Begin with `Automation::new` and add
  what the computer said. Fill `kind` for an older computer, too: with the package of the persona that keeps the automation, else with its template. Don't hand over removed ones. Make
  `Automations::new(all)` once for each new answer and keep it: sorting is done there, and every page and each letter of a search is made from it.
- **What you get:** `page` gives the main page, or what was found once something is typed. `kind_page` is the page behind a row of a kind, and `None` when there's no automation of it any more.
  `paused_page` is the list behind “Paused”. All three have keys: draw a row of a single automation from your own facts, and say yourself why it needs the person. `left_out` says how many aren't
  on a page, and why: the filter, the words that were typed, or a review after a restore whose card stands above the list.
- **When you ask again:** when your facts change, when the person types or filters, when the phone's time zone changes, and at `changes_at`. Never by a timer of your own. How long ago a run was isn't part of
  the page, so that line stays yours.
- **What you say yourself:** `is_empty` means that there's no automation at all. With none removed either, draw `words::nothing_yet`. A page that only the filter has emptied has `is_empty: false`.
- **The words** are in `automations_page::words`: `several` for “5 of 24 failed”, `next` for “Next: today at 18:00”, `moment` for the right side of a row that runs a single time (a late one of an earlier day has its date), and a function for each
  heading and link. The headings come in capitals. “More” belongs only below an `About::Purpose`: an `About::Line` is all that there is.

Names, purposes, values and what was typed are `TheirWords`. Their `Debug` shows nothing, so everything from this crate can go into a log. Keys and ids are shown, so don't make a key out of a name.

### Moving to 0.53.0

**What a signed permission allows is said in the person's language.** Until now “Post a comment” or “Sign in with this login” stood in English on
every page, because these names are part of what is signed. The English is still what is signed. Only what you draw changes.

- **On a signed card:** `approval_words::PermissionRow` has `abilities` beside `effects`, in the same order. Draw `Some(words)` in place of
  `phone_signed::Ability::label`. For `None` draw the label as before, with English for the screen reader. It's `None` when the vault has published
  a name that this version doesn't know, or when the label isn't exactly the published one.
- **An app that draws `Ability::label` anywhere else** gets the same words from `card_words::action(language, &ability.id, &ability.label)`.
- **On the pages of the permissions and of the history** there's nothing to do. A row, a question and an entry come with the translated names where
  all of them are known. If one isn't, all of that text stays English.
- **An app that builds a `phone_permissions::Question` or `OtherRow` itself,** for example for a preview, has one more member to give:
  `names_actions`. `false` is always safe.

**A changed setting shows its value before and the one after more clearly.** `approval_words::SettingsWords::before_and_after` has two small labels, “Before” and “After”, to stand above
the two values. `ChangeWords::from` and `to` have a value in the person's language where every setting can have it, such as “Off”. Draw `Some(words)` in place of the computer's
own word, and the computer's word for `None`.

**A button that starts a check can leave the check to its sign.** `CheckBy::Icon` is for an app that draws a fingerprint, a face or a lock on the button: “Approve” in place of
“Approve with your fingerprint”. The sign then needs a description for the screen reader. An app that matches every `CheckBy` by name has one more to give.

**A message whose cost the person didn't allow is never sent again by the app itself.** `chat-outbox` stops it for good, also when the computer calls the refusal passing, and the
chat says why. A `match` over `chat_outbox::Why` has one more end to name, `CostDeclined`. The person can press “Send again”: that is a new request with a card of its own.

### Moving to 0.52.0

These sentences and types changed, so a `match` over them doesn't compile until it names the new ones.

- **After a yes, "Waiting for the Fonso to act on it." stands only while a report can still come.** `phone_approval::Outcome` has `Awaited`, and `Settled::outcome` is `None` when the computer says nothing about a report. Approvals sends the time as `awaitsExecutionUntilMs` from its version 0.101.0 on. It ends by the app's own clock, so send `Event::Tick` at `wake_at` while a settled card is open, too. Cards from older computers show only that they were allowed.
- **`phone_approval::Line` has `YesNotAccepted`:** the computer has refused a yes because of this device, and a no still counts. `PhoneNotAccepted` stays for a device that may not answer at all.
- An allowed command that has begun says "It has started." instead of "Done".
- **`phone_history::Who` has `Part`,** the id of a part of CortexKit that asked by itself, such as `astrocyte`. `permission_words` has its name.
- **`cause_words::Told::command` is an `Option<Cow<'static, str>>`,** because the command of one cause ends in a value. That value is one plain word, or the cause gets the general sentence.

### Moving to 0.51.0

- **Cards with up to 64 permissions:** "Keep these permissions?" could carry more than 32 only to be declined. Now one signature is over
  as many as everywhere else, and the phone says so with a new feature, `grant-card-batch-64`, in `CLIENT_FEATURES`. There's nothing to
  do for it. `phone_signed::MAX_PICKED` is gone; `MAX_THINGS` is the one limit.
- **An app whose client library reads the account's replies itself:** `remove_computer::Refusal::of(status, code)` turns its refusal into
  the one that the page words. `Preview` and `Decision` can be compared and copied.

### Moving to 0.50.0

- **`phone_approval::Ending` has one more end, `PersonStopped`:** the person has stopped the one who asked, and the card was taken back. `approval-words` has its sentence. Show it like `Withdrawn`, without a
  button. An app that matches every end by name has one more to give.

### Moving to 0.49.0

- **An app that draws the card for a saved password that goes to a program** says so with `phone_approval::Draws { program_input: true, .. }`, in `Approval::with_draws` and in
  `client_features`. Both have to get the same `Draws`. Then `secret-program-input` goes along with every call, and computers file such cards for this app. Set it only once the
  page shows the whole warning, the program's file, each argument by itself and the purpose before the yes can be pressed. An app that builds `Draws` with all its members by
  name has one more to give; `false` is always safe.
- The new cause for damaged spending records needs nothing.

### Moving to 0.48.0

Only words changed: seven new causes, six phrases about exporting pictures from Photoshop, one sentence that follows a question of Connected Devices, a form of their own for counts of one, and the spaces in Chinese. An app has nothing to do.

### Moving to 0.47.0

**The pages of permissions, of the history and of the folders say more about what didn’t work.** They now say whether something was done or that nobody knows it, and on which
computer. **No call has another argument, and every call returns the same type as before.** Only an app that builds or matches one of the notes has something to change. Take the
sentences as they come, and remove the app's own sentence wherever it stood beside or in place of one of these:

- **An app that builds a `phone_permissions::Note::ModuleUnread` itself,** for example for a preview, or matches it without `..`, has one more member: `has_older_rows`. It's `true` while
  rows from an earlier reading of that service stand on the same page. Then the note says "Couldn’t read what Credential Vault allows on studio, so what’s shown of it here may be out of
  date.", and otherwise "…, so it may be missing here." On the page of one Fonso only the rows of that Fonso count, so **give `holder_notes` the page that `Permissions::holder` returned,**
  and not the notes of the first page.
- **After a revoke:** "studio couldn’t be reached, so nothing was revoked there." and "It isn’t known whether this was revoked. It may still be allowed." The second part isn't there when
  something else surely stops the permission or its time is over. After a lost "Allow again" it's "It may be allowed already." While nobody knows whether a change has arrived, "It still
  counts on studio until the change is confirmed there." doesn't stand below it any more, because nobody knows that either.
- **After a signature whose end nobody knows:** "It isn’t known whether this has arrived. Alfonso won’t send it again by itself." The button on the row is for doing it once more.
- **In the history:** a delete that wasn't done names its computer: "The history on studio wasn’t deleted. Verifying it’s you didn’t complete." and "studio refused it, so the history there
  wasn’t deleted." A device without a sensor for a fingerprint or a face says "To delete, use another device." in place of "Approve on another device." A Fonso without a name is "Unknown
  Fonso" where it stands alone: as the chosen one in the filter, as the asker and as the author. Inside a sentence it's still "a Fonso". An app that words the other rows of the filter's
  menu itself should call such a Fonso the same.
- **New for an app that words the end of its own delete:** `approval_words::outside::no_check_for_delete(language, why, device)`, with the same arguments as `no_check`.
- **On the page of the folders:** after an approval that came to nothing the row says "studio refused it, so the folder wasn’t approved there." or "studio couldn’t ask you to confirm it, so
  the folder wasn’t approved there." When the answer was lost, it's "It isn’t known whether the folder is approved on studio." until a list was read, and "The folder isn’t approved on
  studio." when that list says so. When the list couldn't be read, the page, the sheet and the row each say what that means there, and all of them name the computer. Give
  `folders::Around::computer`, or the sentences only say "a computer" there.
- **A Fonso, a computer or a service without a name reads right in every language.** There's nothing to do for it: take the sentences as before. The word for such a thing used to be put
  where a name stands, as in "von ein Fonso". Now each sentence that needs it has a form of its own, "von einem Fonso". On a line of its own a computer without a name is "Unnamed
  computer", and a worker of such a Fonso who asked is "Worker of an unknown Fonso". English inside of a sentence is as it was, but for one: why a device can't sign for such a computer
  now says "the computer". No sentence with a name in it has changed.
- **An app with word files of its own that gives `sentences::Filling::named_list` something from `Filling::unnamed`:** the sentence then takes its form `[unnamed]`, if it has one, and
  no longer one by the number of names.

**A chat paused at a sign-in's own limit says which sign-in.** A person can have two keys of the same provider, and "the Fonso’s sign-in reached its $1.00 daily spending
limit" didn't say which limit to raise. Now it can say "Paused: the sign-in “Second key” reached its $1.00 daily spending limit." The same holds for the monthly limit, and
for a next step that doesn't fit into what's left. No type changed, and an app that does nothing shows the same sentences as before.

- **One call to swap:** where the app makes the line at the chat's end for `Beside::ending`, call `rows::ending::run_ending_saved` in place of `run_ending_named` or
  `run_ending`. It takes `saved` before the language: what the person calls a saved key or account, by its id, the same as `approval_words::App::saved`. An app that words
  the run itself has `LastRun::ending_saved`, and for a limit alone `spend_pause::paused_named`.
- **Give `None` for a name that the app doesn't have,** and never the id. Then the sentence without a name stands there, as it does for an empty name. For the limit of a
  Fonso, a project or everything, nothing is looked up.
- **Read the vault's list** when a paused run names a sign-in that the app doesn't know yet, and make the line anew when the name comes or changes.

**Words only, nothing to do:** the vault's new cause `recovery_key_differs_from_fleet` stands in all six languages.

### Moving to 0.46.0

**What a card allows without saying it has a heading.** `approval_words::Shown::left_out` has the files, folders or the command that no text of the card names. Without
words, a lone path below the question explained nothing. Now `left_out.heading` stands above them: "This request also covers", or "This request covers" when the card has
only the short name of one of them, or the program of a command. Draw it right below the question, whenever it's there, and choose neither yourself. An app that builds a `LeftOut` has one more member to give.

**A computer that has just started isn't called empty any more.** It answers `permissions.list_all` before all its parts are there. The page then said "Nothing is
allowed without asking." or "No permissions." although there were some. Since 0.76.0, Approvals says that parts are missing, in `catalog_incomplete`, to an app
that asks for it. Now the page says "studio is still starting, so some of its permissions may be missing here." After five minutes it's "studio hasn’t started everything yet, …".

- **One changed call on the page of a Fonso:** draw `permission_words::permissions::holder_notes(&page, app)` in place of `notes(&page.notes, app)`. On an empty page,
  `empty_holder` says the new sentence, and `holder_notes` leaves it out of the notes. With the old call it stands there twice. The first page needs nothing:
  `PageWords::empty` has the sentence there, and `PageWords::notes` doesn't repeat it.
- **One wake-up, only while a page of permissions is in front:** after each call to `Permissions`, look at `next_wake()`. At that moment of the steady clock, the one
  that `heard_at` gets, call `wake(now)`, make each `Ask` that it gives and bring it back like every other one. Then draw the page anew, also when there was no `Ask`:
  the words can have changed. The readings come 5 seconds after the first such answer, then after 10, 20 and 40, and from then on every 60 seconds. Behind another
  page or app, don't call it. Every reading that an app makes today stays, also the one when the page comes back. An app that doesn't call `wake` shows the same
  words but reads only as often as before.
- **An app that matches `Note` itself** has one more: `Note::StillStarting { computer, takes_long }`. It can stand in `Sheet::not_known`, too.
- **What was known stays.** The rows of a part that isn't there yet stand on the page as they were read last, with "Not checked since …" and without a button, and what
  became of a revoke stays, too. Only the first list without the word takes away what it doesn't name. An older computer can't say that something is missing, so on its
  lists nothing changes.
- **Kept lists:** the feature `permissions-catalog-state` is new in `CLIENT_FEATURES`, so each computer sends its whole list once after the update. Write `to_keep` as
  before, when `Taken::list_changed` says so. It has the new state in it.
- **`Taken::unexpected` can be there although the list counts:** when `catalog_incomplete` has a value that nobody knows. Record it as before, and don't take it for a
  reading that failed.

**The pages of permissions and of the history say more about how something ended.** A sentence now says what is so now, on which computer, and what the person can do,
where it used to leave that out. Only the words change: **no call to `permission-words` has another argument, and every call returns the same type as before.** Take the
sentences as they come, and remove the app's own sentence wherever it stood beside or in place of one of these:

- **After a revoke:** "Revoked on all computers." when more than one had it and each has said that it's gone, "Revoked on studio only." while others still have it as far as
  anybody knows, and "Couldn’t revoke this. It’s still allowed." when the computer's newest list still has it and nothing else keeps it from counting. If the other computers
  couldn't confirm a removal, it says to revoke it on those below. So draw the lines of `RowSays` in their order: the computers with their states follow that sentence.
- **After "Allow again" or "Confirm":** a signature that never reached its computer has "studio couldn’t be reached. Nothing was changed." The sheet of "Allow again" names the
  computers when a "no" goes away only on some: "This “no” goes away on home-pc and studio." It's among `SheetSays::afterwards`.
- **Who and where:** "This iPhone isn’t allowed to view permissions on studio.", "Deleting the history on studio…", and "Unknown Fonso" as the title that `holder` gives to a Fonso
  without a name. Inside a sentence it's still "a Fonso". A "no" on a computer that isn't paired says "Change it there." In place of "Queued" stands "Waits for the computer".
- **When the identity check can't be done,** the end of a delete says that nothing was deleted.
- **An app that builds a `phone_permissions::Row` itself,** for example for a preview, has one more member to give: `removed_only_on`. It's the one computer on which something was
  removed while the others keep it. `None` is always safe.

**Words only, nothing to do:** the page on which a saved website login is changed (`key-edit`) says "login" and "password" and no longer "key". The two new questions of
Connected Devices, "Let Alfonso use a new approval key? …" and "Give this computer a new identity …?", the vault's new reason, and the "Warning" that the history keeps from a card stand in all six languages.

### Moving to 0.45.0

**The line at the chat's end keeps the last step.** Most of a turn is thinking, so the line said "Thinking…" nearly all the time. Now that stands only until
the first call of a turn begins. From then on the line names the newest call, also while the model thinks again or writes, until the next one begins or the
turn ends. A chat opened in the middle of a turn takes the last call that the chat names (`lastCall`, from the next version of Chat Views on), or else the
newest call among its rows. An app compiles after a plain update, but the line changes only with these two steps:

- **Computers:** in the code that words the line, take `Now::newest_step` in place of `Now::running`: where it is decided whether there is a call to name, and
  as the first argument of `transcript::moving_words`. Keep `Now::doing` before it. `doing` and `Now::call_facts` answer for the newest step by themselves.
- **Android:** ask `Now::doing` first. The words of `moving_words`, with `Now::newest_step` as the first argument, are for when it has none. Without `doing`
  the line can't name a file or the Fonso that a message goes to.
- **iPhone:** the same as Android once it takes the open chat from here.
- **`Now::running` still means a call that really runs.** Use it for whether something runs, not for the line. Where the app counts the time, nothing changes:
  don't count from `started_at_ms` of the newest step, because it can be over.
- **Draw the line when `Now::take` returns true,** as before. That includes a record that came after the call had ended and says more about it.
- What a paused, stopped, ended or idle turn shows stays as it is.

**Our own tools in words.** The line no longer says "Using peer_send", but "Writing to" and the other Fonso's name. The same holds for `say`, `ask`, `ctx_keep`
and for every other tool of ours whose call doesn't say yet what it is about: "Reading a file" in place of "Using read". A tool of somebody else is still
named. No app has to do anything for it beyond the steps above. Give `Now::doing` an `Outside` that knows the names of the Fonsos. Otherwise a message or a
question that names a Fonso only by its id goes to "another Fonso".

### Moving to 0.44.0

**Editing a saved key on a phone.** Open one `key_edit::KeyEdit` for a key at the vault that listed it. Give it the computer’s display name, the connection and whether that vault takes changes from this phone and offers `secret-edit/v1`. Tell it when you start each read, and give it the row from `secret.list` with that read’s id. Tell it separately if the list did not answer or if the key is gone. Draw `page(language)`; the app still draws and answers the vault’s “Verify it’s you” prompt.

Keep the replacement field in the app. Give the crate only the result of `look` each time the field changes. On a press, supply the time and ten fresh random bytes. Send `Websites` as-is. `Action::Key` gives the fields to seal and the associated data. Use `DEPOSIT_INFO` as the encryption library’s `info` input. Add `replaces` and the sealed fields to the request. When replacing a login, seal empty fields for the user name and codes’ address so the vault keeps them. Keep the sealed fields by request id and reuse them only for `TheSameBytes`. If no seal could be prepared, report `NotPrepared`; if a send might have reached the vault, report `Lost`, not `NotSent`. Give the crate the end of each send with its attempt number.

Check `may_dispatch` immediately before sending, including after preparing a seal. Do not send on a read, a reconnect or a changed field. Follow `ReadAgain` to refresh the list (even if the page has closed). A refusal on a retry may say nothing about the first send; leave the saved request and seal alone until the page tells you to forget them. Close the part after a successful save. Report closure and the end of the pairing even while a save is in progress. An old page cannot be used with a new pairing.

For new keys and logins, the same crate exposes the address checks in `key_edit::address` and the value judgment in `key_edit::look`. The app still handles any other fields on its new-key page.

**A list of Fonsos says when a turn is paused.** An account or a spending limit can keep a Fonso's turn standing still for days, and the lists showed it as
working all that time. Agent Coordination now sends the member `paused` with such a Fonso, in `fleet.status` and its watch; in `agent.details` the same
object is called `turn_paused`. No public enum has grown, and an app compiles after a plain update.

- **Read it** with `transcript::FonsoPaused::read`, from `alfonso-chat` or `alfonso-chat-facts`. For a patch of the watch, use `FonsoPaused::after_patch`:
  `null` ends the pause, and a patch without the member changes nothing. A member in a form that can't be read is no pause, and a time that can't be right
  is left out.
- **What to draw.** `line` is for the row: "Paused, next try 23:15", with the day when that isn't today, or only "Paused". `sentence` is for the row's tip,
  its spoken label and the Fonso's page: the chat has the same one under its last message. For a reason that this version doesn't know, both say "Paused".
- **When to draw it again.** `next_wake` has the time at which the words change by themselves: at midnight and at the next try. The next try is only the
  next look, so don't promise that the turn goes on then, and don't take the pause away when the time has passed.
- **While the member is there, the Fonso doesn't count as working.** Show no clock and no moving creature, and don't count the Fonso among those at work.
- **What needs the person stays first:** a question, an approval or a sign-in goes before the pause. How the list is sorted and its badges stay as they are.

**A computer in another account.** Connected Devices has the new cause `work_not_confirmed` and the new question `keep_work_in_new_account`. On a phone, the
question names the computer that asks. In the answer of `callosum.shared_permissions_use`, `cause_words::device_to_pair_again` gives each name in `pair_again`,
also for a device without one. A refusal there has no causes: show `verify_declined` of `subc` for the reason `declined`, `verify_failed` for `unavailable`,
and the general sentence of the group `other` for any other.

**What becomes of a use when a package goes** has its word in `package_words::install::way_of_use`, for the rows of an update whose use differs from most.

**A message whose end nobody knows after a restore.** When a chat was replaced by the one of a backup, its computer can answer a message with
`runner_refused` and the runner's code `outcome_unknown`. The outbox now stops it as `MayHaveArrived`, with "Delete" as the only button, instead of
saying that the program refused it. That the restored chat has never seen the message changes nothing. No app has to do anything for it.

**A whole drive isn't left out any more.** `card_words::said::left_out` named `C:\**` or `/**` as missing although the card showed `C:\` or `/`. A folder
written with its closing separator counts as the same folder now, too.

### Moving to 0.43.0

**A chat says when its older messages can't be read.** Somebody can undo an update of CortexKit on a computer. A chat there may then have older messages
that only the newer version can read. The messages below them are served as always, and the chat's own entry says why the others are missing, in
`olderUnavailable`. No public enum has grown, and an app compiles after a plain update.

- **What to draw.** The first row of the list is an `Item::Line` of the tone `Quiet`, with the key `list::making::OLDER_UNAVAILABLE`. An app that draws the
  lines of a chat draws this one already. It has no time, no sender and no button, and it belongs to no entry: `View::first_entry` and `View::span` give
  `None`. Don't put it under a day of its own, count it, quote it, find it in a search, or take it for something unread.
- **When it's there.** Only when nothing older is left to load, so `Shown::above` is `Edge::Whole` then. An app that says at such an edge that the chat begins
  there must not say it above this row. While pages still come from above, the row isn't there. It goes by itself when the messages can be read again.
- **What a screen has in sight.** Keep giving the keys of the first and the last row to `Drawn::sees`, this row included. An app that finds the entries in
  sight in another way names the chat's oldest one for it.
- **The computer's name** is what `Outside::computer` says, in the words of `transcript::computer_within`. Without it, the row says "that computer". Tell
  `About::Computer` when the name changes.
- **A chat of which nothing can be read** is refused, and `list::words::words` has the sentence that names the computer to update. An app with cases of its own
  for a refusal asks `transcript::chat_needs_update` before it takes `provider_unavailable` for a busy service, and gets the sentence from
  `chat_needs_update_words`.

An app that builds rows of its own reads the fact as `Now::older_unavailable` and gets the sentence from `OlderUnavailable::words`. Only one cause leads to an
update. For every other one, also one that nobody knows yet, the sentence gives no advice. Don't add any.

**A key right from a review.** `phone_install::SignIn` has the new member `reference`, the `connect_ref` that `connect.key_deposit` needs. Offer the form only when it's there. It's the computer's own name, so don't show it. If an app builds a `SignIn` itself, for example in a test, it names the new member.

**Nothing says "Working" while a run waits.** An account at its limit for days had the line "Waiting for the Fonso’s account" and right below it "Working", with the clock running. The line says "Paused: the account’s usage limit was reached. Next try: 2 Jan 23:15." now; a message that only waits its turn keeps its words. `Drawn::works` is false now while the line at the end says that the run waits (`LastRun::waits`). A short retry with a countdown, and a chat that is being summarized, still count as work. `in_turn`, `busy` and `stoppable` are as before, so Stop stays offered. An app that decides itself whether a chat works asks `Now::works` in place of `Now::in_turn`.

### Moving to 0.42.0

**The age of the permissions page counts by the steady clock.** Somebody can set the phone's clock, and then "Checked 1 day ago" stood above a list
from a moment ago. Give `Permissions::heard_at` both clocks, and `permission_words::permissions::checked` the steady one. `Page::checked_at` is a
moment of the steady clock now and is missing for a list from the last run of the app, whose note names the day. `HolderPage::checked_at` stays in
Unix milliseconds. With `heard`, both are the same number, as before.

**The Catalog.** Its rules live here now: `phone-catalog` for the lists, `phone-install` for reviewing, installing and updating a package, and `phone-project` for the page of a project. Their words come from `package-words` now, in place of the ones that the app has.

- `package_words::catalog` has the list (`page`), a row (`row`), the page of a package (`package`), one computer on it (`computer`) and the switch (`switch`). For a page that shows only plugins, `Category::of` sorts a row into one of 18 categories, and `examples` names the first plugins of one. **A category only helps to find something.** It isn’t signed by the publisher, so don’t draw it beside what a package may do.
- `package_words::install` has the sheet in two parts. `page` is what changes while the person looks at it: the state, the yes, what an automation could do in addition. `review` is what a computer has found out, and changes only with the review itself.
- `package_words::project` has the page of a project (`page`), the two lists to choose from (`kinds`, `packs`) and the sheet of a change (`sheet`).

**Draw every member.** An empty one is `None` or an empty list. These must never be left out:

- `YesSays::asks_once_more`, below the button: the computer asks a second time, and the button doesn’t say so.
- `RightSays::exact`, below the right: the exact name of an operation, or the whole of a long value. Two operations can have the same title.
- `NotesSays::by`, beside the heading of the release notes: they’re the publisher’s word, and no computer has checked them.
- `ScopesSays::note`, below the permissions at the person’s account: installing a package doesn’t grant them.

**Whose words a line has** is in its type. `Line::Ours` is a sentence of the app. `Line::Own` is a name or an address from outside, and `Line::Prose` the paragraphs of an author: draw both as plain text, never as Markdown.

**Names.** `install::Around::computer` and `project::Around::computer` take the `phone_catalog::ComputerName` with its mark, so that two computers called “studio” stay apart. Without it, `install` puts the beginning of the id behind a name that two share, and `project` has only the bare name.

**No sentence says “installed” after a yes.** `PageSays::state` says which version is selected, and `PageSays::computers` how it stands on each computer, by that computer’s own word.

**Changes in the rules.** If you build `phone_catalog::Row` or `phone_catalog::List` yourself, for example in a test:

- `Row` has the new members `category`, the registry’s word for a plugin, and `tools_from_server`.
- `List` has the new member `can_count_plugins`. Show a number of plugins only when it’s true.
- `phone_install` now forgets what a computer had installed when it’s no longer in `Event::Computers`. After pairing it again, its packages are unknown until its first new list. `Event::Connected(computer, false)` keeps the list. Send `Event::Computers` before `Event::Installed`: a list from a computer that isn’t paired is dropped.

**For a page outside the approval cards,** `approval_words::outside` has new functions: `ticks`, `pale`, `signed_line`, `nothing_approved`, `expires_in`, `scroll_to_the_end` and `choose`. No sentence of `approval-words` has changed.

**A phone says beforehand when its approval wouldn't count yet.** A computer asks its owner once whether this phone may approve there. Until their
yes, and after a no, an approval looked as if it had failed. From Connected Devices 0.1.13 on, `callosum.approval_key_standing` says how the key
stands. It concerns only changed settings and "Verify it's you"; never show any of it with another request.

- **When to ask.** Keep one `approval_standing::PhoneKey` for each paired computer and give it every change of the session, with what its catalog
  offers, the pairing, the account and the fingerprint of the phone's present approval key. Say with `Event::Front` when one of three pages comes to the
  front, and `None` when it goes or the app does: the card of changed settings (`Approval::needs_standing` is `Some`), "Verify it's you", and the
  computer's page. Do each `Action` once on its session, ask `may_leave` right before, and give it one end. The app adds no timer and no second try.
- **Which event.** Whenever `PhoneKey::view().standing` changes, give it to `phone-approval` as `Event::Standing` with the card's computer, also when it
  becomes `NotKnown`. An app that doesn't send it has the same pages as before.
- **What to draw.** On a card of changed settings, `Page::key_note` stands above the buttons, with the words of `Shown::key_note`. For `Waits`, the
  buttons stay. For `NotListed`, the page offers neither yes nor no (`Without::KeyNotListed`): draw the link to the computer's page and "Close". For "Verify it's you",
  `approval_standing::verify` gives the note and whether the phone may offer its yes; without it, close a check that is open and draw only "Close".
  `approval_words::standing::verify` has the words. On the computer's page, `View::ask_again` is a card with the words of
  `approval_words::standing::on_its_page`.
- **"Ask again"** is `Event::AskAgain`, only for a person's tap. Register the same key once more with `callosum.consent_key_register`, never a new one, and
  report the end: `Sent` for `already_registered`. The crate then reads the standing again, and the card goes when it's `Waits`.

If an app builds a `phone_approval::Page` by hand, for example in a test, it names the new member `key_note`.

### Moving to 0.41.0

**A card must not allow more than it says.** On iPhone and Android, remove the view's own rule for adding paths and commands from `What::tool` when facts don't name them. Draw `approval_words::Shown::left_out` below the question instead: the command, paths and lasting pattern as filed, without shortening or translating them. They are raw text of a card, so put them through the same safe drawing as its other texts: a sign that nobody can see, or one that turns the direction, stands there as `�`. Keep drawing the question, facts and buttons from the same reading and its translated words. Other renderers can use `card_words::said::left_out` with the texts they actually draw.

**A part that finishes its work before it restarts.** The `drain_*` causes of `ck` are pieces of one line: `drain_time` fills `age`, `left` and `limit`, `drain_work_count` and `drain_work_more` fill `work`, all in the language of the sentence. The other new reasons of `ck` and `subc` need nothing from the app.

**Choosing the folder on a card about a file.** From Approvals 0.98.0 on, a card can offer several folders for which a lasting yes counts. On either phone, opt in only once the app draws the group and its separate confirmation button:

- Use `phone_approval::Draws { folder_choice: true }` at construction (`Approval::with_draws`, or `Approval::with_transfer_attempts_and_draws` for a host with a transfer log). Use `phone_approval::client_features(draws)` with the same value on every host-owned list page and watch. The controller adds it to its own calls. `Draws::default()` and the existing constructors keep exactly `CLIENT_FEATURES`, without `folder-choice`.
- If `Shown::folder_choice` is absent, draw ordinary buttons with their usual labels. If it is present, draw its title, path parts, Covers sentence and confirmation button in place of options marked `OptionWords::in_folder_choice`. The other options stay ordinary. Draw each part's `name` uncut; use its exact `folder` for accessibility. `/` and `C:\` already have a slash. A part without an option id cannot be chosen.
- On a part tap, send `Event::ChooseFolder` with the displayed `Page::version` and the part's option id. It selects without answering, even while the computer is away. Draw the new page rather than keeping a separate selection. The controller starts with the suggested folder and retains a choice across a new reading only if both its id and its exact folder still match.
- On a separate tap of the confirmation button, send the usual `Event::Tap` with the confirmation's option id and the displayed `Page::version` and `Page::choices`. Take readiness and hints from that option in `Page::options` and `Shown::options`, as for any other button. Don't enable confirmation if there is no corresponding offer, or the page isn't open. Handle checks and answers as before; neither the folder nor its words go out as part of the answer.

Other renderers can still call `card_words::folders::read` and `renewed` directly with the filed values and the language.

### Moving to 0.40.0

**Approval cards.** Remove `Page::request_calls_itself` and `Head::calls_itself` from the app’s bindings and views. A display label may include the project name. It is not a second source of identity. Use the requester on the page. For a signed request, the page still takes the requester’s ID from the signed statement.

**The no on a card about settings.** `NoDoes` has a new case, `NotSaid`, for a card that doesn't say what declining does to the file. Its button
reads "Don’t use the new settings". "Undo the change" now stands there only when the computer says that it puts the file back.

**GitHub notifications.** For each entry in `connections.overview.github_app.ended`, pass the language, account name and optional reason to `cause_words::github_ended`. An unknown reason does not imply that reconnecting will help. Other accounts can still be connected.

**Permissions.** The rules for permissions, history and project folders now live here. Use `permission-words` for their labels. `Question::fleet_targets` lists the computers a single `Everywhere` revoke reaches, including ones this phone can't contact. Don't derive that list from `Only` choices. Where the computer doesn't offer a fleet revoke, the list is empty and the individual requests stay separate. A pending removal is not a completed one.

**A computer’s own reason stands beside the refusal, on the pages for permissions and for the history.** The rules carry it unread as `service_answers::Why`, which `phone-permissions`, `phone-history` and `permission-words` export, too. Nothing on a page depends on it: keep deciding by the codes. Give it with a refusal, and put it into words with `cause-words`.

- Input: `Came::Refused(code)` and `End::Refused(code)` of both crates become `Refused(code, why)`, for example `Came::Refused(code, Why::of_detail(detail).as_ref())` with the bytes of the refusal’s `detail`. If the app has parsed it already: `detail.get("causes").and_then(Why::of_value)`. Without one: `Refused(code, None)`.
- `phone-permissions`: `Note::Silent`, `NotAllowed`, `ModuleOff` and `ModuleUnread`, `PlaceState::Revoked` and `Pending`, `TapState::Revoked` and `Pending`, `Became::Over` and `Pending`, and `Asking::NoAnswer`, `NotAllowed` and `CantRead` have a new member `why`. `NotRevoked(refused)` becomes `NotRevoked(refused, why)` in `PlaceState`, `TapState` and `Became`. `Asking::CantSign` becomes `Asking::CantSign { computer, why }`. `Said` has the new members `module` and `why`.
- `phone-history`: `Missing::Refused` and `Deleting::Refused` have a new member `why`.
- `permission-words`: `Heading`, `permissions::Line` and `AskingSays` have a new member `reasons`, a list of `Reason { why, computer, module }`. Draw each below its words. `permissions::said` returns the reason as a fourth value.

The file from `Permissions::to_keep` has the reasons of modules that couldn’t be read. Older files are read as they are.

**The folders of one project.** For a screen that is about a single project, ask `Folders::page_of` with the project's id instead of filtering the rows by name or path. An answer in the history that allowed one part and refused another has a heading for each: `AnswerSays::allowed_heading` and `refused_heading`.

**Account resets.** `LastRun` and `QueuedSend` have `account_limit_reset()`. For an outbox message, pass `State::account_reset_at_ms()` when present to `AccountLimitReset::from_pool_time`. To read an answer directly, pass the refusal’s `detail` or the repeated enqueue’s `result` to `AccountLimitReset::from_detail`. `sentence` formats the reset and `next_wake` gives the next display change. Neither says when to retry. The shared list updates its rows itself; use those methods only where the app supplies its own status.

**Retrying a message.** Set `Setting::retries_unsent` only when the current live chat reports `sender.retryUnsent: true`, its selection is known and the device can call `session.retry_unsent`. Clear it on loss of the watch or connection. For an entry from another device whose text was fetched in pieces, check `thing::can_retry_refusal` again with the complete text available. Never replace a message with just the beginning of its text or without its files.

Give `chat-outbox` the chat’s current provider, model, explicit variant and service tier with `Event::RetryOffer`. Use `Event::SendAgain` for a local message and `Event::RetryListed` for another device’s entry. The latter takes the original refusal and the two message IDs, not the text or files. `Event::TakeOver` is for editing only. While a retry is pending, the row offers nothing. If its reply is lost and the computer doesn’t offer the retry for a minute, for example because nobody has the chat open, later messages of the chat go on, and the row says that the message may have arrived and offers “Delete”. A press that could not leave within five minutes, for example because the app ended, gives the refused message back as it was. Pass each chat’s original and replacement IDs from `Outbox::retry_pairs()` to `chat_own::Own::set_retry_pairs`, including after a restart. Use `Own::shown_under` as the local row’s display ID if the watch shows its replacement before the receipt arrives. Never treat that display ID as a receipt.

Check `Outbox::may_dispatch` immediately before sending any queued request, with the current time: the system can stop the app between the two for days, and by then the computer may have forgotten the ID. If false, don't send it. Return `DidNotRun(NotOffered)` for `RETRY_UNSENT` and `DidNotRun(NoConnection)` for everything else. A lost reply to a retry calls for the same request, not withdrawal followed by a new send. `Answer::RetryIncomplete` means the computer could not recover the complete message and nothing was resent. Pass `Action::ReadRetry` to `chat_own::Own::read_retry` on the original chat. Neither the old row disappearing nor the new one appearing proves whose request was accepted. Only `Outbox::settled_ids()` authorizes ordinary cleanup of refused messages.

An account refusal in a repeated enqueue can carry the original delay without its start time. Do not start the delay again. Wait for the refusal with the same message ID and account code in the original chat. If a message check failed, use the same ID again only when the original send itself returned `runner_refused` with `class:final` and no earlier attempt lost its reply. A cached receipt alone cannot establish that the turn never started.

**Allowing something again that is refused.** An open question follows the lists: `Next::Renews` puts a new sheet in its place when another computer has
answered meanwhile, and a yes to the earlier one no longer counts. `Sheet::not_known` names what the phone can't read yet, for example because a
computer is off. Show it above the button; the person can still go on. `removal_note` is gone from the sheet that is signed, because the computer's
own note isn't part of what is signed.

**A change that the person made has no asker.** On the page of an entry in the history, "Cedar asked, on studio" stands only for a request. For a
permission that the person gave, ended or allowed again it's "For Cedar, on studio".

**Settings.** The title of a signed request says "Changes to 3 CortexKit settings", since the request can come before the file is written. The short
line in a list stays without a number: only the plan is signed, not how many settings a card names.

**A task that waits for a model** gets its reason from `waits_for`, which Agent Coordination sends since 0.1.14. Never show `reason`. Without a known
value the sentence is "Waits for a model."

**Automations of a restored computer.** The button counts for all of them, also for those the phone can't list. Give the numbers to
`restore_words::some_not_listed` and show its sentence below the list.

**A search inside a chat can miss older messages.** Magic Context names `messages_lost` in an ordinary answer. Show the sentence below the results,
without "Try again", and never say "No results" in its place.

**Code that does nothing by itself.** A crate or function for something that a computer has to offer, such as sending a refused message again, removing
a computer from the account or moving a recovery key, is safe to take along. Use it only when the session offers the operation.

### Moving to 0.39.0

**The phones share the rules for combining lists.** Take `phone-merge` from the same commit as the other crates. A computer with a stale list cannot hide a question that is still open on another computer.

### Moving to 0.38.0

**The running outbox can take in a message from another store.** Give it with `Event::TakeIn` and delete the other copy only after `Command::TakeIn` is answered with `Done`. In `Change::TakeIn`, store the record and put its files under the message in the same transaction, without ending a draft; fail the write if a file is missing.

**Every message says whether somebody may have it already: `Message::has_left_unanswered`.** Ask it, not the state, before you tell somebody what is
lost, for example when this phone was removed from the account: in its first seconds, also after a start, a message is `OnItsWay` whether it has left
or only waits.

**A post in a shared room is settled by whichever computer shows it.** `RoomShows` has a new member `posts`: give the `sendId` in the `body` of each post
that is shown. Until now, a post in doubt whose own computer can't be reached stayed beside the real one, and went once more later.

**Files for messages and photos for answers now have shared rules.** Replace `phone-files` with `chat-files` and `phone-pieces`
with `upload-pieces`, from the same commit as `chat-outbox`. Import the `upload.*` and `attachment.*` types, constants, writers and readers, including
`read_attachment_limits` and `MEDIA_APPEND`, from `upload_pieces` instead of `phone_wire`. Keep the app's connection and storage code;
existing upload records can be read as they are. In tests, replace the `phone-files` feature `fakes` and imports from `phone_files::fakes`
with a dev-dependency on `chat-files-fakes` and imports from `chat_files_fakes`.

**Use one `chat-own::Own` for each open chat** to tell the outbox what the live list says and to ask about messages the list doesn't have. Use its hidden ids and delete status when drawing; row keys, words, and files still belong to the app.

**The sentences for messages that wait or have stopped are shared: `outbox-words`.** `message` takes a state of the outbox, `held` and `unsent` what a
chat lists itself, and `buttons` names the commands that are offered, in their order. The app draws the pieces, writes the times, and opens its own page
for a `Help`. A sentence never names a button, because not every app has the same ones. `chat-words` has the same reasons with the name of the computer
or the Fonso now, in functions that end with `_on` and `_for`; the old functions say what they did.

**A computer’s own reason stands on the message, for example “Anthropic doesn’t accept your key. Save a new key.”** The outbox keeps the
`causes` of a refusal beside it, in the new member `causes` of `State::Waiting`, `State::Stopped` and `Unsent`, and decides nothing by them.
`outbox-words` says them where its own sentence says less; what the message does next stays our sentence. The app has nothing to do for it except
to show the new `Says::details` small, below the code of a stopped message, where it can be copied. Older records are read as they are.

### Moving to 0.37.1

**Work notes stay where they were written.** The setting keeps its `commentary` id. If your app saves whole chat levels, call
`Levels::notes_stay_in_place` once after loading the old settings. Save the levels if it returns `true`. Record the migration outside
the settings file even if nothing changed, so a later choice to group notes survives a restart.

Command previews and build progress reserve `0%` and `100%` for exact values. The reply renderer keeps single line breaks, including
on tool pages that use it. If your app pins `cortexkit-occipital-lang`, use `0.2.3`.

**Nobody is told to go back to a computer that another one replaced.** That could delete the Fonsos and chats on it. The reason
`replaced_computer` now says so and shows no command. The library also has CortexKit 0.25.63’s new reasons and questions in six
languages, among them the question whether a device may approve on a computer.


### Moving to 0.37.0

**Changing models during a turn can show the costs before you choose.** For example, the new model may need to read the conversation again without the old model’s thoughts. Apply the change from the next model request or after the turn ends; all three apps use the same rules and words.

**“Now GPT-5.6” marks where a different model starts replying.** An empty attempt, such as a refusal with no reply, does not change the model shown. A tool call counts even without text. Draw the standalone row with `LineTone::Model` as before; it has no fallback details. Keep passing catalog names through `Outside::model` and notifying the chat when those answers change.

### Moving to 0.36.0

**A settings review can use the same labels outside the approval page.** `phone_approval::changed_settings` reads the rows and their authors. Pass that result to `approval_words::settings_card` for the title, explanation, changes and decline button. Neither function authorizes a change.

**All 68 Agent Foundational Toolkit messages about problems and limits are available in six languages.** Warnings distinguish commands that can’t
run from commands that run without a sandbox or with less protection.

**Checks can name the setting, folder, program, or update involved.** A chat also explains when earlier spending is still being added up and
its limits can’t be checked yet.

**Backup and Restore has 92 reasons in six languages.** The app distinguishes deleted backups from ones that are damaged, unchecked,
unreachable or still waiting to upload.

**The reasons of the Context and Memory Manager in a restore name the computer.** A phone reads “what was on Laptop before stays” where it read
“here”.

**`fonso_not_made_here`, from every part that sends it, says the same:** “Mila lives on Laptop now and would lose newer data with this backup, so
nothing was changed.” Without names it speaks of “a Fonso”.

**Four reasons of the service:** a restore that got no further, a part that didn’t stop during one, and a CortexKit that was copied from
another computer or whose place another computer took.

**Fonsos and Projects has a list, too,** so far with one reason: the Fonsos of a backup that doesn’t say which computer it’s from weren’t taken
over. It’s a row of what is left to do, so its first text is a title.

**The `ck` command-line tool has 60 new reasons in six languages** for restoring a backup and choosing which computer to use after a copy or replacement.

**Why a chat isn’t being summarized at the moment** has three reasons, beside the status of its summaries: no AI model can do it (the next entry
says why, in the words of AI Model Routing), the price or the account changed after the check, or the spending of other computers isn’t known.

**A stretch of work says “Managed automations” until the words of Automations have come.** It said “Set 2 reminders” even if a Fonso had only
listed them. Now only a call that sets a reminder counts as one, under the template’s new name, too.

**A card of changed settings can be read without the page of an approval.** `phone_approval::changed_settings` takes the card and gives its plan,
its rows with their words and with who changed them, and what the no does, for an app that has a page of its own for this card. An app that takes
the page of `Approval` changes nothing.

**An app that reads a card on its own after a lost answer** can hand in a reading that began before a list came without that card. The page stays
unsure then and reads once more. Before, it opened again with its buttons, although the request was gone. (On `main` since `a662c1af`.)

### Moving to 0.35.0

**A notice that is over says how it ended in the person's language, too.** Hand `read_notice` the notice's own `resolution` beside its title,
body and words, and show `Words::resolution`. It's `None` when the service gave no words for it; then show it as it came. Before, such a
notice stayed English as a whole.

**Words for a member that this version doesn't know are left out** of a notice, a row of the permissions and an entry of the history, so that
a newer service doesn't turn them back into English. A card with such words is still refused.

**The questions of “Verify it’s you” name the computer on a phone.** “Pair Laptop with “Studio”?” stands there now in place of “this
computer”. Go on handing the computer that asks to `read_beside`. On that computer itself every question stays letter for letter as it was.

**Four new reasons:** two why a backup couldn’t be taken over, and two why a project’s list of providers stops a model.

### Moving to 0.34.0

**“For an hour” on a Fonso's card for a saved key counts from the yes.** `phone-signed` builds the permission at that moment and signs it, as
the computer and the vault do from the same card. The choice comes with `Lasts::HourFromNow`, as before, and `ToSign::answer` puts the time
(`issuedAtMs`) into the answer. Nothing changes in how an app signs or sends. Two things it has to have right, or the computer asks again:

- **The time is that of the computer.** Give `Signing::clock` from `servedAtMs`, also from the one in a refusal (`signed_before_card`,
  `signed_ahead`, `hour_over`). The card stays open then, and the next yes goes by the new time.
- **The same answer again is the same bytes.** An app that isn't sure whether its answer arrived sends what it has, and never signs anew for it.

`phone_approval::CLIENT_FEATURES` has one more, `grant-hour`. **Every call that names features names all of them,** in an app's test programs,
too: the vault offers the new hour only when none of the person's apps lacks it, and one that names fewer holds it back for all.

The choices of a card stand from the shortest to the longest now. A Fonso's own card with the hour in `local_choices` can only be declined.
Nobody has ever filed one.

**A request that no device can allow says so in its headline:** “This request can only be declined.” And no reading from before a card left the
list opens it once more.

**The questions of “Verify it’s you” are those of Connected Devices' next version.** Thirteen of them say more exactly what is given to whom.

### Moving to 0.33.0

**The clearer card for more money can be read in all six languages.** The Spending Tracker says from where the extra counts now: “Allow this run up to $1.00 above $7.00?” or “… over the limit?”, and names the highest total that the yes allows. An app that calls `card_words::read` gets it without any change of its own, and cards with the earlier phrases read as before.

**A chat speaks German, Spanish, French, Turkish and Chinese, too.** `chat_words::has(language)` is true for all six now. Pass the app's own
language. An app that isn't translated yet goes on passing English, or its chat would speak another language than the rest of it. Each
translation was read a second time by somebody who hadn't written it, and [`crates/chat-words/tests/pages`](crates/chat-words/tests/pages) has
every sentence beside its English.

**Numbers follow the language:** "4,1 MB" and "1.234,05 $" in German. For that, `money::group_digits` and `rows::fold::thousands` take the
language as their last argument. `words::time_hint` compares the two times itself again, as before 0.32.0. `Language::grouped`, `Language::decimal_mark` and `chat_words::decimal` are new, for numbers that an app writes
itself. A computer whose name is Chinese has no space beside it in a Chinese sentence.

**A few English sentences of the chat are clearer:** a message that wasn't sent because the list of models changed says that it wasn't sent, a
failure without a known reason says so, and rooms and reminders are called that everywhere.

**The history of answers has the phrases that Approvals writes after 0.90.0,** also for what somebody revoked and for a “Don’t allow” that was
taken back. On a row of the permissions, `read_row` can say Approvals' own two sentences as well: that a “Don’t allow” stops it, and that a
computer can revoke it only on itself. An app that calls `read_entry` and `read_row` gets them without a change. Two sentences of Agent
Coordination 0.1.3 are new: a restored Fonso whose chat wasn't in the backup.

### Moving to 0.32.0

**A chat has a language.** Pass `sentences::Language::English` when you make a chat's `Setting`, start a row view, or call a helper that gives chat text on its own. The language is always the last argument. The constants with the names of CortexKit's parts in `module_names` are gone, because they were English words inside sentences: `module_names::plain` and `label` give the names in each language. Only English is ready for the chat now. The chat still gives finished text; draw it without translating it again.

When a language becomes available, make the parts with the new `Setting` before you pass `ViewChange::Language` and those parts to the view. Keep the public row and stretch IDs for navigation. Use the language and stable name from `Held::drawing_key()` in drawing and measurement caches, and keep checking when the row’s contents change.

The English of a chat changes in few places: apostrophes are typographic everywhere, "flow" is "automation" (an older summary keeps its word), one question is "1 question" and one post "1 post", and "Checking on" or "Waiting for" without a thing says "a command". [`crates/chat-words/tests/pages/en.txt`](crates/chat-words/tests/pages/en.txt) has every sentence of a chat in each of its forms.

**The system's window at a check says the card in the person's language, too.** `approval_words::check` takes the reading of the page,
as `approval_words::page` does, in the place of `Page::what`. `CheckTitle::App` is then also the card's own question, if it can be read.

**The questions of “Verify it’s you” that Connected Devices asks can be read in all six languages:** who gets what on which computer, before the person says yes.

**An entry in the history of answers can be read in the person's language:** `card_words::read_entry`, for a computer whose Approvals sends `words` with an entry.
An entry without them, or with one that can't be read, is shown as it came, in English. The 85 phrases for it have their words in all six languages.

**The rows of Service Connections on the page of the permissions can be read in all six languages:** what each Fonso may do without asking, and what it may never do. `card_words::read_row` gives them as soon as the rows have `words`; an app changes nothing.

**What the "no" of a settings card does is read by its code** (`declineDoes`), where the computer sends one, and by its three English texts otherwise. `NoDoes` stays as it is.

**A chat says when it waits until earlier spending is added up** (`spending_unsettled`): half a minute at most, no limit, nothing to do. If that took too long, the end reads like that of any spending check that failed. `LastRun::at_unsettled_spending` and `is_spending_unchecked` are new.

**A message that was refused because its chat's folder is gone names the folder,** if the computer did: `QueuedSend::path` and `Unsent::path` are new. If you build one of them by hand, name the field.

**The line of an accepted settings file** says that it's accepted as it is now. It no longer says that somebody changed it by hand, because a Fonso can have done that, too.

### Moving to 0.31.0

**An approval page and its list row can show the card's own words in the person's language.** Give
`approval_words::page(&reading, &app)` the reading from `Approval::reading()` rather than a bare `Page`.
`phone_approval::glance` now gives a reading, too; pass it to `approval_words::glance(&reading, &app)`.
The readings keep the typed view and its source together. Use `reading.page()` or `reading.glance()` for the typed view;
`Approval::page()` still gives just the page. A reading's `served()` is for display, not for deciding what a tap does.

A `CardText` now has `text` and `at`. When `at` is `At::Card(path)`, look up that path in the result's `card` with `get(path)`.
Draw `CardWording::Ours` as its paragraphs and their sentence pieces, with the supplied language. Keep `CardWording::AsWritten`
and `At::AsWritten` as they stand, set apart without claiming a language for them. If `card` is `None`, show the page or row's
own sentences from `CardText::text`, marked as English for the screen reader. Keep the app's own sentences in their own language.

What a request for paid media makes stands in its closed scope. Its words are those of the row in the card's own list that says the same.
Without them the app's question quotes the English.

Keep the original page for tap versions, choices, and what can be pressed. A new set of filed `words` invalidates an old tap,
even if the English is unchanged. When the person switches the app's language, redraw and start **“Scroll down to allow”** again:
don't carry over the scroll position or let a previous scroll satisfy the prompt in the new language. History keeps the English as filed.

**The cards of Browser and Computer Use can be read in all six languages:** websites, apps, the mouse and the keyboard, logins, emails with Apple Mail and abilities. An app that calls `card_words::read` gets them without any change of its own, as soon as the cards name their phrases.

**The rows of Agent Coordination on the page of the permissions can be read in all six languages:** whether a module may work in your chats, why an allowed one isn’t used, and what that means for the chats.

**The question of “Verify it’s you” can be shown in the person’s language.** `card_words::read_beside` takes the question, the `words` beside it, the module that asks and the computer. It gives them only if their English is the question letter for letter; otherwise show the question as it came. What is signed stays the question.

**What a “Don’t allow” for all computers forbids can be said in all six languages:** the line of such a rule on the page of the permissions, which `card_words::read_row` gives as `forbids()`. What is forbidden stays an English verb in it, such as “send email”, because the signed text has no other word.

### Moving to 0.30.0

**A row on the page of the permissions can be shown in the person’s language.** `card_words::read_row` takes the row as the computer gave it, the part of CortexKit that keeps the permission and the computer it’s on, and gives every text of the row, or nothing. Where it gives nothing, show the English as it came, with its language for a screen reader. It is only for showing: what a press revokes, and whether two computers have the same permission, is decided by the row itself, never by its words. The rows of the Agent Foundational Toolkit are the first ones, in six languages.

**People read “automation” everywhere, no longer “flow”.** Six English sentences on the page of an approval change, such as “Install the automation “…”?”. The translations said it already. Names in the interface, codes and ids stay. An app that compares one of these sentences in a test changes it there. The words of the chat follow in the next version.

### Moving to 0.29.0

**The clearer cards of Approvals 0.90.0 can be read in all six languages.** An app that calls `card-words::read` gets them without any change of its own, and cards of the older version read as before. A button for a worker begins with its end ("Until this worker ends, allow …"), one for a folder says "everything in …", and the one for programs says that they run outside the sandbox.

**The cards of Agent Foundational Toolkit have words in all six languages, too:** a saved Git sign-in, an SSH key, a password for the administrator, and the reasons on cards about files, folders and commands. `card-words::read` gives them as soon as the cards name their phrases; an app changes nothing.

**The cards of Service Connections as its version 0.1.6 has them,** also in six languages: what is sent is shown or said not to be shown whole, and "this tool" instead of "this".

**A box beside a signed request stands only where a yes can follow.** Before, a page could offer a choice for something that had ended or that this device can't sign.

**The page of changed settings says from the beginning why it asks again,** also to somebody who approved it on another device, and it says when a setting really counts that a part of CortexKit holds back until it starts anew.

`SignsFor::names_the_pairing` in `phone-signed` is new, for an app that has a second key which vaults know by the pairing. An app with one key ignores it.

Two questions of the CortexKit service at “Verify it’s you” say all that a yes gives: a permission for 30 minutes covers changed settings, too, and the settings file counts as it is at the moment of the yes.

New causes: Agent Coordination says when a program is too old for a task, and when nothing starts because spending limits can’t be checked. AI Model Routing says no more than it can know about an account.

**The approval page was read a second time in all five translations,** by somebody who hadn’t written them, and six English sentences are clearer. The advice from 0.28.0 stays: an app passes English for this page until a person who speaks the language has read the sentences that protect somebody.

### Moving to 0.28.0

**The page of an approval is there in all six languages.** Pass the app's language as before; nothing else changes. **Don't switch a language on for
people yet:** a person who speaks it reads the sentences that protect somebody first, and the first five translations are read a second time at the
moment. Until then an app passes English for this page.

A list of names in Chinese has a space beside Latin letters now: "studio 和 laptop". Some English sentences of the page are clearer: "The worker’s task: “…”", "All Fonsos", "… may not know it yet" where the way to the Fonso wasn't confirmed.

**A refused key isn't a missing sign-in.** The line of a reply that waits, and that of a queued message with the same wait, says "The provider refused the key. Check it in Sign-ins & keys." `PersonAction` has `cause` for it. A message *behind* such a reply can't tell the two apart: its line says "until its sign-in or key works again", and an app that has its own words for `PausedBy::SignIn` should say something that is true for both, too.

### Moving to 0.27.0

Approval pages use the same drawing types as errors, cards and notices. The page's fields are unchanged; switch its drawing code to `sentences`:

| Before | Now |
|---|---|
| `approval_words::Language` | `sentences::Language`, including for `App::language` |
| `approval_words::Sentence::parts` | `sentences::Sentence::pieces`, with the language the app actually got in `Sentence::language` |
| `approval_words::Part` | `sentences::Piece`: `Quoted` is `Quote`, and `Number` is `Count` |
| `approval_words::Whose` | `sentences::Of` and the separate `id` on `Piece::Name`; a former `Plain` address is a name of `Of::Address` |
| `approval_words::Moment::At` | `sentences::Piece::Time` with `TimeForm::Moment`, on the ordinary clock |
| `approval_words::Moment::Left` | `sentences::Piece::Countdown { until }`, on the app's steady clock |
| `approval_words::Part::Money` | `sentences::Piece::Money { nanos, currency }`; write at least two decimal digits and through the last nonzero digit |
| `approval_words::Key` | No drawing key; use the original approval page for decisions, not the words |

Pass the app's language to `approval_words::changed_by(by, language)` when showing who changed a setting outside an approval. Don't pass
translated app text off as a card's own label. The page's English lives in [its Fluent files](crates/approval-words/words). Until all of a
language's approval sentences are there, the whole page is in English.

**A spending check that can't answer is not a reached limit.** The reply waits without a limit card. Use `LastRun::spend_check_next_change(now)` to redraw its line when the wait reaches a minute or the deadline passes. A queued send waiting for its own check says when the runner gives up; one behind a paused reply waits for that reply instead.
If the chat opens or returns to the foreground after a minute, draw the longer line at once; the next change is only a deadline that is still ahead.

In `chat-outbox`, `PausedBy::SpendCheck` is a pause without an end, `ForNow::SpendCheck` is a direct refusal the outbox tries again, and `Why::SpendCheckUnavailable` means the words weren't delivered. Use `transcript::SPEND_CHECK_UNSENT` for that stop and offer “Send again” when the outbox permits it. If the computer recorded `not_delivered` under the message's id, the outbox uses a new id; the old id would only return that same refusal. If the words reached the chat and only the run ended, show the run's stopped line without offering to resend or edit the words.

**The German, Spanish, French and Chinese sentences were read a second time,** by somebody who hadn't written them. Many are clearer now, above all those about what a permission allows and for how long. Some English ones could be read in two ways and say now which one, whose and how far. No code, value or step of a cause has changed or gone.

New causes: AI Model Routing says why it can't see the sign-ins or the limits, and what `ck doctor` finds in its files. Service Connections has `bot_home_unknown` and `damaged_backup`.

### Moving to 0.26.0

The list of AI Model Routing has 13 causes more: why no account could be used. Two of them, `caller_not_allowed` and `requested_speed_unavailable`, come without “Try again”, and so do `model_retired` and `effort_not_available` of Model Runner now.

`quota_exhausted` of AI Model Routing speaks of the limit for a model and not of the whole plan, because one family of models can be used up while the plan has a lot left.

`computer_starts_nothing` of Agent Coordination has a command now: the one that keeps a replaced computer as a new one.

`provider_company` gives the name for the button that opens `provider_page`: “Open Anthropic”.

**The CortexKit service asks “Verify it’s you” in the person’s language:** 19 questions, from restarting a part to turning off Settings protection. `cause_words::system_reason` and `system_question` read them, with `subc` as the module that filed them. What will happen comes first, and who wants it comes last. If a value doesn’t fit, for example a part that somebody else made or a path with a quotation mark, the result is `None`: show the filed English, whole.

The first form of a system reason follows what macOS really writes in front of it. That changes how it is written in Turkish and German ([how](docs/words.md#phrases)), so an app with phrases of its own looks at those two.

The list of AI Model Routing also says why there’s no model to choose from: `model_list_pending`, `program_missing`, `program_disabled`, `model_choice_disabled`, `no_matching_login`.

The list of AI Model Routing has three causes more: `runner_update_needed` and `spending_tracker_update_needed` lead to the updates, and `spending_placement_changed` comes without “Try again”. `catalog_withdrawn` leads to the updates now, too.

`undelivered` of `cortexkit-restore` can say who hasn’t received something yet: `module` or `to_computer`. The place where it waits is still the computer that the app gives in `Asked::on`.

**The page of changed settings says who changed them.** `ChangeRow::changed_by` in `phone-approval` has the Fonsos, workers and quick sessions
that the computer knows of, and `ChangeWords::changed_by` in `approval-words` their sentences, one for each in the same order, so a face can
stand beside it. Draw them below the values, and always draw `others`, too: it says that the names alone aren't the whole story. A place
that lists changed settings without a card, such as the page on the computer itself, asks `approval_words::changed_by`.

**On the card for a project's own file, the "no" leaves the file as it is.** `Signed::no_does` says so, the two buttons have other words, and
`SettingsWords::no_note` belongs right above them. Nobody signs what the computer writes on these buttons, so none of its texts gets
there: the app says the same in its own words, and with a text that it doesn't know the "no" is just "Decline".

### Moving to 0.25.0

**The cards of Service Connections can be read in all six languages:** what a tool may do in the person's own accounts, an email before it's sent, a permission that is missing at Google or Slack, and what a new plugin brings. An app that calls `card-words::read` gets them without any change of its own. A card for installing plugins stays English until whoever files it says `"as_written"` for the names in its lists.

The button that lasts says "use this tool" in the five translations, where the English has "do this". The yes is for the tool, whatever it sends later, and not only for what the card shows.

A sentence about bringing data back speaks only of its own part of CortexKit, because other parts may be back already. Where the check of an installation left out a database that was in use, the command is `ck doctor --full` now: it asks, stops the part, checks its database and starts it again.

The list of AI Model Routing has 19 causes more: why no model could be chosen for a message, a worker or an automation. Five of them come without
“Try again”, because the same request would end in the same way: `effort_unavailable`, `model_choice_invalid`, `model_retired`, `prompt_too_large`
and `task_not_allowed`.

**A notice can speak the person’s language.** `card_words::read_notice` takes a row of the list or an opened alert, the module that wrote it (`"prefrontal"` for Agent Coordination), the computer that **sent** it, and the app’s `Reader`. On a phone that’s `on_computer(name, id, language)`; `Where::Here` is only for an app on that very computer. On `None`, show title and body as they came, as English. It gives words in English, too, if another computer sent the notice, because the filed text says “this computer”. Set apart what isn’t ours: `Text::AsWritten`, and each paragraph with `is_written()`.

`card_words::CardWords` is `Words` now, because notices have it, too. `cause_words::phrase` takes the computer as its third argument, and `None` for a card. `sentences_build::Phrase` has the new field `derived`.

**The cards and notices of Agent Coordination have their words in all six languages:** modules in chats, hiring and retiring, and everything it puts in the bell. On a card and in a notice, a part of CortexKit is called by its name in the person’s language if the sender filed our English name for that very id.

**A phrase with `as: "system_reason"` has a second form, `.alone`,** and a build stops without it. `cause_words::system_question` (also in `card_words`) reads it for a window in which the text stands by itself: Windows Hello, and polkit on Linux. macOS puts the text into a sentence of its own, so it still takes `system_reason`, and only the English of that one is compared with the English that came along. Neither form has more than 120 characters beside its values. If the whole is still too long for a system, show the filed English and don't cut it. [How to write it](docs/words.md#phrases).

**The cards that Approvals writes itself speak all six languages:** a Fonso, a worker or a quick session wants to read or change a file or to run a command, macOS keeps a folder closed, or a command would run outside the sandbox. `card_words::read` takes `tool_permission`, `macos_permission` and `sandbox_escape` now. On the last one, `Words::command_note()` is the text of `commandNote`. The command, its folder, the paths and the reason of the asker have no words: draw them from the card, as they are. `Words::differences` gives every text that differs from its filed English, and `cause-check --notices` proves recorded notices with it.

### Moving to 0.24.0

**A part of CortexKit that this version doesn’t know is “Unnamed service” on an approval’s page**, in the middle of a sentence as well as at its beginning. It stands like a name, so no language has to bend it. The key
`part_of_other_first` is gone.

**The Spending Tracker's cards, and the card of a computer that is back in the account, can be read in all six languages.** Their words are in `cause-words` now. An app that calls `card-words::read` gets them without any change of its own.

The list of AI Model Routing has 14 causes more: its start, its list of models, its sign-ins and keys, its settings, and keys that it isn’t
allowed to see. The last one, `keys_withheld`, has no button, because it can be allowed only in the settings on that computer.

In the list of `ck`, five causes call the main computer `main_computer` now, and their sentences can name the computer that they’re about,
too. More of its causes have a command: to start CortexKit again, to undo an update, or to run the setup again.

### Moving to 0.23.0

**An approval card can speak the person’s language.** `card-words::read` takes the served card, the filing module's id and the app's `Reader`. Draw all `Text::Ours` from the pieces it gives, and keep `Text::AsWritten` in the card's own words, set apart. On `None`, show the whole card as it came, marked English for the screen reader. Do not mix the card's filed English with partial translations. The reader does not decide what an option allows; use the option's `id` and `effect` as before. Use the system's language for a `system_reason`.

`causes.json` can now have `phrases` beside `causes`. `cause_words::tell` still reads only causes. The [translator guide](docs/words.md#phrases) describes the extra phrase checks, and the [owner's check](crates/cause-check/README.md#prove-the-english-of-approval-cards) compares rendered English with recorded cards.

A match over `sentences::Kind` needs `Choices` now, for an ordered set of words. A match over `sentences_build::Schema` needs `WithPhrases`.

Four lists are new, from libraries that several parts share: `cortexkit-store` (why a part can't use its database), `cortexkit-tls` (certificates and proxies), `cortexkit-doctor` (why the check of an installation left out a database) and `cortexkit-restore` (why the data of a part wasn't brought back from a backup). The lists of the Credential Vault, Automations and the Spending Tracker have ten codes more, for what a restore leaves to the person.

A match over `cause_words::Step` needs `OpenAutomations` now: the page with the person’s automations, where a restore has left some of them paused.

### Moving to 0.22.0

`cause_words::Told` has a new field, `page`: where a button for `Step::OpenProvider` leads. The addresses stand in this crate, and somebody has
opened each of them. **For a provider without one there's no such step any more,** so an app never has a button that leads nowhere.
`provider_page` gives the same address for a button that isn't about a cause.

One list is new: `ck` (setup, updates, joining computers, the check of an installation), with 279 causes, and the CortexKit service has two more.

### Moving to 0.21.0

`phone_approval::Event::Signed` has a third value, the moment at which the device has checked the person for the signature, on the steady
clock, like `Event::Checked`. **Take it where the prompt ends,** not where the signature reaches the rules. An app that is stopped right after
the check would otherwise send a yes minutes later, for whoever has the device then. After ten seconds it's too late: the page is open again with the
ticks as they were, and says “Nothing was approved. Verifying it’s you didn’t complete.” A moment in the future counts as too late, too, now also for `Event::Checked`.

`Event::AppProof` can be said at any time, also while no card is open, and once is enough until it changes. So say it when a computer's list
arrives. Before, it was forgotten unless its card was open.

A command outside the sandbox from a computer with an older version, whose card says nothing about a check, takes one now. The person may have
chosen it there.

What was typed into a sealed field is gone when somebody else asks for it, also if nothing else on the card has changed.

### Moving to 0.20.0

`chat_outbox::Why` has one more: `NotChecked`. A part of CortexKit has to check each message before the Fonso gets it, and couldn't. The message
surely never arrived, so it can be sent again: under the same id if it was refused at once, with a new one if its computer had kept it for a
while. The words are “Couldn’t be sent” and “A part of CortexKit couldn’t check your message.” **Don't say that the part has stopped,** because
the computer doesn't say why. When that happens to a message that the Fonso's turn has begun with, the chat says “No answer: a part of CortexKit
couldn’t check your message.” by itself, and there's nothing to send again.

Automations has one cause more, `worker_needs_native_program`, and three of Service Connections say more exactly what doesn't work
or which plugin has the name.

The card for paid images and video says “Why you’re asked” (it was “Asked by”, and what follows is a limit or a setting, not somebody) and
“Decline” (it was “Deny”), like every other card.

### Moving to 0.19.0

One list is new: `prefrontal` (Agent Coordination), with 250 causes: tasks, questions, rooms, hiring, personas, imports, and the change of the
program that runs a Fonso's chat.

`cause_words::Step` has two more: `OpenFonsos`, to wake the Fonsos that are asleep after a restore, and `RepairRoom`, for the room that a refused
request was about. **A `match` over the steps needs them.** An app that has no page for one of them shows the sentence without a button.

### Moving to 0.18.0

`cause_words::Asked` has `same_again`: whether exactly this request can go out once more and is never done twice, because it has an id that the
part still knows. Then `Told::can_try_again` is true also where nobody knows what became of the first one, and `Told::doubt` says that it's
safe. **Say `true` only for as long as the part's own contract does.** Usage Limits says 24 hours after the press for a saved reset. An app that
never sends the same request again says `false`, and nothing changes.

`Told::can_try_again` can be false now although nothing was started: some causes stay as they are, however often somebody tries, such as
`reset_not_on_plan` of Usage Limits. Most lists have some, in their `no_retry.json`: what doesn't exist any more, what a version, a plan or a rule
doesn't allow, and what is too large.

One list is new: `callosum` (Connected Devices).

In `alfonso-chat`, a sample of a chat whose reply numbers only some of its parts shows them by their place in the reply. Before, two of them could
stand on one place.

### Moving to 0.17.0

`cause_words::Told` has `about` beside `step`: the id of the part of CortexKit that the button is for. **Restart `about`, not `module`,** and open its
settings. The CortexKit service says that another part has stopped, so the cause is the service's own and the button isn't. No cause offers to
restart the service itself.

Three lists are new: `subc` (the CortexKit service itself), `magic-context` (Context and Memory Manager) and `cerebellum` (Browser and
Computer Use).

`cause_words::Told` and `sentences::Said` have `link`: the address of a web page that helps, or `None`. It's one fixed address for a code,
the same in every language, and never one that came with a cause. **Show it below the sentence as a button with the words of
`cause_words::link_title` ("Open the page"), and open it in the person's browser.** An app that doesn't do that yet loses nothing but the
way there, because the sentence is complete without it. The first one is `gpu_driver_old` of the Local AI Engine, with NVIDIA's page for drivers.

`Told::command_on` says where a command has to be typed. Hand it to `cause_words::command_title` in place of the computer that the cause is from:
the two differ where only the person can choose the computer.

`sentences-build` takes `.link` beside `.command` ([how to write it](docs/words.md)), also in an app's own files.

### Moving to 0.16.1

Three crates are new: `alfonso-chat`, `alfonso-chat-rows` and `alfonso-chat-facts`. Nothing else changed.

If the app has its own copy of the chat rules, take `alfonso-chat` from the same commit as its other Alfonso Rules dependencies. Remove the
local copies and import `alfonso_chat::{list, rows, words}` and the fact modules directly from `alfonso_chat`; apps do not need to depend on
the two lower crates. Enable `samples` if the app builds a chat from stored messages for a screen without a live connection. Keep the app's
connection and drawing code: pass service replies and events to the chat rules and draw what they return.

### Moving to 0.16.0

No type changed. Two lists are new: `plexus` (Service Connections) and `synapse` (Local AI Engine). In `plexus`, `watched_elsewhere` and
`watching_through_app` are information and no trouble, so draw them without a warning.

Some causes give the button `Step::DownloadModel` now, which none did before: those in `synapse` about a model that isn't on the computer, and
`speech_model_missing` in Voice and Media. An app that has no page for downloading a model shows the words of the cause without a button.
`vault_locked` of Remote Builds has no button any more (it was `Step::UnlockVault`) and has a command instead, because a password doesn't always
help there.

### Moving to 0.15.0

`NoCheck` and `NotHere` have two reasons more, `NoFinger` and `NoSensor`: the device has a screen lock, but its system takes only a fingerprint or
a face for the check. Only Android 10 is like that, so an app for another system never gives them and only has to name them where it lists all
reasons.

`Approval::sealed_may_leave` is `Approval::may_leave` now and holds for every answer, not only for one with something typed. Ask it right before
the bytes of any answer go: while an answer waits for its computer, the card can come to say something else, and the computer takes an answer by
its option's id alone.

### Moving to 0.14.0

`sentences-build` now refuses a sentence that chooses by a computer and has no `[unnamed]` form in **every** language, so in English and
Spanish, too. "Update CortexKit on a computer." can be any computer; "on that computer" can't ([how to write it](docs/words.md)). An app with
sentences of its own adds the form to each of these choices in its English and Spanish files.

Six causes of Remote Builds come without a command now (`Told::command`), because their button does the same thing. An app that has no page
for one of these steps shows only the sentence.

Two lists are new: `llm-runner` (what a message, an answer or a chat can meet) and `thalamus-harness` (agent programs). `llm-runner` is a library
inside of Model Runner and Third-Party Harnesses. The words are found by the module that a cause names, or else by `Asked::module`. So a cause of
that library has to come with `"module": "llm-runner"`, or the app asks with that id. With `broca` or `thalamus-harness` in its place, the person
reads only the general sentence. Where the program has recorded that something continues without the person, the sentence says "This goes on by
itself". Don't write that, or anything like it, below another cause.

### Moving to 0.13.0

`cause_words::Step` has four more: `OpenApprovals`, `SignInToCortexkit`, `UpdateApp` and
`DownloadModel`. **A `match` over the steps needs them.** An app that has no page for one of them shows the sentence without a button.

`sentences-build` refuses a Turkish, German, French or Chinese sentence that chooses by a computer and has no `[unnamed]` form, also in an app's
own files ([why](docs/words.md)).

No cause of Automations comes with `Step::RestartModule` any more, because CortexKit starts it again by itself.

"Try again" and the doubt ("It may have gone through") come only from the **first** cause of an answer: whoever sends the first one knows how it stands
with the whole. `cause_words::tell` gives neither for a later one.

### Moving to 0.12.0

An ordinary card of the Spending Tracker says only "This Alfonso reached its $1.00 daily limit". `phone_approval::What::spending` now has the
ids of the Fonso, the project or the saved key whose limit it is, and `approval_words::Shown::spends_for` one line for each that the app can
name: “For Ada”, the project, “OpenRouter · work”. **Draw these lines right below the card's question.** `approval_words::App` needs `saved` for
that: what the person calls a saved key, by its id. An app that hasn't read the vault's list gives `None`, and the line names only the
service. To have the names, an app can read its projects and the vault's list as soon as `spending` has an id that it doesn't know.

### Moving to 0.11.0

- `phone_signed::DeleteStatement` also reads the vault's third form: a password that is saved for a program on **another** computer. Then
  `computer()` names it and `incarnation()`, now an `Option`, is `None`. A page has to name that computer, because the vault's own one can
  have a password with the same name. Never ask for such a deletion by the name alone.
- `chat_outbox::WaitsFor` has `Restore`: the computer is being brought back from a backup, which can take hours. `NotRun::Restoring` is for an
  app that hears of it before it sends. An ordinary "isn't there" is still `Service`.
- `cause_words::Told` and `sentences::Said` have `command`: a command for a terminal that stands by itself below the sentence, under
  `cause_words::command_title`.

### Moving to 0.5.0

A list on an approval's page can have two layers, for example mail accounts and their mailboxes. `Thing::within` names the thing that a row
lies in, and `Choosing::rows` says how each row is ticked. **Draw the ticks from `rows`, no longer from `chosen`:** a mailbox that is allowed
through its account isn't among the ids chosen. `Thing::title` is the row's name, `detail` its second line, and the sentences below a row come
from `approval-words` (`SectionWords::rows` and `full`). A list without layers has none of that and looks as before, apart from the second line.
`Event::Pick` stays: `on` is what the person wants.

### Moving to 0.4.0

`approval-words` is new here: the sentences for `phone-approval`, so an app that takes both needs none of its own.

`phone_approval::Kind` has `FlowDecision`: Automations asks how an automation goes on, with one button for each way. The card says all of it
in its own words. Before, such a card could only be declined. When it's answered, the page ends with `Ending::Unclear` and the words of the
button, because "Cancel the run" is neither a yes nor a no.

### Moving to 0.3.0

Nothing changed in `phone-signed`. `phone-approval` and `service-answers` are new here.

`approval-words` has the sentences for a media spending card. An app that takes only `phone-approval` must have its own for the card's `Media` facts before it updates —
what is made (output, provider, model), the estimate and what is set aside (never a spending cap), why it asks, which
allowances and limits it would cross and what is left of each, who asks and where (by its own display names, never raw ids),
and that the yes allows this one request once — plus its own labels for the two choices and its own text for the owner
check, because on a readable media card title, prompt, `facts` and `Offer.label` are empty ([media spending cards](crates/phone-approval/src/lib.rs)).
In a list only a card marked as media is read strictly (with `GlanceLine::Unreadable` when it doesn't fit, while its page
offers at most its own `deny`); an unmarked spending card is an ordinary request, giving `GlanceLine::Spending` for
`spend_kind: "limit"` or no `spend_kind` and the card's own question for another `spend_kind` word.

### Moving to 0.2.0

`phone_signed::Row` and `phone_signed::Use` now have a `signs_in` field. Update any struct literals or exhaustive patterns for these types.
For each row or request where it is true, show “Sign in with this login” instead of “Use this secret”. Explain that the Fonso never
sees the password: the computer types it into the sign-in form and presses the sign-in button.

On a signed card, `Lasts::HourFromNow` is an hour from the signature and counts only at the vault; `Lasts::Hour` has a fixed end.
Once the app displays these facts, add `phone_signed::SIGNED_CARD_FEATURES` to its `clientFeatures` alongside the features it already declares.
On an older reader, these cards are decline-only; tell the person that the app needs an update.

## Work on it

`scripts/check.sh` runs what has to be right before a change lands. [CONTRIBUTING.md](CONTRIBUTING.md) has the rest. The licence is [MIT](LICENSE).
