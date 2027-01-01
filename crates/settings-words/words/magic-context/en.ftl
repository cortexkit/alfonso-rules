# The settings of the Context and Memory Manager: it makes long chats shorter and remembers what matters. “Magic Context” is its older name.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for shortening long texts in a chat, the more the older they are.
caveman_text_compression = Old long texts

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
caveman_text_compression---older = Text compression

# Whether long texts in a chat are shortened more and more as they get older. The chats of workers are left out.
caveman_text_compression--enabled = Shorten old long texts

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
caveman_text_compression--enabled---older = Enable text compression

# A shorter text stays as it is, 100 to 10,000 characters.
caveman_text_compression--min_chars = Shortest text that is shortened (characters)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
caveman_text_compression--min_chars---older = Minimum text length

# How often Fonsos and workers are told the time: “off”, or a whole number of minutes or hours such as “30m” or “1h”.
clock_note = How often Fonsos and workers are told the time

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
clock_note---older = Clock note interval

# Heading for summaries that are made when pieces of work are finished, and not only when the chat fills up.
commit_cluster_trigger = Summaries after finished work

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
commit_cluster_trigger---older = Summaries after commit clusters

# Whether older history is summarized once enough pieces of work ended in commits, however full the chat is. A commit is a saved step of work in Git.
commit_cluster_trigger--enabled = Summarize after finished work

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
commit_cluster_trigger--enabled---older = Enable commit cluster summaries

# How many pieces of work must have ended in commits before a summary is made, at least 1.
commit_cluster_trigger--min_clusters = Finished pieces of work before a summary

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
commit_cluster_trigger--min_clusters---older = Minimum commit clusters

# Heading for what tidies up the memory of the projects at night.
dreamer = Background maintenance

# Whether the memory of the projects is tidied up at night.
dreamer--enabled = Enable background maintenance

# Which projects get background maintenance when a project’s own setting follows this one.
dreamer--maintenance_default = Nightly maintenance for projects

# A choice of “Nightly maintenance for projects”. Maintenance runs for every project that has chats on this computer, except projects switched off on their own page.
dreamer--maintenance_default---choice-all = Every project with chats

# A choice of “Nightly maintenance for projects”. Maintenance runs only for projects switched on on their own page.
dreamer--maintenance_default---choice-listed = Only projects switched on

