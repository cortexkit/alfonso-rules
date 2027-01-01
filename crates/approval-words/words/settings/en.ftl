### Words for the settings approval.
### A change named on the card is not necessarily in use yet. Distinguish what is in the file, what is waiting, and what the app cannot read.

# Beside one changed setting: when it will take effect if allowed, not what is already active.
# $home: computer that must restart CortexKit, e.g. studio, or unnamed.
applies_core = { $home ->
    [unnamed] Applies when CortexKit restarts on the computer
   *[other] Applies when CortexKit restarts on { $home }
}

# Timing label when the proposed setting affects new chats, not chats already open.
applies_new_chats = Applies to new chats

# Timing label when the part next starts, not a promise to start it immediately.
# $module: affected part, e.g. Usage Limits, or an unrecognized service.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] Applies the next time { -unnamed-service } starts
           *[other] Applies the next time “{ $service }” starts
        }
    [plexus] Applies the next time { -service-connections } starts
    [prefrontal] Applies the next time { -agent-coordination } starts
    [striatum] Applies the next time { -ai-model-routing } starts
    [mcp] Applies the next time { -mcp-gateway } starts
    [synapse] Applies the next time { -local-ai-engine } starts
    [thalamus] Applies the next time { -third-party-harnesses } starts
    [wernicke] Applies the next time { -chat-bots } starts
}

# Timing label when the approved value can take effect without waiting for a restart. Approval is still required.
applies_now = Applies right away

# Timing label when the affected part reconnects, not necessarily a full restart. $module: e.g. Service Connections.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] Applies when { -unnamed-service } reconnects
           *[other] Applies when “{ $service }” reconnects
        }
    [plexus] Applies when { -service-connections } reconnects
    [prefrontal] Applies when { -agent-coordination } reconnects
    [striatum] Applies when { -ai-model-routing } reconnects
    [mcp] Applies when { -mcp-gateway } reconnects
    [synapse] Applies when { -local-ai-engine } reconnects
    [thalamus] Applies when { -third-party-harnesses } reconnects
    [wernicke] Applies when { -chat-bots } reconnects
}

# Timing label when the affected part restarts, not all of CortexKit. $module: e.g. Usage Limits.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] Applies when { -unnamed-service } restarts
           *[other] Applies when “{ $service }” restarts
        }
    [plexus] Applies when { -service-connections } restarts
    [prefrontal] Applies when { -agent-coordination } restarts
    [striatum] Applies when { -ai-model-routing } restarts
    [mcp] Applies when { -mcp-gateway } restarts
    [synapse] Applies when { -local-ai-engine } restarts
    [thalamus] Applies when { -third-party-harnesses } restarts
    [wernicke] Applies when { -chat-bots } restarts
}

# Timing label for a change whose activation timing this app version cannot interpret. No promise of immediate effect.
applies_unknown = It isn’t known when this applies

# Attribution under a setting that changed, when the author is known to have changed it.
# $asker: Fonso, its worker or quick session; $fonso: e.g. Juniper, or unnamed. The change need not be active yet.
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

# Extra line when other actors also changed the same setting. It does not identify them.
changed_others = A person or another program changed it, too.

# Instead of an attribution when there are no known authors of this setting change.
changed_unknown = It isn’t known who changed it.

# Attribution when the setting changed while an author’s command ran, not necessarily by the author’s intent.
# $asker: Fonso, worker or quick session; $fonso: e.g. Juniper, or unnamed.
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

# Quoted note supplied by the known author, below the attribution, not an app claim.
# $asker: Fonso, worker or quick session; $fonso: Juniper or unnamed; $text: the author’s note, e.g. “Set the limit to 5”.
changed_wrote = { $asker ->
    [worker] The worker wrote: “{ $text }”
    [quick] The quick session wrote: “{ $text }”
   *[other] { $fonso ->
        [unnamed] A Fonso wrote: “{ $text }”
       *[other] { $fonso } wrote: “{ $text }”
    }
}

