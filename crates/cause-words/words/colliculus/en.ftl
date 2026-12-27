# Voice and Media: voice messages, dictation, calls with a Fonso, and pictures, videos and speech that a Fonso makes.
# { $provider } is the person’s key or sign-in there, { $company } the company itself. Both are missing when nobody knows which one it was.
account_not_confirmed = The account for this couldn’t be confirmed in time.
    .help = Try again.
app_request_unusable = The app asked for something that this version of { -voice-and-media } can’t do.
    .help = Update { -cortexkit } and the app.
bus_unreachable = { -voice-and-media } can’t reach the { -message-bus }.
    .help = Everything goes on working, but costs may show up later.
call_dropped = { $company ->
        [missing] The connection of this call was lost.
       *[other] The connection of this call to { $company } was lost.
    }
    .help = Call again.
call_model_needs_app_update = This version of the app can’t use the chosen call model.
    .help = Update the app, or choose another call model.
call_model_needs_update = Calls are off, because this version of { -cortexkit } can’t use the chosen call model.
    .help = Update { -cortexkit }, or choose the default call model.
call_model_not_ready = The chosen call model isn’t ready yet.
    .help = This usually takes less than a minute.
call_over = This call has already ended.
calls_full = Too many calls and dictations are running at the same time.
    .help = End one of them, then try again.
# Company networks and some antivirus programs look into connections and use a certificate of their own for it.
certificate_untrusted = { $company ->
        [missing] There’s no safe connection to this provider, because its certificate can’t be trusted.
       *[other] There’s no safe connection to { $company }, because its certificate can’t be trusted.
    }
    .help = Check the date and the time of the computer. If your network or an antivirus program looks into connections, its certificate has to be on the computer’s list of trusted ones.
engine_switched_off = { $model ->
        [missing] A model is switched off for up to a day, because its answers couldn’t be read.
       *[other] { $model } is switched off for up to a day, because its answers couldn’t be read.
    }
    .help = Choose another model until then.
file_kind_unusable = This model can’t use this kind of file.
    .help = Choose another model, or save the file in another format.
fonso_cannot_take_calls = { $fonso ->
        [missing] This Fonso can’t take calls yet.
       *[other] { $fonso } can’t take calls yet.
    }
fonso_has_no_chat = { $fonso ->
        [missing] { $computer ->
            [here] This Fonso has no chat here that a call could join.
            [unnamed] This Fonso has no chat on that computer that a call could join.
           *[other] This Fonso has no chat on { $computer } that a call could join.
        }
       *[other] { $computer ->
            [here] { $fonso } has no chat here that a call could join.
            [unnamed] { $fonso } has no chat on that computer that a call could join.
           *[other] { $fonso } has no chat on { $computer } that a call could join.
        }
    }
fonso_not_ready_for_call = { $fonso ->
        [missing] This Fonso can’t take calls right now.
       *[other] { $fonso } can’t take calls right now.
    }
    .help = Try again in a moment.
internal_fault = { -voice-and-media } couldn’t do this because of a fault of its own.
    .help = If it happens again, let { -cortexkit } check itself.
    .command = ck doctor
key_not_for_this = { $provider ->
        [missing] The saved key can’t be used for this.
       *[other] The key saved for { $provider } can’t be used for this.
    }
    .help = Save a new key, or choose a model of another provider.
key_refused = { $company ->
        [missing] The provider doesn’t accept the saved key.
       *[other] { $company } doesn’t accept the saved key.
    }
    .help = Save a new key.
key_spending_limit_reached = The spending limit for this key is reached.
    .help = { $resets_at ->
        [missing] Raise the limit, wait for its next period, or choose a model of another provider.
       *[other] Raise the limit, wait until { $resets_at }, when it starts anew, or choose a model of another provider.
    }
keys_unreadable = The saved keys can’t be read at the moment.
    .help = If the vault is locked, unlock it.
language_unknown_to_model = This model doesn’t know the language.
    .help = Choose another model.
local_engine_busy = { -local-ai-engine } has no room for this at the moment.
    .help = Try again in a few minutes.
local_engine_unavailable = { -local-ai-engine } can’t turn this into text at the moment.
    .help = Check that it’s running, or use an online service for voice messages.
model_list_unchecked = It can’t be checked at the moment whether the list of models is still valid, so it isn’t used.
    .help = Try again in a few minutes.
model_list_withdrawn = The list of models was withdrawn to protect you, so it isn’t used any more.
    .help = Update { -model-catalog }.
no_model_available = No model can take this at the moment.
    .help = Try again later, or choose another model.
