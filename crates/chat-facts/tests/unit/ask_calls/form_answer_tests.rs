use super::form_answers;

#[test]
fn an_answered_forms_text_is_its_questions_and_answers() {
    let text = "- Approve the slip: is no order held back? [verdict]: Approve (answered)\n- Show a photo [when large]? [photo]: Show the photo (answered)\n- Print it in the kitchen? [kitchen]: Do not print it: not for this cake (recommended)";
    assert_eq!(
        form_answers(text),
        Some(vec![
            (
                "Approve the slip: is no order held back?".to_string(),
                "Approve".to_string()
            ),
            (
                "Show a photo [when large]?".to_string(),
                "Show the photo".to_string()
            ),
            (
                "Print it in the kitchen?".to_string(),
                "Do not print it: not for this cake (recommended)".to_string()
            ),
        ])
    );
}

#[test]
fn text_of_another_shape_is_left_whole() {
    assert_eq!(form_answers("Use the phone's sentences"), None);
    assert_eq!(
        form_answers("- one [a]: yes\nand a line that is not one"),
        None
    );
    assert_eq!(form_answers("- no id here: yes"), None);
    assert_eq!(form_answers(""), None);
}