# The most tokens that a model may read and write in one run of a task at night.
dreamer--max_tokens = Limit for one nightly task (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--max_tokens---older = Maintenance token budget

# Each project’s maintenance settings, by project id, shown on the project’s page.
dreamer--project_settings = Project settings

# Heading for the background maintenance of one project.
dreamer--project_settings--any = Project settings

# Git branches that people work with besides the default one. The nightly tasks read them, too.
dreamer--project_settings--any--branches = Other live branches

# Whether the background maintenance runs for this project.
dreamer--project_settings--any--maintenance = Nightly maintenance

# A choice of “Nightly maintenance”. The setting “Nightly maintenance for projects” decides, which is for all of them.
dreamer--project_settings--any--maintenance---choice-follow = Follow the stack setting

# A choice of “Nightly maintenance”. It runs for this project.
dreamer--project_settings--any--maintenance---choice-on = On

# A choice of “Nightly maintenance”. It never runs for this project.
dreamer--project_settings--any--maintenance---choice-off = Off

# The schedule of each nightly task the installed memory packs declare.
dreamer--tasks = Maintenance task schedules

# A task at night: rate how important each new memory is and mark safety rules, so that the most important ones stay when there isn’t room for all. A “memory” is one thing that a Fonso remembers.
dreamer--tasks--classify-memories = Rate how important memories are

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--classify-memories---older = Memory classification

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--classify-memories--schedule = Rate how important memories are: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--classify-memories--schedule---older = Memory classification schedule

# A task at night: write the short notes that the picture for models shows. See “Picture of memories”.
dreamer--tasks--compress-cues = Write notes for the picture of memories

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--compress-cues---older = Memory cue compression

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--compress-cues--schedule = Write notes for the picture of memories: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--compress-cues--schedule---older = Memory cue compression schedule

# A task at night: merge memories that say the same, shorten long ones and archive those that add nothing.
dreamer--tasks--curate = Tidy up memories

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--curate---older = Memory curation

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--curate--schedule = Tidy up memories: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--curate--schedule---older = Memory curation schedule

# The same task for the memories that all projects of a workspace share.
dreamer--tasks--curate-workspace = Tidy up workspace memories

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--curate-workspace---older = Workspace memory curation

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--curate-workspace--schedule = Tidy up workspace memories: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--curate-workspace--schedule---older = Workspace memory curation schedule

# A task at night, called “the keeper”: compare the memories with how the project is today.
dreamer--tasks--keeper = Memory keeper

# Whether the keeper changes memories by itself when it’s very sure, or only proposes changes.
dreamer--tasks--keeper--apply = Memory keeper applies changes

# A choice of “Memory keeper applies changes”. Nothing is applied on its own: every change the keeper wants becomes a proposal.
dreamer--tasks--keeper--apply---choice-propose = Propose every change

# A choice of “Memory keeper applies changes”. A change the keeper is at least 90 percent sure of applies on its own; the others become proposals.
dreamer--tasks--keeper--apply---choice-when_sure = Apply when very sure (90 or above), propose the rest

# Projects whose keeper runs on this computer. Unset means every project maintenance runs for; an empty list switches the keeper off on this computer.
dreamer--tasks--keeper--projects = Memory keeper projects

# Whether the memory keeper looks after every project or only after some.
dreamer--tasks--keeper--projects--kind = Project selection mode

# The projects that the memory keeper looks after, by their ids.
dreamer--tasks--keeper--projects--projects = Project IDs

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--keeper--schedule = Memory keeper: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--keeper--schedule---older = Memory keeper schedule

# A task at night: move a memory that is right for every project of the workspace to the memories of the workspace.
dreamer--tasks--lift-workspace = Share memories with the workspace

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--lift-workspace---older = Workspace memory promotion

# When this task runs. The value has no effect, because the task runs by itself, once for each project of a workspace. The English doesn’t say so.
dreamer--tasks--lift-workspace--schedule = Share memories with the workspace: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--lift-workspace--schedule---older = Workspace memory promotion schedule

# A task at night: suggest changes to the project’s ARCHITECTURE.md and STRUCTURE.md when the code has moved on.
dreamer--tasks--maintain-docs = Suggest changes to project documents

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--maintain-docs---older = Documentation maintenance

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--maintain-docs--schedule = Suggest changes to project documents: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--maintain-docs--schedule---older = Documentation maintenance schedule

# A task at night: find the files that each memory is about, so that a later check knows what to read.
dreamer--tasks--map-memories = Link memories to files

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--map-memories--schedule = Link memories to files: schedule

# A task at night: look for mistakes and corrections that came up on several days, and save as a memory what to do better.
dreamer--tasks--reflect-events = Learn from corrections

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--reflect-events---older = Recurring mistake review

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--reflect-events--schedule = Learn from corrections: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--reflect-events--schedule---older = Recurring mistake review schedule

# A task at night: check the stored answers to questions about the project that come up again and again, and rewrite those that are out of date.
dreamer--tasks--refresh-primers = Update answers to repeated questions

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--refresh-primers---older = Primer refresh

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--refresh-primers--schedule = Update answers to repeated questions: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--refresh-primers--schedule---older = Primer refresh schedule

# A task at night: check what was noted about how the person works, and keep as a memory what comes up again.
dreamer--tasks--review-user-memories = Review what is known about you

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--review-user-memories---older = User memory review

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--review-user-memories--schedule = Review what is known about you: schedule

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
dreamer--tasks--review-user-memories--schedule---older = User memory review schedule

# A task at night: read the code behind memories that are new or whose files changed, and correct or archive those that are no longer true.
dreamer--tasks--verify = Check new and changed memories

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--verify--schedule = Check new and changed memories: schedule

# The full check at night: every memory is compared with the project, not only those that are new or whose files changed.
dreamer--tasks--verify-broad = Check all memories against the project

# When this task runs: a five-field cron expression in the computer’s time zone. Empty switches the task off.
dreamer--tasks--verify-broad--schedule = Check all memories against the project: schedule

# Heading for the model that makes it possible to find texts by what they mean, not only by their words.
embedding = Search by meaning

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
embedding---older = Embeddings

# The vault credential that holds the embedding endpoint’s API key. Spending limits count only requests with such a key.
embedding--api_key = Embedding API key

# Whether there is no API key, or one from the vault.
embedding--api_key--kind = API key mode

# Which entry of the vault holds the API key.
embedding--api_key--key = Vault credential

# The vector width to ask for, 1 to 8,192; 0 keeps the model’s own.
embedding--dimensions = Embedding dimensions

# Text put before each document when it is embedded; unset uses what the model family calls for.
embedding--document_prefix = Document prefix

# Whether the words in front of each document are the usual ones for the model or the person’s own.
embedding--document_prefix--kind = Document prefix mode

# The person’s own words in front of each document.
embedding--document_prefix--text = Document prefix text

# The OpenAI-compatible endpoint’s base URL.
embedding--endpoint = Embedding endpoint

# What the endpoint is told a stored text is, for services that ask for it. Empty tells it nothing.
embedding--input_type = Document input type

# The most tokens that one text may have when it’s prepared for the search. 0 uses the limit of the provider.
embedding--max_input_tokens = Limit for one text (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
embedding--max_input_tokens---older = Maximum input tokens

# With the Local AI Engine, an empty embedding model uses the computer’s default model for this task.
embedding--model = Embedding model

# The Local AI Engine module that serves embeddings, on this computer or a paired one.
embedding--module = Embedding module

# Who makes search by meaning possible: the Local AI Engine, a service on the internet, or nobody (search by words only).
embedding--provider = Service for search by meaning

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
embedding--provider---older = Embedding provider

# A choice of “Service for search by meaning”. Runs on this computer.
embedding--provider---choice-synapse = { -local-ai-engine }

# A choice of “Service for search by meaning”. A remote endpoint with the OpenAI embeddings API.
embedding--provider---choice-openai-compatible = OpenAI-compatible service

# A choice of “Service for search by meaning”. Search by words only.
embedding--provider---choice-off = Off

# What the endpoint is told a search is, for services that ask for it. Empty tells it nothing.
embedding--query_input_type = Query input type

# The instruction sent with a search query; unset uses the wording the model family calls for.
embedding--query_instruction = Query instruction

# Whether the instruction for a search is the usual one for the model or the person’s own.
embedding--query_instruction--kind = Query instruction mode

# The person’s own instruction for a search.
embedding--query_instruction--text = Query instruction text

# The endpoint’s truncate setting; empty sends none.
embedding--truncate = Truncation mode

# How full the context gets, in percent, before older parts of the chat are taken out or summarized. Behind the name stands a number.
execute_threshold_percentage = Reduce context at (percent)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
execute_threshold_percentage---older = Execute threshold

# The same for the models that the person named, 20 to 90 percent.
execute_threshold_percentage--any = Reduce context for these models at (percent)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
execute_threshold_percentage--any---older = Model execute threshold

# The same as a number of tokens, for single models. Where it’s set, it counts instead of the percentage.
execute_threshold_tokens = Reduce context at (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
execute_threshold_tokens---older = Execute threshold in tokens

# How large the context of the models that the person named gets before it’s made smaller, 5,000 to 2,000,000 tokens.
execute_threshold_tokens--any = Reduce context for these models at (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
execute_threshold_tokens--any---older = Model execute threshold in tokens

# How much of the context the summaries of the older part of the chat may take. The value is a number from 0.05 to 0.5, so 0.1 is a tenth.
history_budget_percentage = Share of the context for summaries of older history

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
history_budget_percentage---older = History budget

# How much of what the model thought before its newest messages stays in the context. Older thoughts are taken out.
keep_reasoning_tokens = Reasoning that stays (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
keep_reasoning_tokens---older = Kept reasoning tokens

# The same for the models that the person named, 0 to 1,000,000 tokens.
keep_reasoning_tokens--any = Reasoning that stays for these models (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
keep_reasoning_tokens--any---older = Reasoning tokens kept per model

# The side chats in which summaries were written stay, so that the person can look at them. Otherwise they’re deleted when they’re no longer needed.
keep_subagents = Keep the chats in which summaries are written

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
keep_subagents---older = Keep summary sessions

# The language the summarizer writes its prose in. English unless you pick another.
language = Summary language

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-empty = English

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ar = Arabic (العربية)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bn = Bangla (বাংলা)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-zh = Chinese (中文)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-cs = Czech (Čeština)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-da = Danish (dansk)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-nl = Dutch (Nederlands)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-fi = Finnish (suomi)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-fr = French (français)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-de = German (Deutsch)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-el = Greek (Ελληνικά)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-he = Hebrew (עברית)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-hi = Hindi (हिन्दी)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-hu = Hungarian (magyar)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-id = Indonesian (Indonesia)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-it = Italian (Italiano)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ja = Japanese (日本語)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ko = Korean (한국어)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ms = Malay (Melayu)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-no = Norwegian (norsk)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-fa = Persian (فارسی)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-pl = Polish (polski)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-pt = Portuguese (Português)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ro = Romanian (română)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ru = Russian (Русский)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-es = Spanish (Español)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sv = Swedish (Svenska)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-th = Thai (ไทย)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tr = Turkish (Türkçe)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-uk = Ukrainian (Українська)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ur = Urdu (اردو)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-vi = Vietnamese (Tiếng Việt)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ab = Abkhazian

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-aa = Afar

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-af = Afrikaans

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ak = Akan

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sq = Albanian (shqip)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-am = Amharic (አማርኛ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-an = Aragonese

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-hy = Armenian (հայերեն)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-as = Assamese (অসমীয়া)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-av = Avaric

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ae = Avestan

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ay = Aymara

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-az = Azerbaijani (azərbaycan)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bm = Bambara (bamanakan)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ba = Bashkir (башҡорт)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-eu = Basque (euskara)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-be = Belarusian (беларуская)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bh = Bhojpuri

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bi = Bislama

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bs = Bosnian (bosanski)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-br = Breton (brezhoneg)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bg = Bulgarian (български)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-my = Burmese (မြန်မာ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ca = Catalan (català)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ch = Chamorro

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ce = Chechen (нохчийн)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-cu = Church Slavic

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-cv = Chuvash (чӑваш чӗлхи)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kw = Cornish (kernewek)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-co = Corsican

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-cr = Cree

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-hr = Croatian (Hrvatski)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-dv = Divehi

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-dz = Dzongkha (རྫོང་ཁ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-eo = Esperanto

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-et = Estonian (eesti)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ee = Ewe (eʋegbe)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-fo = Faroese (føroyskt)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-fj = Fijian

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ff = Fula (Pulaar)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-gl = Galician (galego)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-lg = Ganda (Luganda)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ka = Georgian (ქართული)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-gn = Guarani

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-gu = Gujarati (ગુજરાતી)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ht = Haitian Creole

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ha = Hausa

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-iw = Hebrew (עברית), old code iw

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-hz = Herero

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ho = Hiri Motu

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-is = Icelandic (íslenska)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-io = Ido

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ig = Igbo

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-in = Indonesian (Indonesia), old code in

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ia = Interlingua (interlingua)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ie = Interlingue

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-iu = Inuktitut

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ik = Inupiaq

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ga = Irish (Gaeilge)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-jv = Javanese (Jawa)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-jw = Javanese (Jawa), old code jw

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kl = Kalaallisut (kalaallisut)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kn = Kannada (ಕನ್ನಡ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kr = Kanuri

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ks = Kashmiri (کٲشُر)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kk = Kazakh (қазақ тілі)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-km = Khmer (ខ្មែរ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ki = Kikuyu (Gikuyu)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-rw = Kinyarwanda (Ikinyarwanda)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kv = Komi

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kg = Kongo

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-kj = Kuanyama

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ku = Kurdish (kurdî (kurmancî))

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ky = Kyrgyz (кыргызча)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-lo = Lao (ລາວ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-la = Latin

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-lv = Latvian (latviešu)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-li = Limburgish

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ln = Lingala (lingála)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-lt = Lithuanian (lietuvių)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-lu = Luba-Katanga (Tshiluba)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-lb = Luxembourgish (Lëtzebuergesch)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mk = Macedonian (македонски)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mg = Malagasy

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ml = Malayalam (മലയാളം)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mt = Maltese (Malti)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-gv = Manx (Gaelg)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mr = Marathi (मराठी)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mh = Marshallese

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mn = Mongolian (монгол)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mi = Māori

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-na = Nauru

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-nv = Navajo

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ng = Ndonga

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ne = Nepali (नेपाली)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-nd = North Ndebele (isiNdebele)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-se = Northern Sami (davvisámegiella)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-nb = Norwegian Bokmål (norsk bokmål)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-nn = Norwegian Nynorsk (norsk nynorsk)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ny = Nyanja

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-oc = Occitan (occitan)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-or = Odia (ଓଡ଼ିଆ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-oj = Ojibwa

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-om = Oromo (Oromoo)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-os = Ossetic (ирон)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-pi = Pali

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ps = Pashto (پښتو)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-pa = Punjabi (ਪੰਜਾਬੀ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-qu = Quechua (Runasimi)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-mo = Romanian (română), old code mo

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-rm = Romansh (rumantsch)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-rn = Rundi (Ikirundi)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sm = Samoan

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sg = Sango (Sängö)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sa = Sanskrit (संस्कृत भाषा)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sc = Sardinian (sardu)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-gd = Scottish Gaelic (Gàidhlig)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sr = Serbian (српски)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sh = Serbo-Croatian

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sn = Shona (chiShona)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ii = Sichuan Yi (ꆈꌠꉙ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sd = Sindhi (سنڌي)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-si = Sinhala (සිංහල)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sk = Slovak (Slovenčina)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sl = Slovenian (slovenščina)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-so = Somali (Soomaali)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-nr = South Ndebele

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-st = Southern Sotho (Sesotho)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-su = Sundanese (Basa Sunda)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-sw = Swahili (Kiswahili)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ss = Swati

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tl = Tagalog

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ty = Tahitian

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tg = Tajik (тоҷикӣ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ta = Tamil (தமிழ்)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tt = Tatar (татар)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-te = Telugu (తెలుగు)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-bo = Tibetan (བོད་སྐད་)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ti = Tigrinya (ትግርኛ)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-to = Tongan (lea fakatonga)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ts = Tsonga

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tn = Tswana (Setswana)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tk = Turkmen (Türkmen dili)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-tw = Twi

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ug = Uyghur (ئۇيغۇرچە)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-uz = Uzbek (o‘zbek)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ve = Venda

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-vo = Volapük

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-wa = Walloon

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-cy = Welsh (Cymraeg)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-fy = Western Frisian (Frysk)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-wo = Wolof

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-xh = Xhosa (IsiXhosa)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-yi = Yiddish (ייִדיש)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-ji = Yiddish (ייִדיש), old code ji

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-yo = Yoruba (Èdè Yorùbá)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-za = Zhuang (Vahcuengh)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-zu = Zulu (isiZulu)

# A choice of “Summary language”: a language, and in brackets how it calls itself.
language---choice-en = English, stated in the prompt

# Heading for what is remembered about the projects. It isn’t the computer’s RAM.
memory = Memory

# After each summary, the summarizer saves the new or changed project memories it found. Off: only agents and these background tasks change memories: the memory keeper, the weekly tidy-up and learning from corrections.
memory--auto_promote = Save memories from summaries

# Heading for the short hints that a message of the person gets: memories or earlier parts of the chat that fit it. The model reads them.
memory--auto_search = Memory hints

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--auto_search---older = Automatic memory search

# A hint is added to a message of the person when a search finds something that fits it.
memory--auto_search--enabled = Add memory hints to messages

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--auto_search--enabled---older = Enable automatic search

# A shorter message gets no hint, 5 to 500 characters.
memory--auto_search--min_prompt_chars = Shortest message with a hint (characters)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--auto_search--min_prompt_chars---older = Minimum prompt length

# How much a memory must have to do with the message to be in the hint. The value is a number from 0.3 to 0.95, and a higher one means fewer hints that fit better.
memory--auto_search--score_threshold = How well a hint must fit

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--auto_search--score_threshold---older = Search score threshold

# Project memories, primers and their search.
memory--enabled = Enable memory

# Heading for finding the commits of a project again. A commit is a saved step of work in Git.
memory--git_commit_indexing = Search in commits

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--git_commit_indexing---older = Commit indexing

# Whether a search also finds the commits of the project.
memory--git_commit_indexing--enabled = Make commits searchable

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--git_commit_indexing--enabled---older = Enable commit indexing

# At most this many commits of a project are kept for the search, 100 to 20,000. When there are more, the oldest ones go.
memory--git_commit_indexing--max_commits = Most searchable commits per project

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--git_commit_indexing--max_commits---older = Maximum indexed commits

# Older commits aren’t found, 7 to 3,650 days.
memory--git_commit_indexing--since_days = How far back commits are searchable (days)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--git_commit_indexing--since_days---older = Commit indexing lookback

# How much room memories get at the start of a chat, 500 to 1,000,000 tokens. What is known about the person gets 4,000 more.
memory--injection_budget_tokens = Room for memories in a chat (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
memory--injection_budget_tokens---older = Memory injection budget

# Heading for a picture that a model gets, with short notes on the memories for which there was no room as text.
mural = Picture of memories

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
mural---older = Memory mural

# Models that can read images get this picture. The person never sees it, so say who it’s for.
mural--enabled = Show models more memories as a picture

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
mural--enabled---older = Enable memory mural

# Heading. OpenCode and Pi are apps of other makers in which a person can chat with AI models themselves, without a Fonso.
own_chats = Your own OpenCode and Pi chats

# What Magic Context does in the chats that the person opens themselves in OpenCode and Pi. The choices below say it.
own_chats--manage = Magic Context in your own chats

# A choice of “Magic Context in your own chats”. It adds the person’s memories and project documents, and shortens long chats with summaries.
own_chats--manage---choice-all = Memories and summaries

# A choice of “Magic Context in your own chats”. It adds the memories and project documents, and the app shortens its chats itself.
own_chats--manage---choice-memories = Only memories

# A choice of “Magic Context in your own chats”. It stays out of these chats.
own_chats--manage---choice-nothing = Nothing

# The project documents included in chats.
project_docs = Project documents

# Include the project’s ARCHITECTURE.md and STRUCTURE.md at the start of the chat. Turning this off does not stop nightly documentation proposals.
project_docs--enabled = Include project documents

# Heading for the texts from which a model learns how to use Magic Context: the guidance and the descriptions of its tools.
prompt_surface = What models are told about Magic Context

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface---older = Prompt presets

# Which ready-made version of these texts a model gets: the full or the light one. Single models can get another one.
prompt_surface--default = Wording for every model

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface--default---older = Default prompt preset

# A file whose text replaces the built-in guidance for models.
prompt_surface--guidance_override_path = Own guidance from a file

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface--guidance_override_path---older = Guidance override file

# Text that replaces the built-in guidance for models when no file is named for it. Empty keeps the built-in one.
prompt_surface--guidance_override_text = Own guidance as text

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface--guidance_override_text---older = Guidance override text

# The version of these texts for the models that the person names.
prompt_surface--models = Wording for single models

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface--models---older = Model prompt presets

# The full or the light version, for the models that the person named.
prompt_surface--models--any = Wording for these models

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface--models--any---older = Model prompt preset

# Descriptions of the person’s own that replace the built-in ones of Magic Context’s tools, by the name of the tool.
prompt_surface--tool_descriptions = Own tool descriptions

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
prompt_surface--tool_descriptions---older = Tool description overrides

# Replaces the tool’s built-in description; empty keeps the built-in one.
prompt_surface--tool_descriptions--ctx_expand = ctx_expand description

# Replaces the tool’s built-in description; empty keeps the built-in one.
prompt_surface--tool_descriptions--ctx_keep = ctx_keep description

# Replaces the tool’s built-in description; empty keeps the built-in one.
prompt_surface--tool_descriptions--ctx_memory = ctx_memory description

# Replaces the tool’s built-in description; empty keeps the built-in one.
prompt_surface--tool_descriptions--ctx_note = ctx_note description

# Replaces the tool’s built-in description; empty keeps the built-in one.
prompt_surface--tool_descriptions--ctx_reduce = ctx_reduce description

# Replaces the tool’s built-in description; empty keeps the built-in one.
prompt_surface--tool_descriptions--ctx_search = ctx_search description

# How much of the newest results of tools always stays in the context. Unset, a size is picked from the window of the model.
protected_tokens = Newest tool results that stay (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
protected_tokens---older = Protected tokens

# Whether the amount is worked out from the window of the model or is a fixed number.
protected_tokens--kind = How the amount is set

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
protected_tokens--kind---older = Protection mode

# The fixed number, 4,000 to 1,000,000.
protected_tokens--tokens = Amount that stays (tokens)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
protected_tokens--tokens---older = Protected token count

# Tools whose newest results are never taken out of the context by themselves, and how many results each of them keeps.
protected_tools = Tools whose newest results stay

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
protected_tools---older = Protected tools

# How many of the newest results of a tool are kept.
protected_tools--any = Kept results per tool

# Heading for a second look at the best results of a search, which puts those that fit best first.
rerank = Order of search results

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
rerank---older = Search reranking

# Whether a model sorts the best results of a search that is written as a question or a description.
rerank--enabled = Sort results by how well they fit

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
rerank--enabled---older = Enable search reranking

# Off here means that search results in this project aren’t sorted again, as when “Sort results by how well they fit” is off. Not in the pages of settings; only a card shows it.
rerank--provider = Sort results (older setting)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
rerank--provider---older = Reranking (older setting)

# How long the hosted service may take to sort the results, 50 to 15,000 milliseconds.
rerank--timeout_ms = Time limit for sorting (milliseconds)

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
rerank--timeout_ms---older = Reranking timeout

# How many of the best results of a search the hosted service gets at most, 1 to 20.
rerank--top_n = Most results that are sorted

# The name before Context and Memory Manager 1.0.0-beta.1. Remove it when nobody has an older version any more.
rerank--top_n---older = Reranking candidate count

# Heading for the service that sorts search results again.
rerank_backend = Reranker backend

# The vault credential that holds the hosted reranker’s API key. Spending limits count only requests with such a key.
rerank_backend--api_key = Reranker API key

# Whether there is no API key, or one from the vault.
rerank_backend--api_key--kind = API key mode

# Which entry of the vault holds the API key.
rerank_backend--api_key--key = Vault credential

# The web address of the service that sorts search results again.
rerank_backend--endpoint = Reranker endpoint

# This model applies only to hosted reranking; the Local AI Engine always uses the computer’s default model for this task.
rerank_backend--model = Reranker model

# The Local AI Engine module that serves reranking, on this computer or a paired one.
rerank_backend--module = Reranker module

# Who sorts the results of a search by how well they fit: the Local AI Engine, or a hosted service.
rerank_backend--provider = Reranker provider

# A choice of “Reranker provider”. Runs on this computer.
rerank_backend--provider---choice-synapse = { -local-ai-engine }

# A choice of “Reranker provider”. A hosted /rerank endpoint.
rerank_backend--provider---choice-remote = Remote service
