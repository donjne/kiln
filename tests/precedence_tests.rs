use kiln::parsing::{parser::{BooleanExpr, Parser}, precedence::{OperatorInfo, Precedence}, tokens::{Token, Tokenizer}, ParseError};

#[test]
fn test_precedence_ordering() {
    assert!(Precedence::Not > Precedence::And);
    assert!(Precedence::And > Precedence::Or);
    assert!(Precedence::Or > Precedence::Lowest);
}

#[test]
fn test_token_precedence() {
    assert_eq!(Token::Not.precedence(), Precedence::Not);
    assert_eq!(Token::And.precedence(), Precedence::And);
    assert_eq!(Token::Or.precedence(), Precedence::Or);
}

#[test]
fn test_associativity() {
    assert!(Token::And.is_left_associative());
    assert!(Token::Or.is_left_associative());
    assert!(Token::Not.is_right_associative());
}

#[test]
fn test_binding_power() {
    let (left, right) = Precedence::Not.binding_power();
    assert!(right < left); // Right-associative

    let (left, right) = Precedence::And.binding_power();
    assert!(left < right); // Left-associative
}

#[test]
fn test_operator_classification() {
    assert!(Token::And.is_binary_operator());
    assert!(Token::Or.is_binary_operator());
    assert!(Token::Not.is_unary_operator());
    assert!(!Token::Variable("A".to_string()).is_binary_operator());
}