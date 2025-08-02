use kiln::parsing::{ParseError, tokens::{Token, Tokenizer}};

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

// Fix this test in tests/parsing_tests.rs
#[test]
fn test_unexpected_end_of_input_error() {
    let input = "A &".to_string();
    let error = ParseError::unexpected_end_of_input(
        vec!["variable".to_string(), "(".to_string()],
        input.clone(),
    );

    assert_eq!(error.position, input.len());
    let error_message = format!("{}", error);
    assert!(error_message.contains("expected: variable, (")); // Fixed expectation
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

#[test]
fn test_tokenize_simple_expression() {
    let tokenizer = Tokenizer::new("A & B".to_string());
    let tokens = tokenizer.tokenize().unwrap();
    
    assert_eq!(tokens, vec![
        Token::Variable("A".to_string()),
        Token::And,
        Token::Variable("B".to_string()),
    ]);
}

#[test]
fn test_tokenize_with_parentheses() {
    let tokenizer = Tokenizer::new("(A | B) & C".to_string());
    let tokens = tokenizer.tokenize().unwrap();
    
    assert_eq!(tokens, vec![
        Token::LeftParen,
        Token::Variable("A".to_string()),
        Token::Or,
        Token::Variable("B".to_string()),
        Token::RightParen,
        Token::And,
        Token::Variable("C".to_string()),
    ]);
}

#[test]
fn test_tokenize_word_operators() {
    let tokenizer = Tokenizer::new("A AND B OR NOT C".to_string());
    let tokens = tokenizer.tokenize().unwrap();
    
    assert_eq!(tokens, vec![
        Token::Variable("A".to_string()),
        Token::And,
        Token::Variable("B".to_string()),
        Token::Or,
        Token::Not,
        Token::Variable("C".to_string()),
    ]);
}

#[test]
fn test_tokenize_constants() {
    let tokenizer = Tokenizer::new("TRUE & FALSE".to_string());
    let tokens = tokenizer.tokenize().unwrap();
    
    assert_eq!(tokens, vec![
        Token::Constant(true),
        Token::And,
        Token::Constant(false),
    ]);
}

#[test]
fn test_invalid_character() {
    let tokenizer = Tokenizer::new("A # B".to_string());
    let result = tokenizer.tokenize();
    
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert_eq!(error.position, 2);
}

#[test]
fn test_variable_starting_with_digit() {
    let tokenizer = Tokenizer::new("123abc".to_string());
    let result = tokenizer.tokenize();
    
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(format!("{}", error).contains("cannot start with digits"));
}

#[test]
fn test_reserved_keyword_as_variable() {
    let tokenizer = Tokenizer::new("and".to_string());
    let result = tokenizer.tokenize();
    
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(format!("{}", error).contains("reserved keyword"));
}

#[test]
fn test_whitespace_handling() {
    let tokenizer = Tokenizer::new("  A   &   B  ".to_string());
    let tokens = tokenizer.tokenize().unwrap();
    
    assert_eq!(tokens, vec![
        Token::Variable("A".to_string()),
        Token::And,
        Token::Variable("B".to_string()),
    ]);
}