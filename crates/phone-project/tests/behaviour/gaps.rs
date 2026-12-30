//! Two moments in which a change of somebody else is overwritten, because the computer doesn't compare there. The random world
//! leaves them out. **When one of these tests fails, the gap is closed:** then turn the test around, take the moment into the random
//! world, and take it out of "What stays open" at the top of `src/lib.rs`.

use crate::support::*;

/// Somebody else changes the kind at one moment, and the pack at the same moment in another case. Gives what the computer says to
/// our change, for a change of the kind and for one of the pack.
fn meanwhile(compares_kinds: bool, while_it_asks: bool) -> [Result<(), &'static str>; 2] {
    let cases = [
        (kind(MAPS), stand(Some(SEA), None)),
        (pack(ALL_PACK), stand(None, Some(BUILT_IN))),
    ];
    cases.map(|(wish, theirs)| {
        let mut phone = Phone::with(None, None);
        phone.computer.compares_kinds = compares_kinds;
        // A pack can only be chosen for a kind.
        if matches!(wish, Wish::Pack(_)) {
            phone.computer.becomes(stand(Some(SKY), None));
            phone.reads();
        }
        let theirs = Stand {
            kind: theirs.kind.or(phone.computer.now.kind.clone()),
            ..theirs
        };
        let call = phone.goes(&wish);
        let (operation, params) = request(&call.change, "a key");
        if !while_it_asks {
            phone.computer.becomes(theirs.clone());
        }
        assert!(phone.computer.arrives(operation, &params).is_none());
        if while_it_asks {
            phone.computer.becomes(theirs.clone());
        }
        let reply = phone.computer.verified(true).map(drop);
        if reply.is_ok() {
            assert_eq!(phone.computer.writes[0].key, "a key");
            assert_eq!(phone.computer.writes[0].wish, wish);
            assert_eq!(phone.computer.writes[0].before, theirs, "it's undone");
        } else {
            assert_eq!(phone.computer.now, theirs, "it stays");
        }
        reply
    })
}

/// The way of the request through the network. Only a request that says what the person saw could close it.
#[test]
fn a_change_between_the_last_reading_and_the_arrival_of_ours_is_overwritten() {
    assert_eq!(meanwhile(true, false), [Ok(()), Ok(())]);
    assert_eq!(meanwhile(false, false), [Ok(()), Ok(())]);
}

/// This can take some minutes. A computer that compares the kind, too, has closed it.
#[test]
fn a_change_of_the_kind_is_overwritten_while_an_older_computer_asks_who_is_there() {
    let stale = Err("operator_approval_stale");
    assert_eq!(meanwhile(false, true), [Ok(()), stale]);
    assert_eq!(meanwhile(true, true), [stale, stale]);
}
