use kiln::parsing::{parser::{BooleanExpr, Parser}, precedence::{OperatorInfo, Precedence}, tokens::{Token, Tokenizer}, ParseError};

#[test]
fn test_unexpected_token_error() {
    let input = "A & & B".to_string();
    let error = ParseError::unexpected_token(
        "&".to_string(),
        vec!["variable".to_string(), "(".to_string()],
        4,
        input.clone(),
    );

    assert_eq!(error.position, 4);
    assert_eq!(error.input, input);
    
    let error_message = format!("{}", error);
    assert!(error_message.contains("position 4"));
    assert!(error_message.contains("A & & B"));
    assert!(error_message.contains("    ^")); // Position indicator
}


#[test]
fn test_unexpected_end_of_input_error() {
    let input = "A &".to_string();
    let error = ParseError::unexpected_end_of_input(
        vec!["variable".to_string(), "(".to_string()],
        input.clone(),
    );

    assert_eq!(error.position, input.len());
    let error_message = format!("{}", error);
    assert!(error_message.contains("expected: variable, (")); 
}

#[test]
fn test_invalid_character_error() {
    let input = "A # B".to_string();
    let error = ParseError::invalid_character('#', 2, input.clone());

    assert_eq!(error.position, 2);
    let error_message = format!("{}", error);
    assert!(error_message.contains("'#' is not allowed"));
}

#[test]
fn test_mismatched_parentheses_error() {
    let input = "A & B)".to_string();
    let error = ParseError::mismatched_parentheses(None, 5, input.clone());

    let error_message = format!("{}", error);
    assert!(error_message.contains("no matching '('"));
}

#[test]
fn test_mismatched_parentheses_with_opening_position() {
    let input = "(A & B))".to_string();
    let error = ParseError::mismatched_parentheses(Some(0), 7, input.clone());

    let error_message = format!("{}", error);
    assert!(error_message.contains("doesn't match the '(' at position 0"));
}

#[test]
fn test_empty_expression_error() {
    let input = "".to_string();
    let error = ParseError::empty_expression(input.clone());

    let error_message = format!("{}", error);
    assert!(error_message.contains("Enter a Boolean expression"));
}

// Tokenization tests

#[test]
fn test_invalid_variable_name_error() {
    let input = "123invalid".to_string();
    let error = ParseError::invalid_variable_name(
        "123invalid".to_string(),
        "variable names cannot start with digits".to_string(),
        0,
        input.clone(),
    );

    let error_message = format!("{}", error);
    assert!(error_message.contains("Variable '123invalid' is invalid"));
    assert!(error_message.contains("cannot start with digits"));
}

#[test]
fn test_position_indicator_accuracy() {
    let input = "A & B | C".to_string();
    let error = ParseError::invalid_character('?', 6, input.clone());

    let error_message = format!("{}", error);
    let lines: Vec<&str> = error_message.lines().collect();
    
    // Find the input line and position indicator line
    let input_line = lines.iter().find(|line| line.starts_with("Input: ")).unwrap();
    let indicator_line = lines.iter().find(|line| line.contains("^")).unwrap();
    
    // The '^' should be at the same position as the error character
    let input_text = input_line.strip_prefix("Input: ").unwrap();
    let indicator_text = indicator_line.strip_prefix("       ").unwrap();
    
    assert_eq!(input_text.len(), 9); // "A & B | C"
    assert_eq!(indicator_text.chars().position(|c| c == '^').unwrap(), 6);
}