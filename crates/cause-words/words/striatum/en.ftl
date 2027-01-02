# Many of these stand below a message that couldn't go out, so what is said to be tried again is that message. No sentence may sound as if
# the message went out later by itself. The list of models is what the Model Catalog offers.

# The first check after a start, or the list of accounts is being read anew.
account_check_pending = { -ai-model-routing } hasn’t finished checking your accounts yet.
    .help = { $delay ->
        [missing] Try again in a moment.
       *[other] Try again in { $delay }.
    }
# The chat has another account than the program thought. Nobody knows why, so nothing says it.
account_choice_changed = The choice of an account for this chat is no longer valid.
    .help = The program that asked has to choose an account again.
# Two settings, each with accounts of its own: what the program that does the work may use, and what this part may choose.
account_lists_differ = No account is allowed both in the settings of { -ai-model-routing } and for the program that runs this.
    .help = Allow the same account in both places.
# The account gets no requests for a short time, for example because some have failed. The pause ends by itself, but the
# request doesn’t go out then.
account_paused = The account for this is paused for a short time.
    .help = { $delay ->
        [missing] Try again later.
       *[other] Try again in { $delay }.
    }
# For example, the account is of a kind that this request may not use.
account_unavailable = None of your accounts can be used for this with the chosen model.
    .help = Choose another model, or add an account that has it.
# A fault of ours: a program used one number for two requests. No sentence speaks of numbers, because nobody can do anything with that.
admission_conflict = Something went wrong while an account was being chosen. That’s our mistake, not yours.
    .help = If this happens again, send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
# Either the program that asked may not have an account, or the provider doesn’t let the accounts do this. So the sentence says only what is
# true for both.
caller_not_allowed = None of your accounts may be used for this.
    .help = Signing in again won’t change that. Choose another model. If this happens again, send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
catalog_not_confirmed = The first list of models isn’t there yet, so no models are offered.
    .help = { $computer ->
        [here] Check the internet connection of this computer. The list is loaded by itself then.
        [unnamed] Check the internet connection of that computer. The list is loaded by itself then.
       *[other] Check the internet connection of { $computer }. The list is loaded by itself then.
    }
catalog_reloading = { -ai-model-routing } is loading a new list of models.
    .help = Try again in a moment.
catalog_unreachable = { -model-catalog } doesn’t answer, so { -ai-model-routing } can’t check the list of models.
    .help = { $computer ->
        [here] Try again in a moment. If this lasts, restart { -model-catalog } on this computer.
        [unnamed] Try again in a moment. If this lasts, restart { -model-catalog } on that computer.
       *[other] Try again in a moment. If this lasts, restart { -model-catalog } on { $computer }.
    }
catalog_unreadable = It can’t be checked at the moment whether the list of models is still valid, so it isn’t used.
    .help = { $computer ->
        [here] Try again in a minute. If this lasts, look at the state of { -model-catalog } on this computer.
        [unnamed] Try again in a minute. If this lasts, look at the state of { -model-catalog } on that computer.
       *[other] Try again in a minute. If this lasts, look at the state of { -model-catalog } on { $computer }.
    }
    .command = ck health fusiform
catalog_withdrawn = The list of models was withdrawn for safety, so no models are offered. A corrected one is loaded by itself once it is there.
    .help = If this lasts, check for updates.
# The accounts, or a setting, allow only so many requests at the same time. They can belong to other Fonsos and automations.
concurrent_limit = Too many requests are running at once, so this one couldn’t start.
    .help = { $delay ->
        [missing] Try again when one of them has finished.
       *[other] Try again in { $delay }.
    }
# There can still be some credit, only not enough for this one request. So no form says that it’s used up.
credit_exhausted = { $company ->
        [missing] There isn’t enough credit for this.
       *[other] Your credit with { $company } isn’t enough for this.
    }
    .help = { $company ->
        [missing] Top it up, or choose another model.
       *[other] Top it up there, or choose another model.
    }
