# So much work is waiting that the engine took no more, and nothing of this request was started. It ends by itself.
busy = { -local-ai-engine } has too much to do right now.
    .help = Try again in a moment.
# The engine doesn’t know a more exact cause. It tries again every 30 seconds, and nothing uses its models until then.
could_not_start = { -local-ai-engine } can’t start.
    .help = It’s tried again by itself. If that doesn’t help, let { -cortexkit } check itself.
    .command = ck doctor
data_from_newer_version = A newer version of { -local-ai-engine } has already changed its data, so this one can’t start.
    .help = Update { -cortexkit }.
# Another copy of the engine, or another program.
data_in_use = { -local-ai-engine } can’t start because another program is using its data.
    .help = It’s tried again by itself. If it stays like this, restart the computer.
# The database was set aside and a new one started. Unfinished work is gone.
data_replaced = The database of { -local-ai-engine } was damaged and has been replaced.
    .help = Your downloaded models were found again. Anything that was still running, such as a download, has to be started again. If this happens a second time, have the disk checked.
data_unusable = { -local-ai-engine } can’t start because its database can’t be used.
    .help = Check that your account may change the files of { -cortexkit } and that the disk works. It’s tried again by itself.
disk_full = { -local-ai-engine } can’t start because the disk is full.
    .help = Free some space. It then starts by itself.
# Company networks that look into connections use a certificate of their own. The network’s owner has to make it known to the computer.
download_certificate_refused = { $computer ->
        [here] This computer doesn’t trust the certificate that came back when it tried to download { $model }.
        [unnamed] That computer doesn’t trust the certificate that came back when it tried to download { $model }.
       *[other] { $computer } doesn’t trust the certificate that came back when it tried to download { $model }.
    }
    .help = Company networks can cause this. Ask whoever runs your network, or download the model on another network.
download_damaged = A file of { $model } arrived damaged and was deleted.
    .help = Start the download again. What arrived whole is kept.
download_interrupted = The download of { $model } was cut off because { -local-ai-engine } was restarted.
    .help = Start it again. It continues where it stopped.
download_lost_connection = The download of { $model } stopped because the internet connection kept failing.
    .help = Start it again when the connection is better. It continues where it stopped.
# { $status } is what the site answered, for example 404.
download_refused = { $status ->
        [missing] The site that offers { $model } refused the download.
       *[other] The site that offers { $model } refused the download ({ $status }).
    }
    .help = Try again later. It continues where it stopped.
engine_part_missing = { $computer ->
        [here] A part of { -local-ai-engine } is missing on this computer, so some or all models can’t run.
        [unnamed] A part of { -local-ai-engine } is missing on that computer, so some or all models can’t run.
       *[other] A part of { -local-ai-engine } is missing on { $computer }, so some or all models can’t run.
    }
    .help = Let { -cortexkit } add the missing part.
    .command = ck setup synapse
gpu_check_failed = The graphics driver didn’t answer, so { -local-ai-engine } can’t use the graphics card.
    .help = Restart the computer. If it happens again, update the graphics driver.
gpu_driver_old = The NVIDIA driver is too old for { -local-ai-engine }.
    .help = Update it to version { $needed } or newer.
    .link = https://www.nvidia.com/drivers
gpu_restart_needed = The NVIDIA driver was updated, but the computer hasn’t been restarted since.
    .help = Restart the computer.
# Other programs use the memory: the graphics card’s own, or the computer’s, where both share it, as on a Mac.
memory_full = { $model ->
        [missing] { $memory ->
                [missing] There’s no memory left for the model right now.
                [graphics] The graphics card has no room for the model right now.
                [computer] { $computer ->
                        [here] This computer has no memory left for the model right now.
                        [unnamed] That computer has no memory left for the model right now.
                       *[other] { $computer } has no memory left for the model right now.
                    }
               *[other] There’s no memory left for the model right now.
            }
       *[other] { $memory ->
                [missing] There’s no memory left for { $model } right now.
                [graphics] The graphics card has no room for { $model } right now.
                [computer] { $computer ->
                        [here] This computer has no memory left for { $model } right now.
                        [unnamed] That computer has no memory left for { $model } right now.
                       *[other] { $computer } has no memory left for { $model } right now.
                    }
               *[other] There’s no memory left for { $model } right now.
            }
    }
    .help = Close a program that uses a lot of memory, such as a game, and try again.
