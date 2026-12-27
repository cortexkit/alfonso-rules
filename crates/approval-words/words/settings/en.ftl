### Words for the settings approval.
### A change named on the card is not necessarily in use yet. Distinguish what is in the file, what is waiting, and what the app cannot read.

# Applies core — in the description of a settings change.
# $home: studio or an unnamed computer.
applies_core = { $home ->
    [unnamed] Applies when CortexKit restarts on the computer
   *[other] Applies when CortexKit restarts on { $home }
}

# Applies new chats — in the description of a settings change.
applies_new_chats = Applies to new chats

# Applies next — in the description of a settings change.
# $module: Usage Limits.
applies_next = { $module ->
    [aft] Applies the next time { -agent-foundational-toolkit } starts
    [astrocyte] Applies the next time { -spending-tracker } starts
    [basal] Applies the next time { -automations } starts
    [broca] Applies the next time { -model-runner } starts
    [callosum] Applies the next time { -connected-devices } starts
    [cerebellum] Applies the next time { -browser-and-computer-use } starts
    [cingulate] Applies the next time { -approvals } starts
    [ckbus] Applies the next time { -message-bus } starts
    [claustrum] Applies the next time { -credential-vault } starts
    [colliculus] Applies the next time { -voice-and-media } starts
    [core] Applies the next time { -cortexkit } starts
    [engram] Applies the next time { -backup-and-restore } starts
    [entorhinal] Applies the next time { -fonsos-and-projects } starts
    [fusiform] Applies the next time { -model-catalog } starts
    [inspect] Applies the next time { -process-inspector } starts
    [insula] Applies the next time { -usage-limits } starts
    [magic_context] Applies the next time { -context-and-memory-manager } starts
    [motor] Applies the next time { -remote-builds } starts
    [nats_hub] Applies the next time { -message-bus-hub } starts
    [nats_server] Applies the next time { -message-bus-server } starts
    [occipital] Applies the next time { -chat-views } starts
   *[other_service] Applies the next time { -unnamed-service } starts
    [plexus] Applies the next time { -service-connections } starts
    [prefrontal] Applies the next time { -agent-coordination } starts
    [striatum] Applies the next time { -ai-model-routing } starts
    [mcp] Applies the next time { -mcp-gateway } starts
    [synapse] Applies the next time { -local-ai-engine } starts
    [thalamus] Applies the next time { -third-party-harnesses } starts
    [wernicke] Applies the next time { -chat-bots } starts
}

# Applies now — in the description of a settings change.
applies_now = Applies right away

# Applies reconnect — in the description of a settings change.
# $module: Usage Limits.
applies_reconnect = { $module ->
    [aft] Applies when { -agent-foundational-toolkit } reconnects
    [astrocyte] Applies when { -spending-tracker } reconnects
    [basal] Applies when { -automations } reconnects
    [broca] Applies when { -model-runner } reconnects
    [callosum] Applies when { -connected-devices } reconnects
    [cerebellum] Applies when { -browser-and-computer-use } reconnects
    [cingulate] Applies when { -approvals } reconnects
    [ckbus] Applies when { -message-bus } reconnects
    [claustrum] Applies when { -credential-vault } reconnects
    [colliculus] Applies when { -voice-and-media } reconnects
    [core] Applies when { -cortexkit } reconnects
    [engram] Applies when { -backup-and-restore } reconnects
    [entorhinal] Applies when { -fonsos-and-projects } reconnects
    [fusiform] Applies when { -model-catalog } reconnects
    [inspect] Applies when { -process-inspector } reconnects
    [insula] Applies when { -usage-limits } reconnects
    [magic_context] Applies when { -context-and-memory-manager } reconnects
    [motor] Applies when { -remote-builds } reconnects
    [nats_hub] Applies when { -message-bus-hub } reconnects
    [nats_server] Applies when { -message-bus-server } reconnects
    [occipital] Applies when { -chat-views } reconnects
   *[other_service] Applies when { -unnamed-service } reconnects
    [plexus] Applies when { -service-connections } reconnects
    [prefrontal] Applies when { -agent-coordination } reconnects
    [striatum] Applies when { -ai-model-routing } reconnects
    [mcp] Applies when { -mcp-gateway } reconnects
    [synapse] Applies when { -local-ai-engine } reconnects
    [thalamus] Applies when { -third-party-harnesses } reconnects
    [wernicke] Applies when { -chat-bots } reconnects
}