no_words_found = No words were found in the recording.
    .help = Speak closer to the microphone, then try again.
not_allowed_here = This app isn’t allowed to do this.
out_of_time = This took longer than it was allowed to.
part_unavailable = Another part of { -cortexkit } doesn’t answer at the moment.
    .help = Try again in a moment.
provider_answer_unusable = { $company ->
        [missing] The provider didn’t send a usable result.
       *[other] { $company } didn’t send a usable result.
    }
    .help = It may have cost something. You can choose another model.
provider_credit_used_up = { $company ->
        [missing] The account at the provider has no credit left, or a payment failed.
       *[other] The account at { $company } has no credit left, or a payment failed.
    }
    .help = Add credit there, or choose a model of another provider.
provider_limit_reached = { $company ->
        [missing] The provider takes no more requests from this account for now.
       *[other] { $company } takes no more requests from this account for now.
    }
    .help = Try again in a few minutes.
provider_refused = { $company ->
        [missing] The provider refused this.
       *[other] { $company } refused this.
    }
    .help = Change what you asked for, or choose another model.
provider_too_slow = { $company ->
        [missing] The provider took too long, so this was stopped.
       *[other] { $company } took too long, so this was stopped.
    }
    .help = It may have cost something.
provider_unavailable = { $company ->
        [missing] The provider can’t be reached, or has a fault at the moment.
       *[other] { $company } can’t be reached, or has a fault at the moment.
    }
    .help = Try again in a few minutes, or choose a model of another provider.
# The network of a company often lets programs reach the internet only through a proxy.
proxy_refused = { $company ->
        [missing] Your network’s proxy doesn’t let this connection through.
       *[other] Your network’s proxy doesn’t let connections to { $company } through.
    }
    .help = Ask whoever runs your network to allow it.
proxy_sign_in = { $company ->
        [missing] Your network’s proxy wants a sign-in, so there’s no connection.
       *[other] Your network’s proxy wants a sign-in, so { $company } can’t be reached.
    }
    .help = Ask whoever runs your network to let { -cortexkit } through without one.
proxy_unreachable = { $company ->
        [missing] Your network’s proxy doesn’t answer, so there’s no connection.
       *[other] Your network’s proxy doesn’t answer, so { $company } can’t be reached.
    }
    .help = Check its address in the network settings of the computer, or ask whoever runs your network.
restarted = { -voice-and-media } stopped or restarted before this was finished.
result_gone = This result isn’t kept any more.
    .help = Results are kept for one day.
routing_unavailable = { -ai-model-routing } doesn’t answer, so no model could be chosen.
    .help = Try again in a moment.
speech_model_missing = { $model ->
        [missing] The model that turns voice messages into text isn’t installed any more.
       *[other] { $model }, the model that turns voice messages into text, isn’t installed any more.
    }
    .help = Download it again, or choose another one.
spending_approval_open = This goes over one of your spending limits and waits for your approval.
    .help = Answer the question first, then ask for it again.
spending_limit_reached = One of your spending limits is reached.
    .help = { $resets_at ->
        [missing] Raise the limit, or wait for its next period.
       *[other] Raise the limit, or wait until { $resets_at }, when it starts anew.
    }
spending_not_checked = Your spending limits couldn’t be checked.
    .help = Try again in a moment.
spending_refused = { -spending-tracker } didn’t allow this.
    .help = Check your spending limits.
spending_total_unknown = It isn’t known at the moment what your other computers have spent, so your limit can’t be checked.
    .help = Try again when your other computers are connected.
spending_unsettled = { -spending-tracker } is still adding up what you’ve spent so far, so your limits can’t be checked yet.
    .help = Try again in a moment.
starting = { -voice-and-media } is starting.
    .help = Try again in a moment.
stays_on_devices = { $kind ->
        [missing] Your privacy settings keep this on your own devices.
        [voice_message] Your privacy settings keep voice messages on your own devices.
        [dictation] Your privacy settings keep dictation on your own devices.
        [speech] Your privacy settings keep texts to be read aloud on your own devices.
        [image] Your privacy settings keep what you ask pictures for on your own devices.
        [video] Your privacy settings keep what you ask videos for on your own devices.
       *[other] Your privacy settings keep this on your own devices.
    }
    .help = To use an online service for it, change that setting.
too_large_for_model = This is too large or too long for this model.
    .help = Choose another model, or split it.
too_many_waiting = Too many requests are waiting.
    .help = Try again in a few minutes.
upload_incomplete = The recording or the file didn’t arrive completely.
    .help = Send it again.