# Under the effects heading: a yes calls for restarting all of CortexKit on the named computer.
# $home: computer to restart CortexKit on, e.g. studio, or unnamed. Not a reboot of the computer.
effect_core = { $home ->
    [unnamed] Restarts CortexKit on the computer
   *[other] Restarts CortexKit on { $home }
}

# Under the effects heading when a yes would restore an earlier set of settings. Not necessarily earlier program files.
effect_goes_back = The settings go back to an earlier version.

# The computer aligns running parts with the settings of this plan, new or restored ones. Parts may change state; do not promise every part restarts.
effect_matches = Afterwards, the computer applies the new settings. Parts of CortexKit may start, stop or restart to match them.

# Effect of a yes on live connections of a single part; they close and reconnect.
# $module: affected part, e.g. Service Connections. Not a restart of all of CortexKit.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] The open connections of { -unnamed-service } close and open again.
           *[other] The open connections of “{ $service }” close and open again.
        }
    [plexus] The open connections of { -service-connections } close and open again.
    [prefrontal] The open connections of { -agent-coordination } close and open again.
    [striatum] The open connections of { -ai-model-routing } close and open again.
    [mcp] The open connections of { -mcp-gateway } close and open again.
    [synapse] The open connections of { -local-ai-engine } close and open again.
    [thalamus] The open connections of { -third-party-harnesses } close and open again.
    [wernicke] The open connections of { -chat-bots } close and open again.
}

# Effect of a yes when one part restarts. $module: part that restarts, e.g. Usage Limits.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] Restarts { -unnamed-service }
           *[other] Restarts “{ $service }”
        }
    [plexus] Restarts { -service-connections }
    [prefrontal] Restarts { -agent-coordination }
    [striatum] Restarts { -ai-model-routing }
    [mcp] Restarts { -mcp-gateway }
    [synapse] Restarts { -local-ai-engine }
    [thalamus] Restarts { -third-party-harnesses }
    [wernicke] Restarts { -chat-bots }
}

# Effect note when the approved new settings for one part take effect as a group.
# $module: the affected part, e.g. Usage Limits; not all parts or all settings in the app.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] All new settings of { -unnamed-service } take effect together.
           *[other] All new settings of “{ $service }” take effect together.
        }
    [plexus] All new settings of { -service-connections } take effect together.
    [prefrontal] All new settings of { -agent-coordination } take effect together.
    [striatum] All new settings of { -ai-model-routing } take effect together.
    [mcp] All new settings of { -mcp-gateway } take effect together.
    [synapse] All new settings of { -local-ai-engine } take effect together.
    [thalamus] All new settings of { -third-party-harnesses } take effect together.
    [wernicke] All new settings of { -chat-bots } take effect together.
}

# Additional timing note when these settings wait for a CortexKit restart.
# $home: computer where that restart must occur, e.g. studio, or unnamed.
effect_waits_core = { $home ->
    [unnamed] Waits until CortexKit restarts on the computer.
   *[other] Waits until CortexKit restarts on { $home }.
}

# Additional timing note for a part that is not running. $module: part that must start, e.g. Usage Limits.
# “This” is the setting change; a yes does not itself guarantee that the part will start.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] { -unnamed-service } isn’t running, so this waits until it starts.
           *[other] “{ $service }” isn’t running, so this waits until it starts.
        }
    [plexus] { -service-connections } isn’t running, so this waits until it starts.
    [prefrontal] { -agent-coordination } isn’t running, so this waits until it starts.
    [striatum] { -ai-model-routing } isn’t running, so this waits until it starts.
    [mcp] { -mcp-gateway } isn’t running, so this waits until it starts.
    [synapse] { -local-ai-engine } isn’t running, so this waits until it starts.
    [thalamus] { -third-party-harnesses } isn’t running, so this waits until it starts.
    [wernicke] { -chat-bots } isn’t running, so this waits until it starts.
}

# Row label for what the plan does to one settings file: adopt the edits already made outside this approval.
# A person or a Fonso made them, so don’t say who.
# The next two labels distinguish accepting a removal and writing a file.
file_adopts = Accepts this file as it is now

# The plan accepts a file that has already been removed; it does not newly delete it.
file_gone = Accepts that this file was already removed

