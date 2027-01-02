# Words in every language

This page is for whoever writes a sentence for the apps, or translates one. You don't need to know how to program.

The apps speak English, Turkish, Spanish, German, French and Simplified Chinese. English has every sentence. Where an error has no translation, the person reads that sentence in English. The app’s own words on an approval page are all in one language, or all in English.

## Where the words are

| Folder | What is in it |
|---|---|
| `crates/sentences-build/words/terms` | The names of the parts of CortexKit, such as "Usage Limits". One name for each part and language, the same in every sentence. Also “this phone”, “this iPhone”, “this iPad” and “this computer” for the device that shows the words |
| `crates/cause-words/words/general` | What the app says when it knows only roughly what went wrong |
| `crates/cause-words/words/insula` | The sentences of one part of CortexKit, here Usage Limits. Each part has a folder, called by its id |
| `crates/cause-words/words/names.json` | Which id belongs to which part, the names of providers and programs, and the companies behind providers. They're the same in all languages |
| `crates/approval-words/words/approval`, `signed`, `settings`, `media` and `glance` | The app’s own words on the page, in a system prompt and in the list of approvals |
| `crates/approval-words/words/standing` | What a phone says before the person answers, when a computer doesn't count its approvals yet or not at all |
| `crates/approval-words/words/terms` | The words that the approval page shares across those folders, such as “Unnamed service” and the different ways of saying “this device” |
| `crates/card-words/words/folders` | The app’s own words on a card about a file, where the person chooses for which folder a lasting yes counts |
| `crates/card-words/words/actions` | The names of what a Fonso may do on GitHub or with a saved secret, as they stand on a card that a person signs. The Credential Vault publishes the English, and it's part of what is signed, so it never changes here |
| `crates/settings-words/words/aft` and its neighbors | What the settings of each part are called, the labels of their choices, the headings of a page, and what a safety level means for a setting. The parts publish the English, so it never changes here |
| `crates/package-words/words/catalog`, `install` and `project` | The Catalog and its packages, the review before something is installed or updated, and the page of a project |
| `crates/project-move/words/move` | Moving a project into another workspace: the row on its page, the list, what the move does, and what became of it |
| `crates/mail-page/words/mail` | The Mail page of a Fonso: its addresses, the list to pick from, the rule for one address and the questions before a change |
| `crates/add-computer-page/words/add` | The page on which a person adds a new computer by its code, and the card about it on their other devices |
| `crates/all-computers/words/computers` | The parts of CortexKit on a person’s computers: their versions, what needs attention, which updates are available, and the window that updates several computers one after the other |
| `crates/bot-links/words/links` | The page “Bot links” of a Fonso: its bots on GitHub, Slack, Discord and Telegram, the steps that connect one, who can write to the Fonso, and the questions before something goes |
| `crates/automations-page/words/page` | The phones’ page with everything that Fonsos have set up to run by itself: its headings, how many of a kind need the person, and when the next one comes |
| `crates/chat-words/words/steps` | The titles of steps, what they say while running, and what they count as in a folded stretch |
| `crates/chat-words/words/served` | The phrases for known summaries sent by other parts of CortexKit; `known.json` matches the four original words the service sends to the right phrase |
| `crates/chat-words/words/rows`, `facts`, `list`, and `times` | Other words of the chat: cards, waits and endings, list messages, and clocks and lengths of time |

A folder has one file for each language: `en.ftl`, `tr.ftl`, `es.ftl`, `de.ftl`, `fr.ftl` and `zh-Hans.ftl`. The folder of a part has two more:

- `causes.json` is the list of everything that can go wrong there, with one line about each. The part itself makes this list. Take it unchanged.
- `steps.json` says what the button beside a sentence does, for example `"vault_locked": "unlock_vault"`.

When a newer version of a part no longer sends a cause or a phrase, its new list doesn't have it any more. Older versions still send it, so keep the entry in our `causes.json`, with `"retired": true`, and keep its sentences in every language. That is the only change to a list.

It can also have `no_retry.json`: the codes for which another try never helps, although nothing was started. They get no "Try again".

