use kiln::parsing::{parser::{BooleanExpr, Parser}, precedence::{OperatorInfo, Precedence}, tokens::{Token, Tokenizer}, ParseError};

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