# Applies restart — in the description of a settings change.
# $module: Usage Limits.
applies_restart = { $module ->
    [aft] Applies when { -agent-foundational-toolkit } restarts
    [astrocyte] Applies when { -spending-tracker } restarts
    [basal] Applies when { -automations } restarts
    [broca] Applies when { -model-runner } restarts
    [callosum] Applies when { -connected-devices } restarts
    [cerebellum] Applies when { -browser-and-computer-use } restarts
    [cingulate] Applies when { -approvals } restarts
    [ckbus] Applies when { -message-bus } restarts
    [claustrum] Applies when { -credential-vault } restarts
    [colliculus] Applies when { -voice-and-media } restarts
    [core] Applies when { -cortexkit } restarts
    [engram] Applies when { -backup-and-restore } restarts
    [entorhinal] Applies when { -fonsos-and-projects } restarts
    [fusiform] Applies when { -model-catalog } restarts
    [inspect] Applies when { -process-inspector } restarts
    [insula] Applies when { -usage-limits } restarts
    [magic_context] Applies when { -context-and-memory-manager } restarts
    [motor] Applies when { -remote-builds } restarts
    [nats_hub] Applies when { -message-bus-hub } restarts
    [nats_server] Applies when { -message-bus-server } restarts
    [occipital] Applies when { -chat-views } restarts
   *[other_service] Applies when { -unnamed-service } restarts
    [plexus] Applies when { -service-connections } restarts
    [prefrontal] Applies when { -agent-coordination } restarts
    [striatum] Applies when { -ai-model-routing } restarts
    [mcp] Applies when { -mcp-gateway } restarts
    [synapse] Applies when { -local-ai-engine } restarts
    [thalamus] Applies when { -third-party-harnesses } restarts
    [wernicke] Applies when { -chat-bots } restarts
}

# Applies unknown — in the description of a settings change.
applies_unknown = It isn’t known when this applies

# Above a setting that changed, or above the author’s own note. Don’t imply that a command deliberately changed it.
# $asker is the kind of author. $fonso can be Juniper or unnamed.
changed_by = { $asker ->
    [worker] { $fonso ->
        [unnamed] Changed by one of a Fonso’s workers
       *[other] Changed by one of { $fonso }’s workers
    }
    [quick] Changed in a quick session
   *[other] { $fonso ->
        [unnamed] Changed by a Fonso
       *[other] Changed by { $fonso }
    }
}

# Changed others — in the settings approval.
changed_others = A person or another program changed it, too.

# Changed unknown — in the settings approval.
changed_unknown = It isn’t known who changed it.

# Above a setting that changed, or above the author’s own note. Don’t imply that a command deliberately changed it.
# $asker is the kind of author. $fonso can be Juniper or unnamed.
changed_while = { $asker ->
    [worker] { $fonso ->
        [unnamed] Changed while a command of one of a Fonso’s workers ran.
       *[other] Changed while a command of one of { $fonso }’s workers ran.
    }
    [quick] Changed while a command of a quick session ran.
   *[other] { $fonso ->
        [unnamed] Changed while a command of a Fonso ran.
       *[other] Changed while a command of { $fonso } ran.
    }
}

# Above a setting that changed, or above the author’s own note. Don’t imply that a command deliberately changed it.
# $asker is the kind of author. $fonso can be Juniper or unnamed. $text is the saved note, for example “Tidy up”.
changed_wrote = { $asker ->
    [worker] The worker wrote: “{ $text }”
    [quick] The quick session wrote: “{ $text }”
   *[other] { $fonso ->
        [unnamed] A Fonso wrote: “{ $text }”
       *[other] { $fonso } wrote: “{ $text }”
    }
}