**A chat step has three forms.** Its title (`_title`) is short enough for a narrow row. The running line (`_now`) tells what the Fonso is doing now. The phrase in a folded stretch (`_did`) tells what the Fonso did, often with a count: “Read 3 files”. Write each form as a whole; the app never changes a verb from one form into another. A name or file can stand in any of the three. Keep it as a value and make the words around it fit. If a file name or a command stands on its own, it is shown as supplied, not translated.

The chat starts with English. A new language needs every chat folder, so one chat does not mix app-written text from different languages. The original words of a person, a Fonso or a service aren't translated. If the chat doesn't recognize the four words of a service summary, it keeps that summary's original English wording.

## What a good sentence is

- **What happened first, then what to do.** What to do stands in `.help`.
- **Short, and for somebody who isn't technical.** No "module", "credential", "operation" or "invalid". Say "the sign-in for Claude has ended" and not "authentication failed".
- **It blames nobody,** and it's true every time. "Maybe something else was pasted" is better than a guess that sounds sure.
- **It's whole.** Never build a sentence from halves. If two forms differ, write both.
- **A name doesn't change its form.** Nobody can put an ending on "studio" or "Claude Code". So build the sentence around the name: in Turkish "studio bilgisayarında" and not "studio'da", in German "Einstellung in model.json" and not "model.jsons Einstellung".
- **A time stands where any time can stand.** The app writes "14:05" today and a date with a time on other days. "Prochaine lecture : …" works with both, "à 14:05" doesn't.
- **A length of time stands in its basic form.** The app writes "2 hours" or "3 days" and never changes the ending. Where the language changes words by their place, say it so that this form is right: "Das dauert schon 3 Tage", not "seit 3 Tage".
- **A count of zero doesn't mean that there is nothing.** A cause is only sent when it's true, so a zero says that nobody has counted. If the language needs a form for it, it says "some", never "none".
- **The same word for the same thing.** The names of the parts, and words such as "saved key", have one translation.
- **"This goes on by itself" is a promise.** People wait because of it. It stands only where the program has recorded that it goes on without them, each language has one form for it, and no other sentence sounds like it. "It’s tried again by itself" is something else, so it has other words. The test `goes_on.rs` has the form of each language.
- **How the app addresses the person:** "du" in German, "vous" in French, "tú" in Spanish, "siz" in Turkish, "你" in Chinese.
- **What stays as it is:** CortexKit, Alfonso, Fonso, names such as Claude, and ids. A command for a terminal has a line of its own, as `.command`.

## How a sentence is written

