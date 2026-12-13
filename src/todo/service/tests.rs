use super::*;

fn input(title: &str) -> TodoInput {
    TodoInput {
        title: title.to_string(),
        category_id: 1,
    }
}

#[test]
fn accepts_a_title_of_exactly_200_characters() {
    let result = validate_input(input(&"a".repeat(200)));

    assert!(result.is_ok());
}

#[test]
fn rejects_a_title_longer_than_200_characters() {
    let result = validate_input(input(&"a".repeat(201)));

    assert!(matches!(result, Err(AppError::Validation(_))));
}
