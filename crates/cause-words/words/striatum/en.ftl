# Many of these stand below a message that couldn't go out, so what is said to be tried again is that message. No sentence may sound as if
# the message went out later by itself. The list of models is what the Model Catalog offers.
catalog_not_confirmed = { -model-catalog } is checking and loading its list of models. Until that is done, it offers no models.
    .help = { $computer ->
        [here] Try again in a minute. If this lasts for more than 15 minutes, restart { -model-catalog } on this computer.
        [unnamed] Try again in a minute. If this lasts for more than 15 minutes, restart { -model-catalog } on that computer.
       *[other] Try again in a minute. If this lasts for more than 15 minutes, restart { -model-catalog } on { $computer }.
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
        [here] Try again in a few minutes. If this lasts, restart { -model-catalog } on this computer.
        [unnamed] Try again in a few minutes. If this lasts, restart { -model-catalog } on that computer.
       *[other] Try again in a few minutes. If this lasts, restart { -model-catalog } on { $computer }.
    }
catalog_withdrawn = The list of models was withdrawn for safety, so no models are offered. A corrected one is loaded by itself once it is there.
    .help = Look for a newer version of { -model-catalog }.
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
logins_loading = { -ai-model-routing } is still loading its sign-ins and keys.
    .help = Try again in a moment.
logins_missing = { -ai-model-routing } found no sign-in and no key that it can use.
    .help = Sign in to an AI provider, or save a key.
# Often the computer has slept for a long time, and the list is there again a moment later.
logins_stale = { -ai-model-routing } can’t use its list of sign-ins and keys, because it’s out of date.
    .help = { $computer ->
        [here] Try again in a moment. If this lasts, check that the { -credential-vault } is running on this computer.
        [unnamed] Try again in a moment. If this lasts, check that the { -credential-vault } is running on that computer.
       *[other] Try again in a moment. If this lasts, check that the { -credential-vault } is running on { $computer }.
    }
# Without a price nobody can say what a request will cost, so none is sent.
prices_pending = The prices of the models aren’t loaded yet, so nothing new can start.
    .help = Try again in a moment.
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
# The request is one to an AI model. What waits is the question whether it may cost more than the limit.
spending_approval_pending = This request is waiting for permission to spend more.
    .help = Review the pending approval.
spending_check_refused = The spending check didn’t allow this request.
    .help = Check the spending settings.
spending_limit = { $until ->
        [missing] A spending limit prevents this request.
       *[other] A spending limit prevents this request. The next period begins at { $until }.
    }
    .help = Check the limit or wait for the next spending period.
spending_totals_unavailable = Spending on other computers couldn’t be checked.
    .help = Check the connection on those computers.
