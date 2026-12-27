check_command_did = 查看了 { $count } 条命令的状态
check_command_now = { $thing ->
    [missing] 正在查看命令状态
   *[other] 正在查看命令状态：{ $thing }
}
list_folder_did = 列出了 { $count } 个文件夹的内容
list_folder_now = { $thing ->
    [missing] 正在读取文件夹
   *[other] 正在读取 { $thing }
}
read_file_did = 读取了 { $count } 个文件
read_file_now = { $thing ->
    [missing] 正在读取文件
   *[other] 正在读取 { $thing }
}
read_issue_did = 读取了 { $count } 个议题
read_issue_now = { $thing ->
    [missing] 正在读取议题
   *[other] 正在读取 { $thing }
}
read_pull_request_did = 读取了 { $count } 个拉取请求
read_pull_request_now = { $thing ->
    [missing] 正在读取拉取请求
   *[other] 正在读取 { $thing }
}
search_did = 搜索了 { $count } 次
search_now = { $thing ->
    [missing] 正在搜索
   *[other] 正在搜索 { $thing }
}
stop_command_did = 停止了 { $count } 条命令
stop_command_now = { $thing ->
    [missing] 正在停止命令
   *[other] 正在停止 { $thing }
}
try_read_file_did = 尝试读取 { $count } 个文件
try_read_file_now = { $thing ->
    [missing] 正在读取文件
   *[other] 正在读取 { $thing }
}
try_stop_command_did = 尝试停止 { $count } 条命令
try_stop_command_now = { $thing ->
    [missing] 正在停止命令
   *[other] 正在停止 { $thing }
}
wait_command_did = 等待了 { $count } 条命令
wait_command_now = { $thing ->
    [missing] 正在等待命令
   *[other] 正在等待 { $thing }
}
change_automation_did = 更改了 { $count } 项自动化
change_automation_now = { $thing ->
    [missing] 正在更改自动化
   *[other] 正在更改 { $thing }
}
check_automation_did = { $count ->
    [1] 查看了自动化
   *[other] 查看了 { $count } 次自动化
}
check_automation_now = { $thing ->
    [missing] 正在查看自动化
   *[other] 正在查看自动化：{ $thing }
}
preview_automation_did = 预览了 { $count } 项自动化
preview_automation_now = { $thing ->
    [missing] 正在预览自动化
   *[other] 正在预览 { $thing }
}
run_program_did = 运行了 { $count } 个程序
run_program_now = { $thing ->
    [missing] 正在运行程序
   *[other] 正在运行 { $thing }
}
read_result_did = 读取了 { $count } 段结果
read_result_now = { $thing ->
    [missing] 正在读取下一段程序结果
   *[other] 正在读取下一段结果：{ $thing }
}
search_code_did = { $count ->
    [1] 搜索了代码
   *[other] 搜索了 { $count } 次代码
}
search_code_now = { $thing ->
    [missing] 正在搜索代码
   *[other] 正在搜索代码：{ $thing }
}
search_web_did = { $count ->
    [1] 搜索了网页
   *[other] 搜索了 { $count } 次网页
}
search_web_now = { $thing ->
    [missing] 正在搜索网页
   *[other] 正在搜索网页：{ $thing }
}
