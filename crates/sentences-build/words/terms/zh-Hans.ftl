# The parts of CortexKit, as a person knows them. The same name stands in every sentence, in the menus and in the settings.

-agent-coordination = 智能体协调
-agent-foundational-toolkit = 智能体基础工具
-ai-model-routing = AI 模型路由
-approvals = 批准
-automations = 自动化
-backup-and-restore = 备份与恢复
-browser-and-computer-use = 浏览器与电脑使用
-chat-bots = 聊天机器人
-chat-views = 聊天视图
-connected-devices = 已连接的设备
-context-and-memory-manager = 上下文与记忆管理
-cortexkit = CortexKit
-credential-vault = 凭据保险库
-fonsos-and-projects = Fonso 与项目
-local-ai-engine = 本地 AI 引擎
-mcp-gateway = MCP 网关
-message-bus = 消息总线
-message-bus-hub = 消息总线中心
-message-bus-server = 消息总线服务器
-model-catalog = 模型目录
-model-runner = 模型运行器
-process-inspector = 进程检查器
-remote-builds = 远程构建
-service-connections = 服务连接
-spending-tracker = 支出跟踪
-third-party-harnesses = 第三方智能体程序
-usage-limits = 用量限额
-voice-and-media = 语音与媒体

# The device showing the words, inside a sentence.
-this-device = { $word ->
    [android_phone] 这部手机
    [iphone] 这部 iPhone
    [ipad] 这台 iPad
   *[computer] 这台电脑
}

-check-method = { $word ->
    [icon] 然后验证身份
    [fingerprint] 用指纹验证
    [face] 用面容验证
    [screen_lock] 用锁屏密码验证
    [face_id] 用 Face ID 验证
    [touch_id] 用 Touch ID 验证
    [windows_hello] 用 Windows Hello 验证
    [password] 用密码验证
   *[then_verify] 然后验证身份
}