# Effect core — in the note saying what a settings change would do.
# $home: studio or an unnamed computer.
effect_core = { $home ->
    [unnamed] Restarts CortexKit on the computer
   *[other] Restarts CortexKit on { $home }
}

# Effect goes back — in the settings approval.
effect_goes_back = The settings go back to an earlier version.

# Effect matches — in the settings approval.
effect_matches = Afterwards, the computer applies the new settings. Parts of CortexKit may start, stop or restart to match them.

# Effect reconnect — in the note saying what a settings change would do.
# $module: Usage Limits.
effect_reconnect = { $module ->
    [aft] The open connections of { -agent-foundational-toolkit } close and open again.
    [astrocyte] The open connections of { -spending-tracker } close and open again.
    [basal] The open connections of { -automations } close and open again.
    [broca] The open connections of { -model-runner } close and open again.
    [callosum] The open connections of { -connected-devices } close and open again.
    [cerebellum] The open connections of { -browser-and-computer-use } close and open again.
    [cingulate] The open connections of { -approvals } close and open again.
    [ckbus] The open connections of { -message-bus } close and open again.
    [claustrum] The open connections of { -credential-vault } close and open again.
    [colliculus] The open connections of { -voice-and-media } close and open again.
    [core] The open connections of { -cortexkit } close and open again.
    [engram] The open connections of { -backup-and-restore } close and open again.
    [entorhinal] The open connections of { -fonsos-and-projects } close and open again.
    [fusiform] The open connections of { -model-catalog } close and open again.
    [inspect] The open connections of { -process-inspector } close and open again.
    [insula] The open connections of { -usage-limits } close and open again.
    [magic_context] The open connections of { -context-and-memory-manager } close and open again.
    [motor] The open connections of { -remote-builds } close and open again.
    [nats_hub] The open connections of { -message-bus-hub } close and open again.
    [nats_server] The open connections of { -message-bus-server } close and open again.
    [occipital] The open connections of { -chat-views } close and open again.
   *[other_service] The open connections of { -unnamed-service } close and open again.
    [plexus] The open connections of { -service-connections } close and open again.
    [prefrontal] The open connections of { -agent-coordination } close and open again.
    [striatum] The open connections of { -ai-model-routing } close and open again.
    [mcp] The open connections of { -mcp-gateway } close and open again.
    [synapse] The open connections of { -local-ai-engine } close and open again.
    [thalamus] The open connections of { -third-party-harnesses } close and open again.
    [wernicke] The open connections of { -chat-bots } close and open again.
}

# Effect restart — in the note saying what a settings change would do.
# $module: Usage Limits.
effect_restart = { $module ->
    [aft] Restarts { -agent-foundational-toolkit }
    [astrocyte] Restarts { -spending-tracker }
    [basal] Restarts { -automations }
    [broca] Restarts { -model-runner }
    [callosum] Restarts { -connected-devices }
    [cerebellum] Restarts { -browser-and-computer-use }
    [cingulate] Restarts { -approvals }
    [ckbus] Restarts { -message-bus }
    [claustrum] Restarts { -credential-vault }
    [colliculus] Restarts { -voice-and-media }
    [core] Restarts { -cortexkit }
    [engram] Restarts { -backup-and-restore }
    [entorhinal] Restarts { -fonsos-and-projects }
    [fusiform] Restarts { -model-catalog }
    [inspect] Restarts { -process-inspector }
    [insula] Restarts { -usage-limits }
    [magic_context] Restarts { -context-and-memory-manager }
    [motor] Restarts { -remote-builds }
    [nats_hub] Restarts { -message-bus-hub }
    [nats_server] Restarts { -message-bus-server }
    [occipital] Restarts { -chat-views }
   *[other_service] Restarts { -unnamed-service }
    [plexus] Restarts { -service-connections }
    [prefrontal] Restarts { -agent-coordination }
    [striatum] Restarts { -ai-model-routing }
    [mcp] Restarts { -mcp-gateway }
    [synapse] Restarts { -local-ai-engine }
    [thalamus] Restarts { -third-party-harnesses }
    [wernicke] Restarts { -chat-bots }
}