# This and requested_speed_unavailable are about the fast and the ordinary speed of a model. Here an answer or other work has begun already,
# and its speed doesn’t change on the way.
current_speed_unavailable = This can’t go on at the same speed, because none of your accounts offers that speed any more.
    .help = Try again, or choose another speed.
effort_unavailable = { $provider ->
        [missing] The chosen model doesn’t have the thinking effort that’s set for it.
       *[other] The chosen { $provider } model doesn’t have the thinking effort that’s set for it.
    }
    .help = Choose another effort or another model.
# Only for making or understanding images, video and speech, for example when a voice message is to become text.
engine_unavailable = { $kind ->
        [missing] None of your models for images, video and speech can do this right now.
        [transcribe] None of your models can turn a recording into text right now.
        [stream_transcribe] None of your models can turn live speech into text right now.
        [synthesize] None of your models can read text aloud right now.
        [image] None of your models can make images right now.
        [video] None of your models can make videos right now.
        [realtime] None of your models can take a voice call right now.
       *[other] None of your models for images, video and speech can do this right now.
    }
history_access = { -ai-model-routing } can’t start, because it couldn’t read its history file.
    .help = Check that the file and its folder can be opened.
# A check that was planned. It doesn’t mean that anything is damaged.
history_check_due = { -ai-model-routing } checks its history file the next time it starts.
# Nobody knows which of the two is used, so nothing here may sound like a file that can be deleted.
history_copy_found = A second history file of { -ai-model-routing } was found.
    .help = That doesn’t mean that a new history is already in use.
# The only one of these that says for certain that the old history isn’t used any more.
history_repair_pending = { -ai-model-routing } will begin with an empty history the next time it starts.
    .help = You don’t have to repair anything.
# Nobody knows whether such a key is saved: this part may not even look. So no sentence may say that there is one, or none. The last form is
# for the companies with models of their own.
keys_withheld = { $category ->
        [llm-gateway] { -ai-model-routing } isn’t allowed to see which keys are saved for services such as OpenRouter, which pass requests on to many AI providers.
        [media-provider] { -ai-model-routing } isn’t allowed to see which keys for images, video and speech are saved.
       *[other] { -ai-model-routing } isn’t allowed to see which keys for AI providers, such as Anthropic, are saved.
    }
    .help = { $computer ->
        [here] Allow it on this computer, in the settings of { -ai-model-routing }.
        [unnamed] Allow it on that computer, in the settings of { -ai-model-routing }.
       *[other] Allow it on { $computer }, in the settings of { -ai-model-routing }.
    }
loading_data = { -ai-model-routing } is still starting and loading its data.
    .help = Try again in a moment.
loading_settings = { -ai-model-routing } is still starting and loading its settings.
    .help = Try again in a moment.
login_check_failed = Something in { -ai-model-routing } failed, so it can’t read the sign-ins and keys.
    .help = Restart { -ai-model-routing }.
login_needed = There’s no sign-in or key that can be used for the chosen model.
    .help = Add one, or choose a model that you have a sign-in for.
# Information only: everything else goes on. The vault has it without the name of a provider. Nobody knows here which one it is or how it can be repaired.
login_without_provider = One of your sign-ins or keys doesn’t say which provider it belongs to, so no models are offered through it.
logins_loading = { -ai-model-routing } is still loading its sign-ins and keys.
    .help = Try again in a moment.
logins_missing = { -ai-model-routing } found no sign-in and no key that it can use.
    .help = Sign in to an AI provider, or save a key.
logins_refresh_delayed = { -ai-model-routing } is waiting for news about your sign-ins and keys, and uses an older list until then.
    .help = It’s tried again by itself.
# Often the computer has slept for a long time, and the list is there again a moment later.
logins_stale = { -ai-model-routing } can’t use its list of sign-ins and keys, because it’s out of date.
    .help = { $computer ->
        [here] Try again in a moment. If this lasts, check that the { -credential-vault } is running and unlocked on this computer.
        [unnamed] Try again in a moment. If this lasts, check that the { -credential-vault } is running and unlocked on that computer.
       *[other] Try again in a moment. If this lasts, check that the { -credential-vault } is running and unlocked on { $computer }.
    }
