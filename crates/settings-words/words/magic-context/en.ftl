# The settings of the Context and Memory Manager: it makes long chats shorter and remembers what matters. “Magic Context” is its older name.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Heading for shortening long, older texts in a chat, the more the older they are.
caveman_text_compression = Text compression

# Compress older long text, for sessions with a summarizer.
caveman_text_compression--enabled = Enable text compression

# Shorter text stays as it is, 100 to 10,000 characters.
caveman_text_compression--min_chars = Minimum text length

# How often an agent is told the time: “off”, or a whole number of minutes or hours such as “30m” or “1h”.
clock_note = Clock note interval

# Heading for summaries that are made when a piece of work seems finished. A commit is a saved step of work in Git.
commit_cluster_trigger = Summaries after commit clusters

# The summarizer runs, at any usage, once enough stretches of work ended in commits.
commit_cluster_trigger--enabled = Enable commit cluster summaries

# How many such stretches, at least 1.
commit_cluster_trigger--min_clusters = Minimum commit clusters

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

# The most input and output tokens one task run may spend.
dreamer--max_tokens = Maintenance token budget

# Each project’s maintenance settings, by project id, shown on the project’s page.
dreamer--project_settings = Project settings

# The schedule of each nightly task the installed memory packs declare.
dreamer--tasks = Maintenance task schedules

# A task at night: sort the memories of a project by kind and importance. A “memory” is one thing that a Fonso remembers.
dreamer--tasks--classify-memories = Memory classification

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--classify-memories--schedule = Memory classification schedule

# A task at night: shorten the cues, the few words by which a memory is found again.
dreamer--tasks--compress-cues = Memory cue compression

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--compress-cues--schedule = Memory cue compression schedule

# A task at night: look through the memories of a project, join double ones and remove old ones.
dreamer--tasks--curate = Memory curation

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--curate--schedule = Memory curation schedule

# The same task for the memories that all projects of a workspace share.
dreamer--tasks--curate-workspace = Workspace memory curation

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--curate-workspace--schedule = Workspace memory curation schedule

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

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--keeper--schedule = Memory keeper schedule

# A task at night: copy a memory of one project to the memory of its workspace, if it’s good for all projects there.
dreamer--tasks--lift-workspace = Workspace memory promotion

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--lift-workspace--schedule = Workspace memory promotion schedule

# A task at night: propose corrections for the documents of a project.
dreamer--tasks--maintain-docs = Documentation maintenance

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--maintain-docs--schedule = Documentation maintenance schedule

# A task at night: look for mistakes that happen again and again, and learn from them.
dreamer--tasks--reflect-events = Recurring mistake review

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--reflect-events--schedule = Recurring mistake review schedule

# A task at night: bring the “primers” up to date, short answers to questions about the project that come up again and again.
dreamer--tasks--refresh-primers = Primer refresh

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--refresh-primers--schedule = Primer refresh schedule

# A task at night: look through what is remembered about the person, not about a project.
dreamer--tasks--review-user-memories = User memory review

# A five-field cron expression in the machine’s time zone; empty switches the task off.
dreamer--tasks--review-user-memories--schedule = User memory review schedule

# Heading for the search by meaning. An “embedding” turns a text into numbers, so that similar texts are found.
embedding = Embeddings

# The vault credential that holds the embedding endpoint’s API key.
embedding--api_key = Embedding API key

# The vector width to ask for, 1 to 8,192; 0 keeps the model’s own.
embedding--dimensions = Embedding dimensions

# Text put before each document when it is embedded; unset uses what the model family calls for.
embedding--document_prefix = Document prefix

# The OpenAI-compatible endpoint’s base URL.
embedding--endpoint = Embedding endpoint

# What the endpoint is told a stored text is, for services that ask for it. Empty tells it nothing.
embedding--input_type = Document input type

# The most tokens one input may hold; 0 uses the provider’s limit.
embedding--max_input_tokens = Maximum input tokens

# With the Local AI Engine, an empty embedding model uses the computer’s default model for this task.
embedding--model = Embedding model

# The Local AI Engine module that serves embeddings, on this computer or a paired one.
embedding--module = Embedding module

# Who makes search by meaning possible: the Local AI Engine, an OpenAI-compatible endpoint, or off (search by words only).
embedding--provider = Embedding provider

# A choice of “Embedding provider”. Runs on this computer.
embedding--provider---choice-synapse = { -local-ai-engine }