# Effect together — in the note saying what a settings change would do.
# $module: Usage Limits.
effect_together = { $module ->
    [aft] All new settings of { -agent-foundational-toolkit } take effect together.
    [astrocyte] All new settings of { -spending-tracker } take effect together.
    [basal] All new settings of { -automations } take effect together.
    [broca] All new settings of { -model-runner } take effect together.
    [callosum] All new settings of { -connected-devices } take effect together.
    [cerebellum] All new settings of { -browser-and-computer-use } take effect together.
    [cingulate] All new settings of { -approvals } take effect together.
    [ckbus] All new settings of { -message-bus } take effect together.
    [claustrum] All new settings of { -credential-vault } take effect together.
    [colliculus] All new settings of { -voice-and-media } take effect together.
    [core] All new settings of { -cortexkit } take effect together.
    [engram] All new settings of { -backup-and-restore } take effect together.
    [entorhinal] All new settings of { -fonsos-and-projects } take effect together.
    [fusiform] All new settings of { -model-catalog } take effect together.
    [inspect] All new settings of { -process-inspector } take effect together.
    [insula] All new settings of { -usage-limits } take effect together.
    [magic_context] All new settings of { -context-and-memory-manager } take effect together.
    [motor] All new settings of { -remote-builds } take effect together.
    [nats_hub] All new settings of { -message-bus-hub } take effect together.
    [nats_server] All new settings of { -message-bus-server } take effect together.
    [occipital] All new settings of { -chat-views } take effect together.
   *[other_service] All new settings of { -unnamed-service } take effect together.
    [plexus] All new settings of { -service-connections } take effect together.
    [prefrontal] All new settings of { -agent-coordination } take effect together.
    [striatum] All new settings of { -ai-model-routing } take effect together.
    [mcp] All new settings of { -mcp-gateway } take effect together.
    [synapse] All new settings of { -local-ai-engine } take effect together.
    [thalamus] All new settings of { -third-party-harnesses } take effect together.
    [wernicke] All new settings of { -chat-bots } take effect together.
}

# Effect waits core — in the note saying what a settings change would do.
# $home: studio or an unnamed computer.
effect_waits_core = { $home ->
    [unnamed] Waits until CortexKit restarts on the computer.
   *[other] Waits until CortexKit restarts on { $home }.
}

