//! The signs a chat's rows carry, each a name and never a picture: every app
//! draws them with the icons it has.

/// Makes the list of signs and [`Sign::ALL`] from one place, so a new sign
/// can't be left out of what an app checks its pictures against.
macro_rules! signs {
    ($($name:ident),+ $(,)?) => {
        /// What stands before a call or a line in the chat.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Sign {
            $($name),+
        }

        impl Sign {
            /// Every sign there is.
            pub const ALL: &'static [Sign] = &[$(Sign::$name),+];
        }
    };
}

signs! {
    AppWindow,
    Bell,
    BendRight,
    Board,
    Book,
    Bookmark,
    Braces,
    FileSearch,
    FileText,
    FolderSearch,
    Globe,
    Hammer,
    Keyboard,
    Messages,
    Monitor,
    Outline,
    Pencil,
    People,
    Pointer,
    Question,
    Search,
    Stamp,
    Telescope,
    Terminal,
    Timer,
    Warning,
    Wrench,
}
