use super::*;

fn input(name: &str) -> CategoryInput {
    CategoryInput {
        name: name.to_string(),
    }
}

#[test]
fn trims_spaces_around_the_name() {
    let result = validate_input(input("  Belajar  ")).unwrap();

    assert_eq!(result.name, "Belajar");
}

#[test]
fn rejects_a_blank_name() {
    let result = validate_input(input("   "));

    assert!(matches!(result, Err(AppError::Validation(_))));
}

#[test]
fn rejects_a_name_longer_than_50_characters() {
    let result = validate_input(input(&"a".repeat(51)));

    assert!(matches!(result, Err(AppError::Validation(_))));
}

#[test]
fn counts_characters_not_bytes() {
    // "é" takes 2 bytes: this name is 100 bytes but only 50 characters
    let result = validate_input(input(&"é".repeat(50)));

    assert!(result.is_ok());
}