# Effect waits start — in the note saying what a settings change would do.
# $module: Usage Limits.
effect_waits_start = { $module ->
    [aft] { -agent-foundational-toolkit } isn’t running, so this waits until it starts.
    [astrocyte] { -spending-tracker } isn’t running, so this waits until it starts.
    [basal] { -automations } isn’t running, so this waits until it starts.
    [broca] { -model-runner } isn’t running, so this waits until it starts.
    [callosum] { -connected-devices } isn’t running, so this waits until it starts.
    [cerebellum] { -browser-and-computer-use } isn’t running, so this waits until it starts.
    [cingulate] { -approvals } isn’t running, so this waits until it starts.
    [ckbus] { -message-bus } isn’t running, so this waits until it starts.
    [claustrum] { -credential-vault } isn’t running, so this waits until it starts.
    [colliculus] { -voice-and-media } isn’t running, so this waits until it starts.
    [core] { -cortexkit } isn’t running, so this waits until it starts.
    [engram] { -backup-and-restore } isn’t running, so this waits until it starts.
    [entorhinal] { -fonsos-and-projects } isn’t running, so this waits until it starts.
    [fusiform] { -model-catalog } isn’t running, so this waits until it starts.
    [inspect] { -process-inspector } isn’t running, so this waits until it starts.
    [insula] { -usage-limits } isn’t running, so this waits until it starts.
    [magic_context] { -context-and-memory-manager } isn’t running, so this waits until it starts.
    [motor] { -remote-builds } isn’t running, so this waits until it starts.
    [nats_hub] { -message-bus-hub } isn’t running, so this waits until it starts.
    [nats_server] { -message-bus-server } isn’t running, so this waits until it starts.
    [occipital] { -chat-views } isn’t running, so this waits until it starts.
   *[other_service] { -unnamed-service } isn’t running, so this waits until it starts.
    [plexus] { -service-connections } isn’t running, so this waits until it starts.
    [prefrontal] { -agent-coordination } isn’t running, so this waits until it starts.
    [striatum] { -ai-model-routing } isn’t running, so this waits until it starts.
    [mcp] { -mcp-gateway } isn’t running, so this waits until it starts.
    [synapse] { -local-ai-engine } isn’t running, so this waits until it starts.
    [thalamus] { -third-party-harnesses } isn’t running, so this waits until it starts.
    [wernicke] { -chat-bots } isn’t running, so this waits until it starts.
}

# File adopts — in the settings approval.
file_adopts = Accepts this file as it was changed by hand

# File gone — in the settings approval.
file_gone = Accepts that this file is gone

# File writes — in the settings approval.
file_writes = Changes this file

# Folders projects — in the settings approval.
folders_projects = Projects

# Policy file — in the details of a settings request about policy.
# $module: Usage Limits.
policy_file = { $module ->
    [aft] The settings file of { -agent-foundational-toolkit }
    [astrocyte] The settings file of { -spending-tracker }
    [basal] The settings file of { -automations }
    [broca] The settings file of { -model-runner }
    [callosum] The settings file of { -connected-devices }
    [cerebellum] The settings file of { -browser-and-computer-use }
    [cingulate] The settings file of { -approvals }
    [ckbus] The settings file of { -message-bus }
    [claustrum] The settings file of { -credential-vault }
    [colliculus] The settings file of { -voice-and-media }
    [core] The settings file of { -cortexkit }
    [engram] The settings file of { -backup-and-restore }
    [entorhinal] The settings file of { -fonsos-and-projects }
    [fusiform] The settings file of { -model-catalog }
    [inspect] The settings file of { -process-inspector }
    [insula] The settings file of { -usage-limits }
    [magic_context] The settings file of { -context-and-memory-manager }
    [motor] The settings file of { -remote-builds }
    [nats_hub] The settings file of { -message-bus-hub }
    [nats_server] The settings file of { -message-bus-server }
    [occipital] The settings file of { -chat-views }
   *[other_service] The settings file of { -unnamed-service }
    [plexus] The settings file of { -service-connections }
    [prefrontal] The settings file of { -agent-coordination }
    [striatum] The settings file of { -ai-model-routing }
    [mcp] The settings file of { -mcp-gateway }
    [synapse] The settings file of { -local-ai-engine }
    [thalamus] The settings file of { -third-party-harnesses }
    [wernicke] The settings file of { -chat-bots }
}

# Policy hidden — in the details of a settings request about policy.
policy_hidden = Changes. Its contents are hidden, so they can’t be shown here.

# Policy own — in the details of a settings request about policy.
policy_own = CortexKit’s own settings

