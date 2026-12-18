use crate::error::illegal_argument::IllegalArgumentError;

pub fn not_empty(value: String) -> std::result::Result<String, IllegalArgumentError> {
    match value.len() <= 0 {
        true => Err(IllegalArgumentError(
            "L'argument ne peut pas être vide".to_string(),
        )),
        false => Ok(value.trim().to_owned()),
    }
}

#[test]
fn test_not_empty() {
    let an_empty_string: String = String::new();
    assert_matches!(not_empty(an_empty_string), Err(IllegalArgumentError(_)));

    let a_non_empty_string: String = "This is the content".to_string();
    assert_matches!(not_empty(a_non_empty_string), Ok(_))
}