The files are written in [Fluent](https://projectfluent.org/fluent/guide/). This is all that they may have.

**A sentence** has an id, and beside it may stand a short form for small places and what to do. Each stands on one line. A line that begins with `#` explains it to translators.

```
# Two keys are saved for one provider, and only one can be read.
two_keys_stored = Two keys are saved for one provider.
    .short = Two keys
    .help = Remove the one that you don’t use.
```

A translation has the same parts as the English. If a form of a cause is missing, all forms of that cause come in English. A missing form of an app sentence stops the build.

**The name of a setting** can have a `.description`, a longer text about what it does. Only the folders of `crates/settings-words` have it. A translation can lack it: then the name is translated and the description comes in English.

**A command for a terminal** stands by itself in `.command`, so that an app can show it as something to copy. `.help` says what the command does and doesn't name it. The app writes "In a terminal on this computer:" above it, or the name of the other computer.

```
bus_unreachable = Your computers can’t reach each other.
    .help = If this continues, let CortexKit check itself.
    .command = ck doctor
```

A command is one line in plain characters and has no values. It's the same in every language, so it stands only in `en.ftl`. Use one only if there's no other way, because nobody can run it on a phone.

**The address of a web page** that helps stands in `.link`. `.help` says what the person does there and doesn't show the address. The app puts a button with "Open the page" below the sentence. Only the support page is different: "Ask for help at cortexkit.io/support." shows its address and has the link, too, because somebody may want to read it out or type it on another device.

```
driver_old = The driver of this graphics card is too old.
    .help = Install a newer one.
    .link = https://www.nvidia.com/drivers
```

A link is a whole address with `https://`, in plain characters and without values. Like a command it stands only in `en.ftl` and is the same in every language. Take an address that lasts, best the first page about the thing, because a sentence stays in an app for months.

**A value** is what differs each time. The list says which ones there are.

```
key_refused = { $provider } doesn’t accept this key.
```

**A form for each number.** `[one]` and `[many]` are the words that the language has for it, `[2]` is exactly two, and `*[other]` is everything else. An exact number wins.

```
keys = { $count ->
    [2] Two keys are saved.
    [one] One key is saved.
   *[other] { $count } keys are saved.
}
```

| Language | `[one]` | `[many]` |
|---|---|---|
| English, German, Turkish | 1 | |
| Spanish | 1 | whole millions: "1 000 000 de claves" |
| French | 0 and 1 | whole millions: "1 000 000 de clés" |
| Chinese | | |

A list of names counts, too: `{ $files -> [one] { $files } has changed. *[other] { $files } have changed. }`

A name can carry a mark, as in “studio · ab12”, so that two computers with the same name can be told apart. The mark stays with the name wherever it stands. A workspace and a plugin can have names and pictures, too. An address, path or version written in plain characters stands in its own piece.

**A form for a value that can be missing.** Where the list says `optional`, the sentence has to work without the value.

```
setting = { $setting ->
    [missing] A setting is missing.
   *[other] The setting { $setting } is missing.
}
```

**A form for each word of a choice.** The words are in the list. They're for programs, so a sentence never shows them.

Some words have a dot, such as `events.edit`. Fluent allows none in the name of a form, so write an underscore there: `[events_edit]`.

In a phrase, a word can have the name of a value that can be missing, such as `[address]` and `$address`. Then the value is there with this word, and its form shows it without a choice of its own. If a program sends the word without the value all the same, or the value with another word, the phrase isn't said at all, and the card keeps its English.

```
gone = { $why ->
    [ended] The sign-in has ended.
    [revoked] You took the sign-in back.
   *[other] The sign-in is gone.
}
```

**A set of words (`choices`).** In `WORDS($permissions, -example-permission)`, the term gives the words in the order they came. They are joined like names, with “and 3 more” if the list was cut. Write the term in the module's `terms` folder. Each language needs exactly the listed words; use another term if a different form fits another sentence. A term of this kind has no nested choice or other value.

```
-example-permission = { $word ->
    [read_mail] read mail
    [send_mail] send mail
   *[delete_mail] delete mail
}
```

**The computer that it's about.** Every cause can use `{ $computer }`, and then it has a form for this very computer and one for a computer whose name the app doesn't know.

```
start = { $computer ->
    [here] Start it on this computer.
    [unnamed] Start it on that computer.
   *[other] Start it on { $computer }.
}
```

**The company behind a provider.** Every sentence with a `{ $provider }` can also use `{ $company }`. Say the company where it *does* something, and the provider for the person's own things there:

```
answer_missing = { $company } didn’t answer, so the sign-in for { $provider } wasn’t checked.
```

For Claude that reads "Anthropic didn’t answer, so the sign-in for Claude wasn’t checked." Where nobody has written down a company, the provider's name stands in both places.

**Something without a name.** If the app doesn't know the name of a Fonso (one of the person's long-lived AI partners), a computer or a project, it says "a Fonso", "a computer" or "a project" by itself. Where that doesn't fit the grammar, write a form for it.

```
in_project = { $project ->
    [unnamed] Die Antwort in einem Projekt fehlt.
   *[other] Die Antwort in { $project } fehlt.
}
```

A choice over a computer always has this form, in every language. "Update CortexKit on a computer." can be any computer. And in most languages "a computer" doesn't even fit everywhere where a name does: "studio bilgisayarında" but "bir bilgisayarda", "auf studio" but "auf einem Computer", "de studio" but "d’un ordinateur". Chinese puts spaces around a foreign name, "在 studio 上", and none around its own words, "在那台电脑上". Where a name or other words of the app stand in the place of a value, such as “这部 iPhone” or a list that was cut, that space is set by itself, so write it as for a foreign name. A test reads all recorded Chinese pages for spaces that are missing or too many. Say "a computer" where the sentence mentions it for the first time, and "that computer" or "the computer" afterwards, or where it's the one that the page is about.

