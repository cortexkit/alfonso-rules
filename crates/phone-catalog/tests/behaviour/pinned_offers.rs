use crate::support::*;

const NAME: &str = "@example/flow";

#[test]
fn the_first_probed_computer_offers_only_its_explicit_dependency_patch() {
    let public = with(listing(NAME), json!({"latest_version": "3.0.0"}));
    let dependency = with(held(NAME, "1.2.0"), json!({"selected": false}));
    let second = installed(&[with(
        held(NAME, "2.0.0"),
        json!({"update": {"version": "2.0.2"}}),
    )]);
    let page =
        |first| Phone::read(std::slice::from_ref(&public), &[first, second.clone()]).package(NAME);
    let partial = |row| {
        with(
            installed(&[row]),
            json!({"updates": {"checked_at_ms": 700, "complete": false}}),
        )
    };

    let first = page(partial(with(
        dependency.clone(),
        json!({"update": {"version": "1.2.1"}}),
    )));
    assert_eq!(first.published.unwrap().version.as_ref(), "3.0.0");
    assert!(matches!(first.button, Button::Update { computer, from, to }
        if computer.key == key(0) && from.as_ref() == "1.2.0" && to.as_ref() == "1.2.1"));

    for (case, answer) in [
        ("no patch", partial(dependency.clone())),
        (
            "wrong patch type",
            partial(with(
                dependency.clone(),
                json!({"update": {"version": true}}),
            )),
        ),
        (
            "lower prerelease",
            partial(with(
                dependency.clone(),
                json!({"update": {"version": "1.2.0-beta.1"}}),
            )),
        ),
        (
            "no valid check",
            with(
                installed(&[with(dependency, json!({"update": {"version": "1.2.1"}}))]),
                json!({"updates": {"checked_at_ms": 700, "complete": "no"}}),
            ),
        ),
    ] {
        let page = page(answer);
        assert_eq!(page.button, Button::None(NoButton::Installed), "{case}");
        assert!(
            matches!(
                page.computers[1].versions[0].update,
                Newer::Available { .. }
            ),
            "{case}"
        );
    }
}

#[test]
fn a_malformed_pin_does_not_authorize_an_update_or_a_public_add() {
    let first = with(
        held(NAME, "1.02.0"),
        json!({"update": {"version": "1.2.1"}}),
    );
    let second = with(held(NAME, "2.0.0"), json!({"update": {"version": "2.0.2"}}));
    let mut phone = Phone::read(
        &[with(listing(NAME), json!({"latest_version": "3.0.0"}))],
        &[installed(&[first]), installed(&[second])],
    );
    assert_eq!(
        phone.package(NAME).button,
        Button::None(NoButton::Installed)
    );
    phone.event(Event::Offers(
        key(0),
        Offers {
            review: false,
            switch: true,
        },
    ));
    assert!(
        matches!(phone.package(NAME).button, Button::Update { computer, from, to }
        if computer.key == key(1) && from.as_ref() == "2.0.0" && to.as_ref() == "2.0.2")
    );
}