# The plan writes changes to the named file if approved; this is not a report of a completed write.
file_writes = Changes this file

# Heading over the projects named in the settings plan.
folders_projects = Projects

# Heading above the settings file of one part of CortexKit in the policy review.
# $module: the part that owns the file, e.g. Usage Limits, or an unrecognized service.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] The settings file of { -unnamed-service }
           *[other] The settings file of “{ $service }”
        }
    [plexus] The settings file of { -service-connections }
    [prefrontal] The settings file of { -agent-coordination }
    [striatum] The settings file of { -ai-model-routing }
    [mcp] The settings file of { -mcp-gateway }
    [synapse] The settings file of { -local-ai-engine }
    [thalamus] The settings file of { -third-party-harnesses }
    [wernicke] The settings file of { -chat-bots }
}

# Under the CortexKit settings policy heading, when changes exist but their contents are hidden here.
# Do not infer what the changes are or say there are none.
policy_hidden = This changes, but its contents are hidden, so they can’t be shown here.

# Heading for changes to CortexKit’s own settings, distinct from a particular part’s claimed needs or reviewed program.
policy_own = CortexKit’s own settings

# Heading for the changes to what a part declares it needs. Not a statement that all those needs have been granted.
# $module: the declaring part, e.g. Usage Limits, or an unrecognized service.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] What { -unnamed-service } says it needs
           *[other] What “{ $service }” says it needs
        }
    [plexus] What { -service-connections } says it needs
    [prefrontal] What { -agent-coordination } says it needs
    [striatum] What { -ai-model-routing } says it needs
    [mcp] What { -mcp-gateway } says it needs
    [synapse] What { -local-ai-engine } says it needs
    [thalamus] What { -third-party-harnesses } says it needs
    [wernicke] What { -chat-bots } says it needs
}

# Heading above the old and proposed approved program for a part.
# $module: part whose program is reviewed, e.g. Usage Limits, or an unrecognized service.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] The approved program of { -unnamed-service }
           *[other] The approved program of “{ $service }”
        }
    [plexus] The approved program of { -service-connections }
    [prefrontal] The approved program of { -agent-coordination }
    [striatum] The approved program of { -ai-model-routing }
    [mcp] The approved program of { -mcp-gateway }
    [synapse] The approved program of { -local-ai-engine }
    [thalamus] The approved program of { -third-party-harnesses }
    [wernicke] The approved program of { -chat-bots }
}

# Under a policy heading when no setting changes are listed for that section; other effects may still occur.
policy_same = No setting changes.

# Value in an old or proposed program column when no program is set, not when it is hidden or unknown.
program_none = No program

# In a program column when the app cannot show the supplied program description. Not an empty or unchanged value.
program_unreadable = Something that this app can’t show

# Warning before a yes that would replace the unreadable existing settings in full, not merge with them.
# $module: affected part, e.g. Usage Limits; $home: computer holding the settings, e.g. studio, or unnamed.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] { $home ->
                [unnamed] The settings of { -unnamed-service } on the computer can’t be read. Approving replaces them completely.
               *[other] The settings of { -unnamed-service } on { $home } can’t be read. Approving replaces them completely.
            }
           *[other] { $home ->
                [unnamed] The settings of “{ $service }” on the computer can’t be read. Approving replaces them completely.
               *[other] The settings of “{ $service }” on { $home } can’t be read. Approving replaces them completely.
            }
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

# Value next to Safety level showing the previous level and proposed level, with the arrow pointing to the proposed level.
# $before and $after: level choices, e.g. Balanced → Careful. This is not a confirmation the change applied.
safety_from_to = { WORDS($before, -safety-level) } → { WORDS($after, -safety-level) }

# Same label’s value when no previous level is given. $after: proposed level, e.g. Careful.
safety_value = { WORDS($after, -safety-level) }

# Scope badge beside a settings file: applies to one project, rather than a workspace.
scope_project = Project

# Scope badge beside a settings file: applies to the workspace rather than a single project.
scope_workspace = Workspace

