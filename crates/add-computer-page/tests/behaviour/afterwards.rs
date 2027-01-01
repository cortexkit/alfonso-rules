//! A computer that was taken in, each time that the account's list was read.

use add_computer_page::{Afterwards, Refusal, Standing, afterwards};

const DAY: u64 = 86_400_000;

#[test]
fn only_the_word_of_the_service_takes_it_out() {
    for ago in [0, 1, DAY - 1, DAY, 7 * DAY, u64::MAX] {
        for state in ["cancelled", "expired"] {
            let gone = Standing::read(Some(state));
            assert_eq!(afterwards(gone, ago), Afterwards::TakeOut);
        }
        let joined = Standing::read(Some("joined"));
        assert_eq!(afterwards(joined, ago), Afterwards::LetGo);
        // Nobody has said anything about it, so nothing ends. It may have been taken back while this device was offline for a day.
        for silent in [
            Standing::NoAnswer,
            Standing::Refused(Refusal::Busy),
            Standing::Refused(Refusal::NoRequest),
            Standing::Refused(Refusal::SignedOut),
        ] {
            assert_eq!(afterwards(silent, ago), Afterwards::KeepLooking);
        }
    }
}

#[test]
fn after_a_day_it_can_not_be_taken_back_any_more() {
    for state in [Some("waiting"), Some("ready"), Some("a_new_state"), None] {
        let standing = Standing::read(state);
        assert_eq!(afterwards(standing, 0), Afterwards::KeepLooking);
        assert_eq!(afterwards(standing, DAY - 1), Afterwards::KeepLooking);
        assert_eq!(afterwards(standing, DAY), Afterwards::LetGo);
    }
}
