//! The phrase a step contributes to a folded stretch. Counting and deduplication
//! belong to the list; this module selects a complete phrase for its count.

use chat_words::{Language, Of, name, steps, text};

/// Which kind of work a step performed, independent of how it is worded.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs)] // Variant names match the step phrases.
pub enum Did {
    ReadFiles,
    EditFiles,
    WriteFiles,
    RunCommands,
    Search,
    SearchWeb,
    UseComputer,
    UseBrowser,
    BoardRead,
    BoardUpdate,
    RoomPost,
    RoomsManage,
    RoomRead,
    AskMade,
    AskUpdated,
    WorkRun,
    WorkOther,
    Sidekick,
    OutputsStamp,
    MemoryWrite,
    MemoryUpdate,
    MemoryArchive,
    MemoryAccept,
    MemoryKeep,
    MemoryMerge,
    MemoryRead,
    MemoryOther,
    CommandWait,
    CommandStop,
    ProgramMore,
    ProgramRun,
    Reminder,
    AutomationsManage,
    NoticeSend,
    PmSend,
    GenericCalls,
    /// A step the app has no more specific words for. The name is its stable tool name.
    Unknown(String),
    #[cfg(test)]
    TestOnly(String),
}

impl Did {
    /// The complete phrase in a folded stretch for this aggregate count.
    pub fn phrase(&self, count: usize, language: Language) -> String {
        let count = count as u64;
        text(&match self {
            Self::ReadFiles => steps::read_files_did(language, count),
            Self::EditFiles => steps::edit_files_did(language, count),
            Self::WriteFiles => steps::write_files_did(language, count),
            Self::RunCommands => steps::run_commands_did(language, count),
            Self::Search => steps::search_did(language, count),
            Self::SearchWeb => steps::search_web_did(language, count),
            Self::UseComputer => steps::use_computer_did(language, count),
            Self::UseBrowser => steps::use_browser_did(language, count),
            Self::BoardRead => steps::board_read_did(language, count),
            Self::BoardUpdate => steps::board_update_did(language, count),
            Self::RoomPost => steps::room_post_did(language, count),
            Self::RoomsManage => steps::rooms_manage_did(language),
            Self::RoomRead => steps::room_read_did(language, count),
            Self::AskMade => steps::ask_made_did(language, count),
            Self::AskUpdated => steps::ask_updated_did(language, count),
            Self::WorkRun => steps::work_run_did(language, count),
            Self::WorkOther => steps::work_other_did(language),
            Self::Sidekick => steps::sidekick_did(language, count),
            Self::OutputsStamp => steps::outputs_stamp_did(language),
            Self::MemoryWrite => steps::memory_write_did(language, count),
            Self::MemoryUpdate => steps::memory_update_did(language, count),
            Self::MemoryArchive => steps::memory_archive_did(language, count),
            Self::MemoryAccept => steps::memory_accept_did(language, count),
            Self::MemoryKeep => steps::memory_keep_did(language, count),
            Self::MemoryMerge => steps::memory_merge_did(language),
            Self::MemoryRead => steps::memory_read_did(language),
            Self::MemoryOther => steps::memory_other_did(language),
            Self::CommandWait => steps::command_wait_did(language, count),
            Self::CommandStop => steps::command_stop_did(language, count),
            Self::ProgramMore => steps::program_more_did(language, count),
            Self::ProgramRun => steps::program_run_did(language, count),
            Self::Reminder => steps::reminder_did(language, count),
            Self::AutomationsManage => steps::automation_did(language),
            Self::NoticeSend => steps::notice_send_did(language, count),
            Self::PmSend => steps::pm_send_did(language, count),
            Self::GenericCalls => steps::generic_calls_did(language, count),
            Self::Unknown(tool) => steps::unknown_tool_did(language, count, name(tool, Of::Other)),
            #[cfg(test)]
            Self::TestOnly(phrase) => return phrase.clone(),
        })
    }
}
