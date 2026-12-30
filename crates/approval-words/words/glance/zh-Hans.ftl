glance_from = { $home ->
    [unnamed] 来自电脑
   *[other] 来自 { $home }
}
glance_media = { $fonso ->
    [unnamed] { $cost } · 一个 Fonso：“{ $output }”
   *[other] { $cost } · { $fonso }：“{ $output }”
}
glance_media_no_output = { $fonso ->
    [unnamed] { $cost } · 一个 Fonso
   *[other] { $cost } · { $fonso }
}
glance_recovery_file = 创建用于恢复的通行密钥文件
glance_settings = 更改 CortexKit 的设置

glance_spending = 已达到支出限额。
glance_unreadable = 这个版本的 Alfonso 无法读取这个请求。
module_asks = { $module ->
    [aft] “{ -agent-foundational-toolkit }”有事询问
    [astrocyte] “{ -spending-tracker }”有事询问
    [basal] “{ -automations }”有事询问
    [broca] “{ -model-runner }”有事询问
    [callosum] “{ -connected-devices }”有事询问
    [cerebellum] “{ -browser-and-computer-use }”有事询问
    [cingulate] “{ -approvals }”有事询问
    [ckbus] “{ -message-bus }”有事询问
    [claustrum] “{ -credential-vault }”有事询问
    [colliculus] “{ -voice-and-media }”有事询问
    [core] { -cortexkit } 有事询问
    [engram] “{ -backup-and-restore }”有事询问
    [entorhinal] “{ -fonsos-and-projects }”有事询问
    [fusiform] “{ -model-catalog }”有事询问
    [inspect] “{ -process-inspector }”有事询问
    [insula] “{ -usage-limits }”有事询问
    [magic_context] “{ -context-and-memory-manager }”有事询问
    [motor] “{ -remote-builds }”有事询问
    [nats_hub] “{ -message-bus-hub }”有事询问
    [nats_server] “{ -message-bus-server }”有事询问
    [occipital] “{ -chat-views }”有事询问
   *[other_service] “{ -unnamed-service }”有事询问
    [plexus] “{ -service-connections }”有事询问
    [prefrontal] “{ -agent-coordination }”有事询问
    [striatum] “{ -ai-model-routing }”有事询问
    [mcp] “{ -mcp-gateway }”有事询问
    [synapse] “{ -local-ai-engine }”有事询问
    [thalamus] “{ -third-party-harnesses }”有事询问
    [wernicke] “{ -chat-bots }”有事询问
}
