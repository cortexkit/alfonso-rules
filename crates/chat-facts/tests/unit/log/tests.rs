use super::capture;

#[test]
#[should_panic(expected = "the test log capture is still active")]
fn a_capture_lost_to_another_capture_fails_the_test() {
    capture(|| {
        capture(|| {});
    });
}