# Value in a before/after column when a set text or collection displays as empty. Not unset or hidden.
settings_empty = empty

# Heading over the readable before-and-after values when there are also explanations from the card.
settings_exact = Exact values

# Heading over settings files affected by the plan, with their operation and scope in each row.
settings_files = Settings files

# Value in a before/after column when the setting exists but is hidden. Do not invent its value.
# The next three forms compare a new hidden value against an earlier one without revealing either.
settings_hidden = a hidden value

# New value is hidden and differs from the earlier hidden value.
settings_hidden_other = a different hidden value

# New value is hidden and checked to match the earlier hidden value.
settings_hidden_same = the same hidden value

# New value is hidden and the app cannot tell whether it changed.
settings_hidden_unknown = hidden, can’t tell

# The name of a changed setting with the heading before it under which the setting stands on its page, such as “Search: Enabled”. Both are finished texts.
settings_in_group = { $group }: { $setting }

# Note by the no-side choice. The edited file stays on disk but the new settings do not take effect.
# “Approved ones” are the previously approved settings, not the edits in that file.
settings_keep_note = If you keep the approved ones, the file stays as it is and its new values have no effect.

# Warning badge on a change that weakens a protection if approved, not merely a different setting value.
settings_loosens = Loosens a protection

# Boolean value in a before/after settings column: disabled. Not the person’s no answer.
settings_no = off

# Value in a before/after column for an unset setting. Distinct from a set but empty value.
settings_not_set = not set

# Heading above the parts of the settings plan this app cannot display. Do not claim they are absent.
settings_not_shown = Parts this app can’t show

# Heading over programs the plan would run if approved, with their old and new launch details.
settings_programs = Programs that will run

# Label beside the safety-level value or before-and-after arrow on the settings card.
settings_safety = Safety level

# Small label above the value that a setting gets if the person approves, or got.
settings_value_after = After

# Small label above the value of a setting as it was. Its counterpart is “After”; both stand above short values, side by side.
settings_value_before = Before

# The value of a setting that is a list with nothing in it. It stands alone, below “Before” or “After”.
settings_value_no_entries = no entries

# The value of a setting that can be on or off, such as “Keep edits inside project”. It stands alone.
settings_value_off = Off

# The same when it's on.
settings_value_on = On

# Heading above the effects of a yes and when they occur, not when the request itself expires.
settings_when = When it takes effect

# Boolean value in a before/after settings column: enabled. Not the person’s yes answer.
settings_yes = on

# Heading above visible source code supplied with an approval, when the app has no language label to add.
source = Source

# Source badge beside an old or new value. The following variants name where the particular value came from.
# This value came from CortexKit’s default, not an explicit setting made by the person.
source_default = Default

# Value came from project settings.
source_project = Project setting

# The value’s source is not one this app can describe; do not call it a default.
source_unknown = Set by something this app doesn’t know

# Value came from workspace settings.
source_workspace = Workspace setting

# Value came from the person’s settings, rather than a project or workspace.
source_yours = Your setting

# Note beside a part running an earlier program; if allowed, the plan restarts it with the proposed program.
# “It” is that part of CortexKit, not the computer.
starts_changed_active = It is running an older program. It restarts on this plan’s program.

# Note beside a part whose program changed after the target version; a restart uses the program now on disk.
# “Its” is that part of CortexKit. Do not promise to recover the earlier program file.
starts_changed_target = Its program changed since that version. It restarts on the program now on disk.

# Heading naming a part in the settings change, startup or rollback list.
# $module: the affected part, e.g. Usage Limits, or an unrecognized service; use the shared term, not its internal id.
# $service: the name of a service that isn’t a part of CortexKit, in its maker’s words, or unnamed.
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
   *[other_service] { $service ->
            [unnamed] { -unnamed-service }
           *[other] { $service }
        }
    [plexus] { -service-connections }
    [prefrontal] { -agent-coordination }
    [striatum] { -ai-model-routing }
    [mcp] { -mcp-gateway }
    [synapse] { -local-ai-engine }
    [thalamus] { -third-party-harnesses }
    [wernicke] { -chat-bots }
}