```
start_there = { $computer ->
    [here] Bu bilgisayarda başlatın.
    [unnamed] O bilgisayarda başlatın.
   *[other] { $computer } bilgisayarında başlatın.
}
```

**A moment** is `{ $at }`, only its day is `{ DAY($at) }`, and how long it is until then is `{ LEFT($at) }`. `{ NUMBER($count) }` is the same as `{ $count }`.

```
over = It ends on { DAY($at) }, that is in { LEFT($at) }.
```

**A countdown for an approval** is `{ COUNTDOWN($until) }`. The device’s date and time can change without giving somebody more or less time to answer. Use the same function that the English has.

**Money** keeps at least two digits after the decimal mark, and every digit up to the last one that isn’t zero. A request can cost less than a cent.

**The name of a part of CortexKit** is a term, with a hyphen. Terms stand only in their own folder. One can have several forms if the language needs them; the star marks the usual one.

```
-usage-limits = { $case ->
   *[nominative] Nutzungslimits
    [genitive] Nutzungslimits’
}

locked = { -usage-limits } waits.
because = Because of { -usage-limits(case: "genitive") } rules.
```

**Words from outside,** such as a provider's own message, stand between the language's quotation marks: `{ $provider } says: “{ $said }”`. If no sentence uses them, the app shows them below as a quote.

**A list of quotes** already has the language’s marks and joining words: “A”, “B” and “C”. A longer list may be cut: “A”, “B” and 3 more. Don’t write another pair of marks around a list.

**Marks and spaces**

| Language | Quotes | Inside of a quote |
|---|---|---|
| English, Turkish, Chinese | “…” | ‘…’ |
| German | „…“ | ‚…‘ |
| Spanish | «…» | “…” |
| French | « … » | “…” |

An apostrophe is `’`. French has the narrow space U+202F before `;`, `!`, `?` and inside of « », and the space U+00A0 before a colon. If you can't type them, copy them from a line that has them.

In German, Spanish, French and Chinese the name of a part stands between quotation marks, because it's an ordinary word there: „Nutzungslimits“ hat ein Problem. These marks belong to the language and not to the name, so write them into the sentence and never into the list of names.

## Phrases

The list can also have `phrases`: texts such as the question, facts and buttons of an approval, or the title and body of a notice. They go in the same files as causes. The `as` in the list says how the text is used. Write a title or a label without a final full stop; a title can ask a question. A value answers the label beside it. A button is an action, not the name of the action. A sentence stands on its own. A system reason has two forms, which the next part explains.

**A system reason** says what a yes allows, in the window in which a computer itself asks "Verify it's you". Such a window shows it in one of two ways, so it has two forms:

- The first form fits into a sentence of the system, as on macOS: "CortexKit is trying to **allow the change of 3 settings**." It begins small and has no full stop. Its form follows what macOS writes in front of it, which the table below has.
- `.alone`, on the line below, stands there by itself, as in Windows Hello and on Linux: "Allow the change of 3 settings?" It's a short question, like the title of a card, and doesn't say that CortexKit asks.

| Language | What macOS writes | So the first form is |
|---|---|---|
| English | CortexKit is trying to … | send a message |
| Turkish | CortexKit şu işlemi yapmaya çalışıyor: … | bir mesaj göndermek. Not "gönderme", which can also be read as "don't send" |
| Spanish | La app CortexKit está intentando … | enviar un mensaje |
| German | „CortexKit“ möchte … | eine Nachricht senden, without "zu" |
| French | « CortexKit » souhaite … | envoyer un message |
| Simplified Chinese | CortexKit正在尝试… | 发送一条消息 |

**If somebody else can be the one who wants it, what will happen comes first, and who wants it comes last, in a sentence of its own.** In `.alone` the question mark stands behind what will happen: "Restart Usage Limits? Requested by the program “~/bin/helper”." Anybody can choose the path of a program, so it stands between quotation marks, and its value is a `quote`: one that has such a mark itself isn't read, and the question stays in English. If nobody knows who wants it, the sentence is a warning.

Only a phrase with `as: "system_reason"` has `.alone`, and it needs it in English and in each translation. Both forms use the same values, and a time in the same form. Such a window is small, so each form has at most 120 characters without its values. Where a choice has several branches, the longest one counts.