# Policy permissions — in the details of a settings request about policy.
# $module: Usage Limits.
policy_permissions = { $module ->
    [aft] What { -agent-foundational-toolkit } says it needs
    [astrocyte] What { -spending-tracker } says it needs
    [basal] What { -automations } says it needs
    [broca] What { -model-runner } says it needs
    [callosum] What { -connected-devices } says it needs
    [cerebellum] What { -browser-and-computer-use } says it needs
    [cingulate] What { -approvals } says it needs
    [ckbus] What { -message-bus } says it needs
    [claustrum] What { -credential-vault } says it needs
    [colliculus] What { -voice-and-media } says it needs
    [core] What { -cortexkit } says it needs
    [engram] What { -backup-and-restore } says it needs
    [entorhinal] What { -fonsos-and-projects } says it needs
    [fusiform] What { -model-catalog } says it needs
    [inspect] What { -process-inspector } says it needs
    [insula] What { -usage-limits } says it needs
    [magic_context] What { -context-and-memory-manager } says it needs
    [motor] What { -remote-builds } says it needs
    [nats_hub] What { -message-bus-hub } says it needs
    [nats_server] What { -message-bus-server } says it needs
    [occipital] What { -chat-views } says it needs
   *[other_service] What { -unnamed-service } says it needs
    [plexus] What { -service-connections } says it needs
    [prefrontal] What { -agent-coordination } says it needs
    [striatum] What { -ai-model-routing } says it needs
    [mcp] What { -mcp-gateway } says it needs
    [synapse] What { -local-ai-engine } says it needs
    [thalamus] What { -third-party-harnesses } says it needs
    [wernicke] What { -chat-bots } says it needs
}

# Policy program — in the details of a settings request about policy.
# $module: Usage Limits.
policy_program = { $module ->
    [aft] The approved program of { -agent-foundational-toolkit }
    [astrocyte] The approved program of { -spending-tracker }
    [basal] The approved program of { -automations }
    [broca] The approved program of { -model-runner }
    [callosum] The approved program of { -connected-devices }
    [cerebellum] The approved program of { -browser-and-computer-use }
    [cingulate] The approved program of { -approvals }
    [ckbus] The approved program of { -message-bus }
    [claustrum] The approved program of { -credential-vault }
    [colliculus] The approved program of { -voice-and-media }
    [core] The approved program of { -cortexkit }
    [engram] The approved program of { -backup-and-restore }
    [entorhinal] The approved program of { -fonsos-and-projects }
    [fusiform] The approved program of { -model-catalog }
    [inspect] The approved program of { -process-inspector }
    [insula] The approved program of { -usage-limits }
    [magic_context] The approved program of { -context-and-memory-manager }
    [motor] The approved program of { -remote-builds }
    [nats_hub] The approved program of { -message-bus-hub }
    [nats_server] The approved program of { -message-bus-server }
    [occipital] The approved program of { -chat-views }
   *[other_service] The approved program of { -unnamed-service }
    [plexus] The approved program of { -service-connections }
    [prefrontal] The approved program of { -agent-coordination }
    [striatum] The approved program of { -ai-model-routing }
    [mcp] The approved program of { -mcp-gateway }
    [synapse] The approved program of { -local-ai-engine }
    [thalamus] The approved program of { -third-party-harnesses }
    [wernicke] The approved program of { -chat-bots }
}

# Policy same — in the details of a settings request about policy.
policy_same = No setting changes.

# Program none — in the old or proposed startup command.
program_none = No program

# Program unreadable — in the old or proposed startup command.
program_unreadable = Something that this app can’t show

