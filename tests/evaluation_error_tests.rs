use std::collections::HashMap;

use kiln::{
    evaluation::{
        evaluator::utils, truth_table::{TruthRow, TruthTable}, variable_extraction::{
            contains_variable, count_variables, extract_variables, extract_variables_in_order, validate_variable_completeness
        }, BatchEvaluator, EvaluationError, Evaluator
    }, 
        parsing::BooleanExpr};

#[test]
fn test_undefined_variable_error() {
    let error = EvaluationError::undefined_variable(
        "X".to_string(),
        vec!["A".to_string(), "B".to_string()],
        "Evaluating expression A & X".to_string(),
    );

    assert_eq!(error.context, "Evaluating expression A & X");
    let error_message = format!("{}", error);
    assert!(error_message.contains("Undefined variable 'X'"));
    assert!(error_message.contains("Available variables: [A, B]"));
    assert!(error_message.contains("Did you mean one of: A, B?"));
}

#[test]
fn test_evaluation_stack_overflow_error() {
    let error = EvaluationError::evaluation_stack_overflow(
        1000,
        "Deeply nested NOT operations".to_string(),
    );

    let error_message = format!("{}", error);
    assert!(error_message.contains("too deeply nested"));
    assert!(error_message.contains("max depth: 1000"));
    assert!(error_message.contains("Simplify your expression"));
}

#[test]
fn test_inconsistent_variable_set_error() {
    let error = EvaluationError::inconsistent_variable_set(
        vec!["A".to_string(), "B".to_string()],
        vec!["A".to_string(), "C".to_string()],
        "Truth table generation".to_string(),
    );

    let error_message = format!("{}", error);
    assert!(error_message.contains("Variable set mismatch"));
    assert!(error_message.contains("Expected: [A, B]"));
    assert!(error_message.contains("Provided: [A, C]"));
}

#[test]
fn test_invalid_truth_table_size_error() {
    let error = EvaluationError::invalid_truth_table_size(
        4, 3, 2, "Truth table validation".to_string(),
    );

    let error_message = format!("{}", error);
    assert!(error_message.contains("Expected 4 rows for 2 variables, got 3 rows"));
    assert!(error_message.contains("internal error"));
}

#[test]
fn test_undefined_variable_with_no_available_variables() {
    let error = EvaluationError::undefined_variable(
        "A".to_string(),
        vec![],
        "Empty expression context".to_string(),
    );

    let error_message = format!("{}", error);
    assert!(error_message.contains("No variables are currently defined"));
}

// Variable extraction tests
#[test]
fn test_extract_single_variable() {
    let expr = BooleanExpr::Variable("A".to_string());
    let variables = extract_variables(&expr);
    assert_eq!(variables, vec!["A".to_string()]);
}

#[test]
fn test_extract_multiple_variables() {
    let expr = BooleanExpr::and(
        BooleanExpr::var("B"),
        BooleanExpr::var("A"),
    );
    let variables = extract_variables(&expr);
    assert_eq!(variables, vec!["A".to_string(), "B".to_string()]); // Sorted
}

#[test]
fn test_extract_duplicate_variables() {
    let expr = BooleanExpr::or(
        BooleanExpr::var("A"),
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
    );
    let variables = extract_variables(&expr);
    assert_eq!(variables, vec!["A".to_string(), "B".to_string()]);
}

#[test]
fn test_extract_with_constants() {
    let expr = BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::Constant(true),
    );
    let variables = extract_variables(&expr);
    assert_eq!(variables, vec!["A".to_string()]);
}

#[test]
fn test_extract_with_not() {
    let expr = BooleanExpr::not(
        BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("A")),
    );
    let variables = extract_variables(&expr);
    assert_eq!(variables, vec!["A".to_string(), "C".to_string()]);
}

#[test]
fn test_validate_variable_completeness_success() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let provided = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    assert!(validate_variable_completeness(&expr, &provided).is_ok());
}

    #[test]
fn test_validate_variable_completeness_failure() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("C"));
    let provided = vec!["A".to_string(), "B".to_string()];
    let result = validate_variable_completeness(&expr, &provided);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), vec!["C".to_string()]);
}

    #[test]
fn test_count_variables() {
    let expr = BooleanExpr::or(
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
        BooleanExpr::var("C"),
    );
    assert_eq!(count_variables(&expr), 3);
}

#[test]
fn test_contains_variable() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    assert!(contains_variable(&expr, "A"));
    assert!(contains_variable(&expr, "B"));
    assert!(!contains_variable(&expr, "C"));
}

#[test]
fn test_extract_variables_in_order() {
    let expr = BooleanExpr::and(
    BooleanExpr::var("C"),
    BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B")),
    );
    let variables = extract_variables_in_order(&expr);
    assert_eq!(variables, vec!["C".to_string(), "A".to_string(), "B".to_string()]);
}

#[test]
fn test_extract_variables_in_order_with_duplicates() {
    let expr = BooleanExpr::or(
        BooleanExpr::var("A"),
        BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("A")),
    );
    let variables = extract_variables_in_order(&expr);
    assert_eq!(variables, vec!["A".to_string(), "B".to_string()]); // A appears first, no duplicates
}

#[test]
fn test_complex_variable_extraction() {
    // Test deeply nested expression: !((A & B) | (C & !D))
    let expr = BooleanExpr::not(
        BooleanExpr::or(
            BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
            BooleanExpr::and(
                BooleanExpr::var("C"),
                BooleanExpr::not(BooleanExpr::var("D")),
            ),
        ),
    );

    let variables = extract_variables(&expr);
    assert_eq!(variables, vec!["A", "B", "C", "D"]);
    assert_eq!(count_variables(&expr), 4);
}

#[test]
fn test_variable_validation_edge_cases() {
    let expr = BooleanExpr::Constant(true);
    
    // Expression with no variables should validate against any variable list
    assert!(validate_variable_completeness(&expr, &[]).is_ok());
    assert!(validate_variable_completeness(&expr, &["A".to_string()]).is_ok());
}

#[test]
fn test_variable_ordering_consistency() {
    let expr = BooleanExpr::and(BooleanExpr::var("Z"), BooleanExpr::var("A"));
    
    let sorted_vars = extract_variables(&expr);
    let order_vars = extract_variables_in_order(&expr);
    
    assert_eq!(sorted_vars, vec!["A", "Z"]); // Alphabetical
    assert_eq!(order_vars, vec!["Z", "A"]); // Order of appearance
}

#[test]
fn test_variable_search_in_nested_expression() {
    let expr = BooleanExpr::not(
        BooleanExpr::or(
            BooleanExpr::and(BooleanExpr::var("X"), BooleanExpr::var("Y")),
            BooleanExpr::Constant(false),
        ),
    );

    assert!(contains_variable(&expr, "X"));
    assert!(contains_variable(&expr, "Y"));
    assert!(!contains_variable(&expr, "Z"));
}