The title of a notice also stands alone on a locked phone and is cut after about 40 characters, so what happened, and to whom, comes first. In English it's a sentence with a full stop; the other languages write it without one, as a headline. The body below it can lean on the title, but not with a word whose gender depends on a name.

| `as` | English | Turkish | Spanish | German | French | Simplified Chinese |
|---|---|---|---|---|---|---|
| `title` | Allow access? | Erişime izin verilsin mi? | ¿Permitir el acceso? | Zugriff erlauben? | Autoriser l’accès ? | 允许访问吗？ |
| `label` | Access | Erişim | Acceso | Zugriff | Accès | 访问权限 |
| `value` | Until you revoke it | Siz geri alana kadar | Hasta que lo revoques | Bis du ihn widerrufst | Jusqu’à ce que vous le révoquiez | 直到你撤销为止 |
| `button` | Allow | İzin ver | Permitir | Erlauben | Autoriser | 允许 |
| `sentence` | The request is ready. | İstek hazır. | La solicitud está lista. | Die Anfrage ist bereit. | La demande est prête. | 请求已就绪。 |
| `system_reason` | send a message | bir mesaj göndermek | enviar un mensaje | eine Nachricht senden | envoyer un message | 发送一条消息 |
| `system_reason`, `.alone` | Send a message? | Bir mesaj gönderilsin mi? | ¿Enviar un mensaje? | Eine Nachricht senden? | Envoyer un message ? | 发送一条消息吗？ |

Every form in every language must use each required value, including in `.short` and `.alone`. For a `choice`, choosing by the value counts: write one branch for each listed word and put the `*` on one of those branches, not on a catch-all. For a count, show the number unless the branch is for an exact number, such as `[1]`. `[one]` is not exact. Use a time in the same form as English: a moment, `DAY` or `LEFT`. A phrase has no `.help`, `.command`, `.link` or step.

A notice can use `{ $computer }`, the computer that sent it, in the three forms above, because the person may read it on a phone. Where English chooses by the computer, each translation has to do it, too. A card can't use it: it names a computer by a value of its own. `{ $company }` works in both, and counts as using the provider.

If the reader cannot show every text of a card or a notice, all of it stays English. That includes optional values sent by the filer but not used by the translation.

## What stops a build

You get all messages at once, each with its file and line. Only a list that breaks its own rules gives its first mistake and no other:

- an English sentence that is missing, or a sentence that the list doesn't have
- a value, a term, a form of a term or a word of a choice that doesn't exist
- a value that can be missing, outside of a choice with `[missing]` and, in a phrase, of the form for the word of its name
- `{ $computer }` outside of a choice with `[here]`
- a translated phrase that doesn't choose by the computer where English does
- a system reason without `.alone`, in English or in a translation, and `.alone` anywhere else
- a value that only one form of a system reason uses, or a form of it with more than 120 characters beside its values
- a choice over a computer without `[unnamed]`
- a translation that uses a value or has a part that the English doesn't have
- a command in another file than `en.ftl`, one with a value, a second line or a typographic mark, or one without a `.help`
- a link in another file than `en.ftl`, one without `https://` or without a `.help`, and one with a value, a space, or a character that isn't ASCII or that nobody sees
- a choice without `*[other]`, unless it’s a shared or listed choice with a form for each word, or with the plural word of another language
- a sentence inside of a sentence, or anything else of Fluent that isn't on this page
- quotation marks of another language, words from outside without them, or a mark without its partner (`›` with a space on both sides is no mark: it leads through folders, as in "Pictures › Alfonso")
- a space at an end, two spaces, a line break or a character that nobody sees
- a step or a part of CortexKit that doesn't exist
- a `.description` in another folder than those of the settings, or one that the English doesn't have
- a published text of a setting without a sentence, a sentence for a setting that isn't published, and English that isn't exactly the published one

A missing translation of a cause doesn't stop the build. `scripts/translations.sh` counts the sentences of each language and names the missing ones. For the app’s own sentences below, once a language has a file it must have every sentence and every form, across all of the app’s folders. The build names everything that’s missing. A language with no files gets English for the whole page.

## Look at the result