# Replaces unreadable — in the settings approval.
# $home: studio or an unnamed computer; $module: Usage Limits.
replaces_unreadable = { $module ->
    [aft] { $home ->
        [unnamed] The settings of { -agent-foundational-toolkit } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -agent-foundational-toolkit } on { $home } can’t be read. Approving replaces them completely.
    }
    [astrocyte] { $home ->
        [unnamed] The settings of { -spending-tracker } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -spending-tracker } on { $home } can’t be read. Approving replaces them completely.
    }
    [basal] { $home ->
        [unnamed] The settings of { -automations } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -automations } on { $home } can’t be read. Approving replaces them completely.
    }
    [broca] { $home ->
        [unnamed] The settings of { -model-runner } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -model-runner } on { $home } can’t be read. Approving replaces them completely.
    }
    [callosum] { $home ->
        [unnamed] The settings of { -connected-devices } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -connected-devices } on { $home } can’t be read. Approving replaces them completely.
    }
    [cerebellum] { $home ->
        [unnamed] The settings of { -browser-and-computer-use } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -browser-and-computer-use } on { $home } can’t be read. Approving replaces them completely.
    }
    [cingulate] { $home ->
        [unnamed] The settings of { -approvals } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -approvals } on { $home } can’t be read. Approving replaces them completely.
    }
    [ckbus] { $home ->
        [unnamed] The settings of { -message-bus } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -message-bus } on { $home } can’t be read. Approving replaces them completely.
    }
    [claustrum] { $home ->
        [unnamed] The settings of { -credential-vault } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -credential-vault } on { $home } can’t be read. Approving replaces them completely.
    }
    [colliculus] { $home ->
        [unnamed] The settings of { -voice-and-media } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -voice-and-media } on { $home } can’t be read. Approving replaces them completely.
    }
    [core] { $home ->
        [unnamed] The settings of { -cortexkit } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -cortexkit } on { $home } can’t be read. Approving replaces them completely.
    }
    [engram] { $home ->
        [unnamed] The settings of { -backup-and-restore } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -backup-and-restore } on { $home } can’t be read. Approving replaces them completely.
    }
    [entorhinal] { $home ->
        [unnamed] The settings of { -fonsos-and-projects } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -fonsos-and-projects } on { $home } can’t be read. Approving replaces them completely.
    }
    [fusiform] { $home ->
        [unnamed] The settings of { -model-catalog } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -model-catalog } on { $home } can’t be read. Approving replaces them completely.
    }
    [inspect] { $home ->
        [unnamed] The settings of { -process-inspector } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -process-inspector } on { $home } can’t be read. Approving replaces them completely.
    }
    [insula] { $home ->
        [unnamed] The settings of { -usage-limits } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -usage-limits } on { $home } can’t be read. Approving replaces them completely.
    }
    [magic_context] { $home ->
        [unnamed] The settings of { -context-and-memory-manager } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -context-and-memory-manager } on { $home } can’t be read. Approving replaces them completely.
    }
    [motor] { $home ->
        [unnamed] The settings of { -remote-builds } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -remote-builds } on { $home } can’t be read. Approving replaces them completely.
    }
    [nats_hub] { $home ->
        [unnamed] The settings of { -message-bus-hub } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -message-bus-hub } on { $home } can’t be read. Approving replaces them completely.
    }
    [nats_server] { $home ->
        [unnamed] The settings of { -message-bus-server } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -message-bus-server } on { $home } can’t be read. Approving replaces them completely.
    }
    [occipital] { $home ->
        [unnamed] The settings of { -chat-views } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -chat-views } on { $home } can’t be read. Approving replaces them completely.
    }
   *[other_service] { $home ->
        [unnamed] The settings of { -unnamed-service } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -unnamed-service } on { $home } can’t be read. Approving replaces them completely.
    }
    [plexus] { $home ->
        [unnamed] The settings of { -service-connections } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -service-connections } on { $home } can’t be read. Approving replaces them completely.
    }
    [prefrontal] { $home ->
        [unnamed] The settings of { -agent-coordination } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -agent-coordination } on { $home } can’t be read. Approving replaces them completely.
    }
    [striatum] { $home ->
        [unnamed] The settings of { -ai-model-routing } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -ai-model-routing } on { $home } can’t be read. Approving replaces them completely.
    }
    [mcp] { $home ->
        [unnamed] The settings of { -mcp-gateway } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -mcp-gateway } on { $home } can’t be read. Approving replaces them completely.
    }
    [synapse] { $home ->
        [unnamed] The settings of { -local-ai-engine } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -local-ai-engine } on { $home } can’t be read. Approving replaces them completely.
    }
    [thalamus] { $home ->
        [unnamed] The settings of { -third-party-harnesses } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -third-party-harnesses } on { $home } can’t be read. Approving replaces them completely.
    }
    [wernicke] { $home ->
        [unnamed] The settings of { -chat-bots } on the computer can’t be read. Approving replaces them completely.
       *[other] The settings of { -chat-bots } on { $home } can’t be read. Approving replaces them completely.
    }
}

