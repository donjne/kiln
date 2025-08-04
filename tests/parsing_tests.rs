use kiln::parsing::{parser::{BooleanExpr, Parser}, precedence::{OperatorInfo, Precedence}, tokens::{Token, Tokenizer}, ParseError};

#[test]
fn test_parse_simple_variable() {
    let tokens = Tokenizer::new("A".to_string()).tokenize().unwrap();
    let parser = Parser::new(tokens, "A".to_string());
    let expr = parser.parse().unwrap();
    
    assert_eq!(expr, BooleanExpr::Variable("A".to_string()));
}

#[test]
fn test_parse_and_expression() {
    let tokens = Tokenizer::new("A & B".to_string()).tokenize().unwrap();
    let parser = Parser::new(tokens, "A & B".to_string());
    let expr = parser.parse().unwrap();
    
    assert_eq!(expr, BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::var("B")
    ));
}

#[test]
fn test_parse_precedence() {
    let tokens = Tokenizer::new("A | B & C".to_string()).tokenize().unwrap();
    let parser = Parser::new(tokens, "A | B & C".to_string());
    let expr = parser.parse().unwrap();
    
    // Should parse as A | (B & C) due to precedence
    assert_eq!(expr, BooleanExpr::or(
        BooleanExpr::var("A"),
        BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("C"))
    ));
}

#[test]
fn test_parse_parentheses() {
    let tokens = Tokenizer::new("(A | B) & C".to_string()).tokenize().unwrap();
    let parser = Parser::new(tokens, "(A | B) & C".to_string());
    let expr = parser.parse().unwrap();
    
    assert_eq!(expr, BooleanExpr::and(
        BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B")),
        BooleanExpr::var("C")
    ));
}

#[test]
fn test_parse_not_expression() {
    let tokens = Tokenizer::new("!A & B".to_string()).tokenize().unwrap();
    let parser = Parser::new(tokens, "!A & B".to_string());
    let expr = parser.parse().unwrap();
    
    assert_eq!(expr, BooleanExpr::and(
        BooleanExpr::not(BooleanExpr::var("A")),
        BooleanExpr::var("B")
    ));
}