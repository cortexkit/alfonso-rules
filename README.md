# Rules that the Alfonso apps share

[Alfonso](https://cortexkit.io) is the app for your Fonsos, the long-lived AI partners that run on your own computers. There is one for computers, one for [iPhone](https://github.com/cortexkit/alfonso-ios) and one for [Android](https://github.com/cortexkit/alfonso-android). What a computer's answer means, what a yes allows and what may be sent twice has to be the same in all of them. Those rules are here, in Rust. Each app only draws.

> [!NOTE]
> These crates are made for the Alfonso apps. They aren't on crates.io, and a type can change with any commit. An app names one commit and moves on when it wants.

## The crates

| Crate | What it decides | Who uses it |
|---|---|---|
| [`phone-signed`](crates/phone-signed) | Approvals that a phone answers with a signature: what they say as facts, whether they can be allowed, the exact bytes to sign, and the answer | iPhone, Android |
| [`phone-approval`](crates/phone-approval) | The page of one approval: what it shows, what can be tapped, when a yes counts, and what goes to the computer. Also the one line that a list shows about it | Android; iPhone next |
| [`approval-words`](crates/approval-words) | The sentences for all of that: on the page of an approval, in the system's prompt and in a list. It decides nothing | iPhone first |
| [`signed-answers`](crates/signed-answers) | A signed yes on its way: it's kept before it leaves, goes out again with the same bytes as long as nobody knows its end, and the card hears of it only after the vault has granted it. Signed permission records go the same way | Android; the iPhone next |
| [`service-answers`](crates/service-answers) | What the answers of several services have in common: JSON kept byte for byte, how a request stands, what a vault says to a signed yes, and a path that can be shown | `phone-approval`, `signed-answers` |
| [`phone-signed-fakes`](crates/phone-signed-fakes) | Only for tests: a computer that prepares permissions and takes the signed ones, and the recorded cards | the tests of the apps |
| [`phone-approval-fakes`](crates/phone-approval-fakes) | Only for tests: a pretend phone with a clock, invented cards, and the recorded answers for an approval page | the tests of the apps |
| [`chat-outbox`](crates/chat-outbox) | Messages to a Fonso and posts in a room that have to arrive, and only once: what is stored, what is sent when, what is shown, and what a person can still do with a message | computers, Android; the iPhone next |
| [`alfonso-chat`](crates/alfonso-chat) | The state of an open chat: what is held, how a screen follows it, and how the words appear. It also gives apps the rows and facts below. | computers, Android |
| [`alfonso-chat-rows`](crates/chat-rows) | The rows a chat has and the words they show, from its messages and calls | `alfonso-chat` |
| [`alfonso-chat-facts`](crates/chat-facts) | What a chat's records say: messages, calls, activity, limits and time | `alfonso-chat`, `alfonso-chat-rows` |
| [`chat-words`](crates/chat-words) | The app’s own words in a chat: dates and times, waits, steps, folded work and the list | `alfonso-chat` and the chat rule crates |
| [`phone-worker`](crates/phone-worker) | Pausing, resuming and stopping a Fonso's worker: what can be pressed, what a stop would lose, and which answers still count | Android; the iPhone next |
| [`model-change`](crates/model-change) | What a model change costs, when the person can apply it, and the words for the sheet and the waiting row | iPhone, Android, computers |
| [`tick-list`](crates/tick-list) | What a tap does in a list of things to tick, also where a thing lies inside another, as a mailbox in its account | `phone-approval`; the iPhone for its page of abilities |
| [`link-words`](crates/link-words) | Whether a link's words name a site other than the web page its address leads to, so the app asks first | iPhone, Android, computers |
| [`cause-words`](crates/cause-words) | What went wrong in a part of CortexKit, said in the person's language, from the facts that the part has sent | the apps and the command line |
| [`card-words`](crates/card-words) | All the texts an approval card, a notice or a permission carries in the person's language, or none | any Alfonso app that draws approval cards, notices or permissions |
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

### Draw a sentence

`approval-words` gives a `sentences::Sentence`: the app's own words, names, quotes, and values such as numbers, money and times. Draw its
pieces in order and add nothing between them, because spaces and quotation marks are in the app's words already. A name keeps its kind and
id, so a face or symbol can stand beside it. Use the sentence's language to draw numbers and times. Keep all the digits of money that matter,
even for a fraction of a cent. What a card says itself, such as its title or the label of a button, is no sentence of the app. It is drawn
separately, from the card's words or the original text in the page of `phone-approval`. How each recorded card reads as a whole is in
[`tests/pages`](crates/approval-words/tests/pages).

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

**“Now GPT-5.6” marks where a different model starts replying.** An empty attempt, such as a refusal with no reply, does not change the model shown. A tool call counts even without text. Draw the standalone row with `LineTone::Model`; it has no fallback details. Keep passing catalog names through `Outside::model` and notifying the chat when those answers change.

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

**The CortexKit command-line tool (`ck`) explains more restore problems** in six languages, including when a backup needs a recovery key and how to choose which computer to use after a copy or replacement.

**Browser and Computer Use permissions distinguish access to specific sites from access to all public sites.** The email button says who can send future messages and whether that permission applies only on this computer.

**Why a chat isn’t being summarized at the moment** has three reasons, beside the status of its summaries: no AI model can do it (the next entry
says why, in the words of AI Model Routing), the price or the account changed after the check, or the spending of other computers isn’t known.

**A stretch of work says “Managed automations” until the words of Automations have come.** It said “Set 2 reminders” even if a Fonso had only
listed them. Now only a call that sets a reminder counts as one, under the template’s new name, too.

**Two more outcomes for a replacement message.** A change of model before sending is different from an earlier delivery that cannot be confirmed. Neither is a reason to resend the message automatically.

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