# Safety from to — in the settings approval.
# $after: the proposed value; $before: the value in use now.
safety_from_to = { WORDS($before, -safety-level) } → { WORDS($after, -safety-level) }

# The safety level the settings request names when it does not name a previous level.
# $after can be open, balanced, careful, locked or custom. This does not say the level has taken effect.
safety_value = { WORDS($after, -safety-level) }

# Scope project — in the settings approval.
scope_project = Project

# Scope workspace — in the settings approval.
scope_workspace = Workspace

# Settings empty — in the app’s label for a settings value.
settings_empty = empty

# Settings exact — in the settings approval.
settings_exact = Exact values

# Settings files — in the settings approval.
settings_files = Settings files

# Settings hidden — in the settings approval.
settings_hidden = a hidden value

# Settings hidden other — in the settings approval.
settings_hidden_other = a different hidden value

# Settings hidden same — in the settings approval.
settings_hidden_same = the same hidden value

# Settings hidden unknown — in the settings approval.
settings_hidden_unknown = hidden, can’t tell

# Settings keep note — in the settings approval.
settings_keep_note = If you keep the approved ones, the file stays as it is and its new values have no effect.

# Settings loosens — in the description of a settings change.
settings_loosens = Loosens a protection

# Settings no — in the app’s label for a settings value.
settings_no = off

# Settings not set — in the app’s label for a settings value.
settings_not_set = not set

# Settings not shown — in the settings approval.
settings_not_shown = Parts this app can’t show

# Settings programs — in the settings approval.
settings_programs = Programs that will run

# Settings safety — in the settings approval.
settings_safety = Safety level

# Settings when — in the settings approval.
settings_when = When it takes effect

# Settings yes — in the app’s label for a settings value.
settings_yes = on

# Source — in the settings approval.
source = Source

# Source default — in the source label in the settings changes.
source_default = Default

# Source project — in the source label in the settings changes.
source_project = Project setting

# Source unknown — in the source label in the settings changes.
source_unknown = Set by something this app doesn’t know

# Source workspace — in the source label in the settings changes.
source_workspace = Workspace setting

# Source yours — in the source label in the settings changes.
source_yours = Your setting

# Starts changed active — in the settings approval.
starts_changed_active = It is running an older program. It restarts on this plan’s program.

# Starts changed target — in the settings approval.
starts_changed_target = Its program changed since that version. It restarts on the program now on disk.

# The heading of a group of settings for one CortexKit part. $module selects its shared name, such as Usage Limits.
module_title = { $module ->
    [aft] { -agent-foundational-toolkit }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [broca] { -model-runner }
    [callosum] { -connected-devices }
    [cerebellum] { -browser-and-computer-use }
    [cingulate] { -approvals }
    [ckbus] { -message-bus }
    [claustrum] { -credential-vault }
    [colliculus] { -voice-and-media }
    [core] { -cortexkit }
    [engram] { -backup-and-restore }
    [entorhinal] { -fonsos-and-projects }
    [fusiform] { -model-catalog }
    [inspect] { -process-inspector }
    [insula] { -usage-limits }
    [magic_context] { -context-and-memory-manager }
    [motor] { -remote-builds }
    [nats_hub] { -message-bus-hub }
    [nats_server] { -message-bus-server }
    [occipital] { -chat-views }
   *[other_service] { -unnamed-service }
    [plexus] { -service-connections }
    [prefrontal] { -agent-coordination }
    [striatum] { -ai-model-routing }
    [mcp] { -mcp-gateway }
    [synapse] { -local-ai-engine }
    [thalamus] { -third-party-harnesses }
    [wernicke] { -chat-bots }
}