# A choice of “Embedding provider”. A remote endpoint with the OpenAI embeddings API.
embedding--provider---choice-openai-compatible = OpenAI-compatible service

# A choice of “Embedding provider”. Search by words only.
embedding--provider---choice-off = Off

# What the endpoint is told a search is, for services that ask for it. Empty tells it nothing.
embedding--query_input_type = Query input type

# The instruction sent with a search query; unset uses the wording the model family calls for.
embedding--query_instruction = Query instruction

# The endpoint’s truncate setting; empty sends none.
embedding--truncate = Truncation mode

# How full the context may get before it’s made smaller. “Execute” only means that it happens then, so say what happens.
execute_threshold_percentage = Execute threshold

# The same as the threshold before it, as a number of tokens and for single models.
execute_threshold_tokens = Execute threshold in tokens

# How much of the context the older part of the chat may take.
history_budget_percentage = History budget

# Reasoning tokens the newest assistant messages keep: `default`, provider/* and model keys.
keep_reasoning_tokens = Kept reasoning tokens

# The small chats in which a summary was written are kept, so that somebody can look at them later.
keep_subagents = Keep summary sessions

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

# Memory hints on a person’s message.
memory--auto_search = Automatic memory search

# Add a memory hint to a person’s message when a search finds something related.
memory--auto_search--enabled = Enable automatic search

# Shorter messages get no hint, 5 to 500 characters.
memory--auto_search--min_prompt_chars = Minimum prompt length

# The relevance a fragment needs to appear in the hint, 0.3 to 0.95.
memory--auto_search--score_threshold = Search score threshold

# Project memories, primers and their search.
memory--enabled = Enable memory

# Heading for finding the commits of a project again. A commit is a saved step of work in Git.
memory--git_commit_indexing = Commit indexing

# Index the project’s commits for search.
memory--git_commit_indexing--enabled = Enable commit indexing

# Commits kept per project, oldest evicted first, 100 to 20,000.
memory--git_commit_indexing--max_commits = Maximum indexed commits

# How far back commits are indexed, 7 to 3,650 days.
memory--git_commit_indexing--since_days = Commit indexing lookback

# Tokens for memories in the history head, 500 to 1,000,000. A fixed 4,000 for the user profile is added, and project memories, workspace memories and the user profile share the total.
memory--injection_budget_tokens = Memory injection budget

# Heading for the “mural”: a picture that shows a model the memories for which there was no room as text.
mural = Memory mural

# The history head carries an image of the project memories its memory budget left out, on models that read images.
mural--enabled = Enable memory mural

# The project documents included in chats.
project_docs = Project documents

# Include the project’s ARCHITECTURE.md and STRUCTURE.md at the start of the chat. Turning this off does not stop nightly documentation proposals.
project_docs--enabled = Include project documents

# Heading for the texts with which a model learns how to use this part.
prompt_surface = Prompt presets

# The wording every model gets unless a model key says otherwise.
prompt_surface--default = Default prompt preset

# A file whose text replaces the built-in guidance section of the prompt.
prompt_surface--guidance_override_path = Guidance override file

# Text that replaces the built-in guidance section when no override file is named; empty keeps the built-in guidance.
prompt_surface--guidance_override_text = Guidance override text

# The wording for the models a provider/model or model key names.
prompt_surface--models = Model prompt presets

# Replacement descriptions for Magic Context’s tools, by tool name.
prompt_surface--tool_descriptions = Tool description overrides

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

# How many tokens of the newest tool output routine cleanup leaves alone; unset picks a size from the window.
protected_tokens = Protected tokens

# Tools whose newest results are never dropped automatically, with how many results each keeps.
protected_tools = Protected tools

# Heading for sorting search results again, by how well they fit.
rerank = Search reranking

# Whether the results of a search in whole sentences are sorted again, by how well they fit.
rerank--enabled = Enable search reranking

# Off here means that searches in this project are not reranked, as when “Enable search reranking” is off. Not in the pages of settings; only a card shows it.
rerank--provider = Reranking (older setting)

# How long the hosted reranker may take, 50 to 15,000 ms.
rerank--timeout_ms = Reranking timeout

# The most candidates sent, 1 to 20.
rerank--top_n = Reranking candidate count

# Heading for the service that sorts search results again.
rerank_backend = Reranker backend

# The vault credential that holds the hosted reranker’s API key.
rerank_backend--api_key = Reranker API key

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