# The engine tests a model before it’s used.
model_check_failed = { $computer ->
        [here] { $model } gave wrong results in a test on this computer, so it isn’t used here.
        [unnamed] { $model } gave wrong results in a test on that computer, so it isn’t used there.
       *[other] { $model } gave wrong results in a test on { $computer }, so it isn’t used there.
    }
    .help = Remove it and download it again. If that doesn’t help, choose another model.
model_downloading = { $model } is still being downloaded.
model_getting_ready = { $model ->
        [missing] The model is still getting ready.
       *[other] { $model } is still getting ready.
    }
    .help = { $left ->
        [missing] Try again in a moment.
       *[other] It needs about { $left } more. Then try again.
    }
model_in_use = { $model } is being used right now.
    .help = Try again when the work with it is done.
model_not_downloaded = { $computer ->
        [here] { $model } isn’t on this computer yet.
        [unnamed] { $model } isn’t on that computer yet.
       *[other] { $model } isn’t on { $computer } yet.
    }
    .help = Download it first.
# The Neural Engine is a part of a Mac. The person or a test has paused its models. They can be used again at { $until }, or earlier if the person ends the pause.
model_paused = The models on the Neural Engine are paused until { $until }.
    .help = The pause ends by itself.
# Only the model comes back after ten minutes. What the person asked for doesn’t, so nothing here may sound as if it goes on.
model_resting = { $model ->
        [missing] The model crashed twice in a row and rests now.
       *[other] { $model } crashed twice in a row and rests now.
    }
    .help = { $until ->
        [missing] It can be used again after ten minutes.
       *[other] It can be used again at { $until }.
    }
model_too_big = { $memory ->
        [missing] { $model } needs more memory than there is.
        [graphics] { $model } needs more memory than the graphics card has.
        [computer] { $computer ->
                [here] { $model } needs more memory than this computer has.
                [unnamed] { $model } needs more memory than that computer has.
               *[other] { $model } needs more memory than { $computer } has.
            }
       *[other] { $model } needs more memory than there is.
    }
    .help = Choose a smaller model.
# { $asked_for } is what a setting or a program has asked for.
model_unknown = { -local-ai-engine } doesn’t know a model called { $asked_for }.
    .help = Choose another one.
models_folder_unusable = { -local-ai-engine } can’t start because the folder with its models can’t be used.
    .help = Check that the drive is connected and that your account may change the folder. It’s tried again by itself.
# Searching by meaning finds texts that say the same in other words.
no_model_for_task = { $task ->
        [ranking] { $computer ->
                [here] There’s no model on this computer yet that puts search results in order.
                [unnamed] There’s no model on that computer yet that puts search results in order.
               *[other] There’s no model on { $computer } yet that puts search results in order.
            }
        [search] { $computer ->
                [here] There’s no model on this computer yet for searching by meaning.
                [unnamed] There’s no model on that computer yet for searching by meaning.
               *[other] There’s no model on { $computer } yet for searching by meaning.
            }
       *[other] { $computer ->
                [here] There’s no model for this on this computer yet.
                [unnamed] There’s no model for this on that computer yet.
               *[other] There’s no model for this on { $computer } yet.
            }
    }
    .help = Download one first.
no_room_for_model = There isn’t enough room on the disk for { $model }.
    .help = { $needed ->
        [missing] Free some space and try again.
       *[other] { $free ->
                [missing] It needs { $needed }. Free some space and try again.
               *[other] It needs { $needed }, and { $free } is free. Free some space and try again.
            }
    }
no_usable_gpu = { $computer ->
        [here] This computer has no graphics card that { -local-ai-engine } can use.
        [unnamed] That computer has no graphics card that { -local-ai-engine } can use.
       *[other] { $computer } has no graphics card that { -local-ai-engine } can use.
    }
    .help = If it has one from NVIDIA, AMD or Intel, install its newest driver. Otherwise, choose an online model.
# Recordings are kept only for a short time.
recordings_folder_unusable = { -local-ai-engine } can’t start because its folder for recordings can’t be used.
    .help = Check that your account may change the files of { -cortexkit } and that the disk works. It’s tried again by itself.
text_too_long = This text is too long for the model.
    .help = Use a shorter one.
took_too_long = { -local-ai-engine } didn’t answer in time.
    .help = Try again. It’s faster when the computer has less to do.
work_crashed = The model crashed while it was working on this.
    .help = Try again. If it fails each time, this text or recording is the reason.
work_interrupted = { -local-ai-engine } was restarted before this was finished.
    .help = Start it again.
