use crate::support::*;

#[test]
fn a_switch_at_the_same_position_after_a_gap_needs_a_new_tap() {
    let unchanged = switched(false, 7);
    let mut phone = Phone::read(&[], std::slice::from_ref(&unchanged));
    let before = phone.switch().tap.expect("first offered control");
    phone.event(Event::MustRead(key(0)));
    let late = phone.reads[0].0;
    phone.no_session(0);
    assert_eq!(phone.switch().tap, None);

    phone.session(0);
    phone.event(Event::Heard(late, Came::Answer(bytes(&switched(true, 8)))));
    assert_eq!(phone.switch().tap, None);
    phone.says(0, &unchanged);
    let restored = phone.switch();
    assert_eq!(restored.on, Some(false));
    assert_eq!(restored.goes_to.unwrap().key, key(0));
    let fresh = restored.tap.expect("control after the fresh answer");
    assert_ne!(before, fresh);
    phone.event(Event::TapSwitch {
        seen: before,
        on: true,
    });
    assert!(phone.switches.is_empty(), "the old control stayed retired");
    phone.event(Event::TapSwitch {
        seen: fresh,
        on: true,
    });
    let [(_, computer, change)] = phone.switches.as_slice() else {
        panic!("one write for the new tap")
    };
    assert_eq!(*computer, key(0));
    assert_eq!(
        *change,
        SwitchChange {
            on: true,
            position: 7,
            fleet: Some(FLEET.into())
        }
    );
}

#[test]
fn a_switch_read_from_another_fleet_does_not_settle_the_original_write() {
    let mut phone = Phone::read(&[], &[switched(false, 7)]);
    let seen = phone.switch().tap.expect("original control");
    phone.event(Event::TapSwitch { seen, on: true });
    let (call, computer, change) = &phone.switches[0];
    assert_eq!(*computer, key(0));
    assert_eq!(
        *change,
        SwitchChange {
            on: true,
            position: 7,
            fleet: Some(FLEET.into())
        }
    );
    phone.event(Event::SwitchEnded(*call, SwitchEnd::NotKnown));

    let other = json!({"packages": [], "auto_updates": setting(true, 8, Some(OTHER_FLEET))});
    phone.says(0, &other);
    let showing = phone.switch();
    assert_eq!(
        showing.on,
        Some(true),
        "the reading still describes the new fleet"
    );
    assert_eq!(showing.status, Some(SwitchStatus::NotConfirmed));
    phone.event(Event::TapSwitch { seen, on: false });
    assert_eq!(
        phone.switches.len(),
        1,
        "neither the read nor the old tap resends"
    );
}
