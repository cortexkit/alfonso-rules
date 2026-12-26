//! The lists of causes: finding the line of what is wrong in one.

use cortexkit_causes::ListError;

/// The line where the entry of this code begins to say so, from 1; 0 if there is none.
pub fn line_of(list: &str, code: &str) -> usize {
    let is_it = |(at, name): &(usize, &str)| {
        let value = list.get(at + name.len()..).map(str::trim_start);
        let value = value
            .and_then(|rest| rest.strip_prefix(':'))
            .map(str::trim_start);
        let value = value.and_then(|rest| rest.strip_prefix('"')?.strip_prefix(code));
        value.is_some_and(|rest| rest.starts_with('"'))
    };
    let found = list.match_indices("\"code\"").find(is_it);
    found.map_or(0, |(at, _)| {
        1 + list.bytes().take(at).filter(|byte| *byte == b'\n').count()
    })
}

/// The line of a mistake that [`cortexkit_causes::CauseList::parse`] has found; 0 if it's about the list as a whole.
pub fn line_of_error(list: &str, error: &ListError) -> usize {
    let code = match error {
        ListError::CodesNotSorted { later: code, .. }
        | ListError::DuplicateCode { code }
        | ListError::InvalidCode { code }
        | ListError::InvalidGroup { code, .. }
        | ListError::InvalidAbout { code, .. }
        | ListError::TooManyValues { code, .. }
        | ListError::InvalidValueName { code, .. }
        | ListError::DuplicateValueName { code, .. }
        | ListError::MissingThingOf { code, .. }
        | ListError::InvalidThingOf { code, .. }
        | ListError::OfNotAllowed { code, .. }
        | ListError::MissingChoiceOptions { code, .. }
        | ListError::InvalidChoiceOption { code, .. }
        | ListError::DuplicateChoiceOption { code, .. }
        | ListError::OptionsNotAllowed { code, .. } => code,
        _ => return 0,
    };
    line_of(list, code)
}