# It can be that not a single one could be read.
logins_unreadable = { -ai-model-routing } couldn’t read one or more entries in the { -credential-vault }.
    .help = Whatever it could read can still be used.
model_choice_disabled = Your settings leave no model to choose from.
    .help = Look in the settings of { -ai-model-routing } which models are allowed.
# The model’s name can come from the person, from an automation or from a Fonso, so no form says who chose it. [pin] is a name that can’t be
# read as a model. [pin_slot] is a choice by its place in the settings that isn’t available, for whatever reason.
model_choice_invalid = { $field ->
        [missing] The model that was chosen for this can’t be used.
        [pin] There’s no model with the name that was chosen for this.
        [pin_slot] The choice of a model for this isn’t available.
       *[other] The model that was chosen for this can’t be used.
    }
    .help = { $field ->
        [missing] Choose another model.
        [pin] Choose another model.
        [pin_slot] Choose a model again in the settings of { -ai-model-routing }.
       *[other] Choose another model.
    }
model_list_pending = { $module ->
        [missing] The list of models isn’t ready yet.
       *[other] { $module } is still preparing the list of models.
    }
    .help = Try again in a minute or two.
model_missing = { $provider ->
        [missing] The chosen model isn’t in the list of models.
       *[other] The chosen { $provider } model isn’t in the list of models.
    }
    .help = Choose another model.
# The provider has said that this account can’t have the model.
model_not_in_plan = { $provider ->
        [missing] Your account can’t use the chosen model.
       *[other] Your account for { $provider } can’t use the chosen model.
    }
    .help = Choose another model, or add an account that has it.
# Some requests to the model have failed, so it gets none for a short time. The pause ends by itself, but the request doesn’t go out then.
model_paused = { $provider ->
        [missing] The model for this had errors, so it’s paused for a while.
       *[other] The { $provider } model for this had errors, so it’s paused for a while.
    }
    .help = { $delay ->
        [missing] Try again later, or choose another model.
       *[other] Try again in { $delay }, or choose another model.
    }
model_retired = { $company ->
        [missing] The chosen model isn’t offered any more.
       *[other] { $company } doesn’t offer the chosen model any more.
    }
    .help = Choose another model.
no_matching_login = { $provider ->
        [missing] None of your sign-ins and keys work with the chosen program.
       *[other] None of your sign-ins and keys for { $provider } work with the chosen program.
    }
    .help = Add another one, or choose another program.
# Models that could do it may exist, but none has a sign-in or a key, is allowed and works at the moment.
no_suitable_model = No model that could do this can be used right now.
    .help = Allow more models in the settings of { -ai-model-routing }, or sign in to another account.
# About money: the person decides whether a key that costs money for each use may be used without them choosing its model.
paid_use_not_allowed = { $provider ->
        [missing] A model that can do this needs a key that costs money for each use. You haven’t allowed the key to be used automatically, so nothing was spent.
       *[other] A model that can do this needs your key for { $provider }, which costs money for each use. You haven’t allowed the key to be used automatically, so nothing was spent.
    }
    .help = If you want that, allow it in the settings of { -ai-model-routing }.
# Without a price nobody can say what a request will cost, so none is sent.
prices_pending = The prices of the models aren’t loaded yet, so nothing new can start.
    .help = Try again in a moment.
# $module is the part in whose settings the program is switched off.
program_disabled = { $computer ->
        [here] The program for this is switched off on this computer.
        [unnamed] The program for this is switched off on that computer.
       *[other] The program for this is switched off on { $computer }.
    }
    .help = { $module ->
        [missing] Switch it on, or choose another program.
       *[other] Switch it on in the settings of { $module }, or choose another program.
    }
# The program that a chat would run in, for example Claude Code. A person can have chosen it, but it can also come from a list, so nothing says that it was chosen. The part that can’t find it is
# in $module, and nobody needs to know that.
program_missing = { $computer ->
        [here] The program for this isn’t installed on this computer.
        [unnamed] The program for this isn’t installed on that computer.
       *[other] The program for this isn’t installed on { $computer }.
    }
    .help = Install it, or choose another program.
