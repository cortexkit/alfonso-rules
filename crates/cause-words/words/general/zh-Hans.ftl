sign_in = “{ $module }”的登录或密钥出了问题。
vault_locked = 你解锁已保存的密钥后，“{ $module }”才能读取它们。
permission = “{ $module }”缺少一项权限。
settings = “{ $module }”的一项设置有问题。
limit = “{ $module }”达到了某项上限。
connection = “{ $module }”连接不上它需要的电脑或服务。
provider = 外部服务没有完成“{ $module }”的请求。
wait = “{ $module }”需要一点时间。你什么都不用做。
update = “{ $module }”遇到了版本过旧或更新未完成的问题。
disk = “{ $module }”无法读取或保存某些内容。磁盘可能已满。
input = “{ $module }”无法使用输入或选择的内容。
not_found = “{ $module }”找不到某项内容。它可能已被删除。
defect = “{ $module }”出了错。这是我们的问题，不是你的问题。
other = “{ $module }”出了问题。

names_and_more = { $names } 以及另外 { $count } 个
doubt = 这个请求可能已经处理成功。请先确认结果，再决定是否重试。
doubt_same_again = 这个请求可能已经处理成功。你可以放心重试同一个请求：不会执行两次。
command_title = { $computer ->
        [here] 在这台电脑的终端中：
        [unnamed] 在那台电脑的终端中：
       *[other] 在 { $computer } 的终端中：
    }
link_title = 打开页面
next_try = 下次尝试：{ $time }。
answer_not_accepted = { $computer ->
        [here] 这台电脑未接受你的回答。
        [unnamed] 那台电脑未接受你的回答。
       *[other] { $computer } 未接受你的回答。
    }
a_fonso = 一个 Fonso
a_fonso_first = 一个 Fonso
a_computer = 一台电脑
a_computer_first = 一台电脑
a_project = 一个项目
a_project_first = 一个项目
unnamed_device = 无名称的设备

github_admin_left = 你已不再是 { $account } 的管理员，因此 CortexKit 的 GitHub 应用已与该账户断开连接。{ $account } 的管理员可以重新连接。
github_app_removed = CortexKit 的 GitHub 应用已从 GitHub 上的 { $account } 移除。请在那里重新安装应用，以接收该账户的仓库通知。
github_moved = { $account } 现已连接到另一个 CortexKit 账户。
github_disconnected = { $account } 已与 CortexKit 的 GitHub 应用断开连接。请重新连接，以接收该账户的仓库通知。
github_ended = CortexKit 的 GitHub 应用已不再连接到 { $account }。