`crates/cause-words/tests/pages` has a file for each part and language, such as `insula.de.txt`, with every sentence for several values. That's what a person reads. After a change of words, write the files anew and read the difference:

    UPDATE=1 cargo test -p cause-words pages
    git diff crates/cause-words/tests/pages

## Add a part of CortexKit

1. Make a folder with the part's id in `crates/cause-words/words`, and put its list there as `causes.json`.
2. Write `en.ftl` and `steps.json` (`{}` if there's no button). The steps are listed in `crates/cause-words/src/listed.rs`.
3. If its name isn't there yet, add a term in each language and its id in `names.json`. A library that several parts share is no part that a person knows, so its id gets the name `cortexkit`.
4. Add its id to the test `pages.rs`, so that its sentences can be read.

## The settings, after a release

The names of the settings come from the parts of CortexKit, in the file `crates/settings-words/fixtures/settings-texts.json`. The `README.md` beside it says how to take in the file of a new release. The id of a sentence is made from where the setting stands:

| Id | What it is |
|---|---|
| `bash--changed_files` | The title of the setting `bash.changed_files` |
| `bash--changed_files---choice-list` | The label of its choice `list` |
| `bash--project_filters---safety-balanced` | What the safety level `balanced` means for it. Other levels with the same English share this sentence |
| `group---prompt_cache` | The heading “Prompt cache” on the page of the part |
| `memory---older` | The title that an older version of the part still sends, from `older-texts.json` beside that file. A choice, a heading and a safety level can have this ending, too |

`item` stands for an entry of a list, and `any` for a name that the person chooses.

A title is the name of a row, and a phone has room for about 35 letters in a line. The person has to understand what they decide without the description, and a protection never sounds weaker or smaller than in English. A name of a setting addresses nobody. A choice is what the person wants, in the short form of a button: “Önce bana sor”. If two parts publish the same English, it can still need two translations. `crates/settings-words/tests/pages` has a file for each part and language, with each setting above its choices.

## Sentences without a list

An app can keep sentences of its own in the same files. Then the English file says which values a sentence has, and each sentence becomes a function in Rust. A sentence that is gone, or one that needs another value now, doesn't compile. The rules above are the same. `crates/sentences-build` says how a build does that.

- A value that a choice has numbers or plural words for, or that stands in `NUMBER(…)`, is a number.
- A value in `DAY(…)` or `LEFT(…)` is a time.
- A value in `COUNTDOWN(…)` is a deadline on the app’s own clock, not a time of day. It can’t stand by itself or in `DAY` or `LEFT`.
- A value with other words in a choice is that choice, and with `[here]` it's a computer.
- Everything else is a name, a quote or words that the app fills in.

The words of a choice that several sentences share are in `choices.json` next to `en.ftl`. For example, `$device` can be `android_phone`, `iphone`, `ipad` or `computer`. Write a form for each word and put the `*` on one of them, or use `*[other]` for all the words you haven’t written a form for.

`WORDS($device, -this-device)` can show just one word of a shared choice. The term has a form for each listed word, chosen by `$word`, just as for a set of words. A language can have its own terms: “this phone” may need another form at the start of a sentence or after “on”. The term only has to be there in the language that uses it.

For an approval, `$home` means the computer the page is about, not the device that shows the page. It can have a name, such as “studio”, or a form for `[unnamed]`, such as “the computer”. It has no `[here]` form.

A finished text can go after a colon, between quotation marks, or beside another label with a middle dot. One whole sentence can go after another whole sentence, too. Write the join in the file, because a space after a full stop isn't right in every language. Don't fit a finished text into the grammar of another sentence: write a form for the value instead.

## Where names come from

The names of providers in `names.json` began with those of [models.dev](https://models.dev) (MIT, `crates/cause-words/LICENSE-MODELS-DEV`). Where the apps already show another name, that one stands there: "Claude" for `anthropic`, "Codex" for `codex`. A provider that isn't in the list is called by its id in words: `kimi-for-coding` is "Kimi For Coding".

`page` has the page of a provider on which a person sees their account there and pays. The button for the step `open_provider` leads to it, and for a provider without a page there's no such button. An address belongs in it only when somebody has opened it, and for an id that can stand for a subscription and for a key it has to be the page that is right for that id. No cause can bring an address of its own.