# The project has a list of providers for tasks that are given to workers and for panels, and this choice doesn’t fit it. $provider is the one
# that isn’t on it. Without it, the choice can also be one that would cost extra at an allowed provider. A person’s own chat isn’t affected.
project_provider_not_allowed = { $provider ->
        [missing] This project’s settings don’t allow this model choice for this task.
       *[other] This project doesn’t allow this task to use { $provider }.
    }
    .help = Look at which providers the project’s settings allow.
# The same list can’t be read or names something that there isn’t, so no such task starts in this project.
project_provider_rule_unusable = { -ai-model-routing } can’t use this project’s list of allowed providers.
    .help = Look at the list in the project’s settings, and correct it.
# Everything that the model would have to read counts, so in a chat also its earlier messages and what the Fonso always gets. A short message can be too much, too.
prompt_too_large = The models that can be used right now don’t have enough room for this request.
    .help = Choose a model that reads more. If your message is long, a shorter one can help, too.
# The company does this on its own website. It isn’t “Verify it’s you” on a computer.
provider_verification_required = { $company ->
        [missing] The company behind this model asks you to confirm your account first.
       *[other] { $company } asks you to confirm your account first.
    }
    .help = { $company ->
        [missing] Open the account in your sign-ins and keys, and follow the company’s instructions. Then try again.
       *[other] Open your { $company } account in your sign-ins and keys, and follow the company’s instructions. Then try again.
    }
quality_unavailable = No model that can be used right now is good enough for this.
    .help = Allow more models in the settings of { -ai-model-routing }, or sign in to another account.
# Some plans have a limit of their own for one family of models. It can be used up while the plan has a lot left, so no form says that the plan
# is used up. Another account may have something left, too: this is about one. $when is the first reset among the accounts that are used up.
quota_exhausted = { $provider ->
        [missing] An account has reached its usage limit.
       *[other] An account for { $provider } has reached its usage limit.
    }
    .help = { $when ->
        [missing] Wait for the reset, or choose another model.
       *[other] The next known reset is at { $when }. Until then, you can choose another model.
    }
# The person has set a share of the plan that background work doesn’t touch. A model that somebody chooses by name may still use it.
quota_reserved = { $provider ->
        [missing] What’s left of your plan is kept free for other work, so it wasn’t used for this. That’s a setting of yours.
       *[other] What’s left of your plan for { $provider } is kept free for other work, so it wasn’t used for this. That’s a setting of yours.
    }
    .help = Wait for the reset, choose another model, or keep less free in the settings of { -ai-model-routing }.
# Usage Limits has no figures that can be used. That says nothing about the sign-in, so no form speaks of one.
quota_unknown = It isn’t known how much of your plan is left, so the plan isn’t used at the moment.
    .help = Try again in a few minutes. If this lasts, look at the plan in { -usage-limits }.
requested_speed_unavailable = None of your accounts can use the chosen model at the chosen speed.
    .help = Choose another speed.
required_feature_missing = No model that can be used right now has everything that this needs.
    .help = Allow more models in the settings of { -ai-model-routing }, or sign in to another account.
# A saved reset is one that the provider lets the person keep and use later. It’s used by itself here, because a setting allows it.
reset_in_progress = { $provider ->
        [missing] The limit for this model is used up, so a saved reset is being used right now.
       *[other] The limit for this model in your plan for { $provider } is used up, so a saved reset is being used right now.
    }
    .help = It makes the limits start anew. Try again in a moment.
runner_unavailable = { $computer ->
        [here] None of the allowed programs on this computer can do this.
        [unnamed] None of the allowed programs on that computer can do this.
       *[other] None of the allowed programs on { $computer } can do this.
    }
    .help = Check that { -model-runner } is running, and look in the settings of { -ai-model-routing } which programs are allowed.
# It’s the program in which the model runs, such as Model Runner, and not the model.
runner_update_needed = The program that runs this model is too old for the check of your spending, so nothing was sent.
    .help = Check for updates.
settings_check_failed = One of the settings of { -ai-model-routing } isn’t valid.
    .help = This command says which one.
    .command = ck config status
# Here and in the next one: with [kept] nothing has stopped, and only the last change has no effect. The other form is for a start without any
# settings.
settings_invalid = { $previous ->
        [kept] The last change to the settings of { -ai-model-routing } has a mistake, so it doesn’t count. Everything works as before, with the previous settings.
       *[other] { -ai-model-routing } can’t start, because its settings have a mistake.
    }
    .help = Look at what is wrong, and correct it.
    .command = ck config status
settings_not_delivered = { $previous ->
        [kept] The last change to the settings of { -ai-model-routing } hasn’t arrived yet, so it doesn’t count yet. Everything works as before, with the previous settings.
       *[other] { -ai-model-routing } hasn’t received its settings yet, so it can’t start.
    }
    .help = { $previous ->
        [kept] If this lasts, look why the settings haven’t arrived.
       *[other] Try again in a moment. If this lasts, look why the settings haven’t arrived.
    }
    .command = ck config status
settings_unreadable = { -ai-model-routing } couldn’t read its settings file.
    .help = Check that the file is where it should be, and that it can be opened. If { -ai-model-routing } is running already, it goes on with the last settings that worked.
# The request is one to an AI model, and it needed a yes to cost more than the limit. That yes may have been given or refused since, so nothing says that it waits.
spending_approval_pending = This request needed permission to spend more.
    .help = See whether the approval still waits for your answer.
spending_check_refused = The spending check didn’t allow this request.
    .help = Check the spending settings.

# The person answered “Don’t allow” on the card that asked about the cost of this one request. Nothing ends by waiting. They can ask
# again, and get a new card then.
spending_declined = You didn’t allow the cost of this request.

spending_limit = { $until ->
        [missing] A spending limit prevents this request.
       *[other] A spending limit prevents this request. The next period begins at { $until }.
    }
    .help = Check the limit or wait for the next spending period.
# The same event, and the same words, as in the list of `llm-runner`. Exactly this request is refused every time, so there’s no “Try again”. A
# message that is sent anew gets a check of its own.
spending_placement_changed = The price or the key changed after the spending limit was checked, so this wasn’t sent.
    .help = Send your message again. The limit is checked anew.
spending_totals_unavailable = Spending on other computers couldn’t be checked.
    .help = Check the connection on those computers.
spending_tracker_update_needed = { -spending-tracker } is too old to check this request, so nothing was sent.
    .help = Check for updates.
# This and the next one are faults of ours: a part of CortexKit asked in a way that it shouldn’t. This one can also happen shortly after a
# start, before all parts are there.
task_missing = { -ai-model-routing } doesn’t know what this is for, so it chose no model. That’s our mistake, not yours.
    .help = Try again in a moment. If this continues, send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
task_not_allowed = A part of { -cortexkit } asked for a model for something that isn’t its own, so it got none. That’s our mistake, not yours.
    .help = Send a diagnostic report, so that the cause can be found.
    .command = ck doctor --issue
# file: which of its two databases was to be checked.
unrelated_journal = { $file ->
        [history] The history of { -ai-model-routing } couldn’t be checked, because a leftover file of another database is in the way.
        [store] The database of { -ai-model-routing } couldn’t be checked, because a leftover file of another database is in the way.
       *[other] A database of { -ai-model-routing } couldn’t be checked, because a leftover file of another database is in the way.
    }
    .help = { -ai-model-routing } moves that file aside by itself the next time it starts.
usage_check_failed = Something in { -ai-model-routing } failed, so it can’t read the usage limits.
    .help = Restart { -ai-model-routing }.
usage_stale = { -ai-model-routing } has had no new figures from { -usage-limits } for more than 15 minutes.
    .help = Models are still chosen, but it may not know what’s left of a limit.
usage_unreachable = { -ai-model-routing } couldn’t get the latest figures from { -usage-limits }.
    .help = It’s tried again by itself.
