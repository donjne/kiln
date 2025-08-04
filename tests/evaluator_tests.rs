use std::collections::HashMap;
use kiln::{
    evaluation::{
        evaluator::utils, truth_table::{TruthRow, TruthTable}, variable_extraction::{
            contains_variable, count_variables, extract_variables, extract_variables_in_order, validate_variable_completeness
        }, BatchEvaluator, EvaluationError, Evaluator
    }, parsing::BooleanExpr};

#[test]
fn test_simple_variable_evaluation() {
    let evaluator = Evaluator::default();
    let expr = BooleanExpr::var("A");
    
    let mut assignments = HashMap::new();
    assignments.insert("A".to_string(), true);
    
    let result = evaluator.evaluate_with_assignments(&expr, &assignments).unwrap();
    assert_eq!(result, true);
    
    assignments.insert("A".to_string(), false);
    let result = evaluator.evaluate_with_assignments(&expr, &assignments).unwrap();
    assert_eq!(result, false);
}

#[test]
fn test_and_expression_evaluation() {
    let evaluator = Evaluator::default();
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    
    let test_cases = [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (true, true, true),
    ];

    for (a_val, b_val, expected) in test_cases {
        let mut assignments = HashMap::new();
        assignments.insert("A".to_string(), a_val);
        assignments.insert("B".to_string(), b_val);
        
        let result = evaluator.evaluate_with_assignments(&expr, &assignments).unwrap();
        assert_eq!(result, expected, "Failed for A={}, B={}", a_val, b_val);
    }
}

#[test]
fn test_short_circuit_evaluation() {
    let evaluator = Evaluator::default();
    
    // For AND: false && X should not evaluate X
    let expr = BooleanExpr::and(
        BooleanExpr::Constant(false),
        BooleanExpr::var("UNDEFINED"), // This variable is not in assignments
    );
    
    let assignments = HashMap::new(); // Empty - UNDEFINED is not defined
    let result = evaluator.evaluate_with_assignments(&expr, &assignments).unwrap();
    assert_eq!(result, false); // Should succeed due to short-circuiting
    
    // For OR: true || X should not evaluate X
    let expr = BooleanExpr::or(
        BooleanExpr::Constant(true),
        BooleanExpr::var("UNDEFINED"),
    );
    
    let result = evaluator.evaluate_with_assignments(&expr, &assignments).unwrap();
    assert_eq!(result, true); // Should succeed due to short-circuiting
}

#[test]
fn test_undefined_variable_error_for_evaluator() {
    let evaluator = Evaluator::default();
    let expr = BooleanExpr::var("MISSING");
    
    let assignments = HashMap::new();
    let result = evaluator.evaluate_with_assignments(&expr, &assignments);
    
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(format!("{}", error).contains("Undefined variable 'MISSING'"));
}

#[test]
fn test_batch_evaluation() {
    let batch_evaluator = BatchEvaluator::default();
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    
    let variables = vec!["A".to_string(), "B".to_string()];
    let assignment_sets = vec![
        vec![false, false],
        vec![true, false],
        vec![false, true],
        vec![true, true],
    ];
    
    let results = batch_evaluator.evaluate_batch(&expr, &variables, &assignment_sets).unwrap();
    assert_eq!(results, vec![false, false, false, true]);
}

#[test]
fn test_exhaustive_evaluation() {
    let batch_evaluator = BatchEvaluator::default();
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    
    let variables = vec!["A".to_string(), "B".to_string()];
    let results = batch_evaluator.evaluate_exhaustive(&expr, &variables).unwrap();
    
    assert_eq!(results.len(), 4);
    // OR truth table: false, true, true, true
    let outputs: Vec<bool> = results.iter().map(|(_, output)| *output).collect();
    assert_eq!(outputs, vec![false, true, true, true]);
}

#[test]
fn test_complex_expression_evaluation() {
    // Test: (A & B) | (!C & D)
    let expr = BooleanExpr::or(
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
        BooleanExpr::and(
            BooleanExpr::not(BooleanExpr::var("C")),
            BooleanExpr::var("D"),
        ),
    );

    let evaluator = Evaluator::default();
    
    // Test case: A=true, B=true, C=false, D=false
    // (true & true) | (!false & false) = true | (true & false) = true | false = true
    let mut assignments = HashMap::new();
    assignments.insert("A".to_string(), true);
    assignments.insert("B".to_string(), true);
    assignments.insert("C".to_string(), false);
    assignments.insert("D".to_string(), false);
    
    let result = evaluator.evaluate_with_assignments(&expr, &assignments).unwrap();
    assert_eq!(result, true);
}

#[test]
fn test_ordered_assignments() {
    let evaluator = Evaluator::default();
    let expr = BooleanExpr::and(BooleanExpr::var("X"), BooleanExpr::var("Y"));
    
    let variables = vec!["X".to_string(), "Y".to_string()];
    let values = vec![true, false];
    
    let result = evaluator.evaluate_with_ordered_assignments(&expr, &variables, &values).unwrap();
    assert_eq!(result, false); // true & false = false
}

#[test]
fn test_utils_quick_eval() {
    let expr = BooleanExpr::not(BooleanExpr::var("flag"));
    
    let result = utils::quick_eval(&expr, &[("flag", false)]).unwrap();
    assert_eq!(result, true); // !false = true
    
    let result = utils::quick_eval(&expr, &[("flag", true)]).unwrap();
    assert_eq!(result, false); // !true = false
}

#[test]
fn test_utils_tautology_detection() {
    // A | !A is always true
    let tautology = BooleanExpr::or(
        BooleanExpr::var("A"),
        BooleanExpr::not(BooleanExpr::var("A")),
    );
    
    assert!(utils::is_tautology(&tautology).unwrap());
    assert!(!utils::is_contradiction(&tautology).unwrap());
    assert!(utils::is_satisfiable(&tautology).unwrap());
}

#[test]
fn test_utils_contradiction_detection() {
    // A & !A is always false
    let contradiction = BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::not(BooleanExpr::var("A")),
    );
    
    assert!(!utils::is_tautology(&contradiction).unwrap());
    assert!(utils::is_contradiction(&contradiction).unwrap());
    assert!(!utils::is_satisfiable(&contradiction).unwrap());
}

#[test]
fn test_utils_satisfiable_detection() {
    // A & B is satisfiable (true when A=true, B=true)
    let satisfiable = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    
    assert!(!utils::is_tautology(&satisfiable).unwrap());
    assert!(!utils::is_contradiction(&satisfiable).unwrap());
    assert!(utils::is_satisfiable(&satisfiable).unwrap());
}

#[test]
fn test_recursion_depth_limit() {
    let evaluator = Evaluator::new(5); // Very low limit for testing
    
    // Create deeply nested expression: !(!(!(!(!A))))
    let mut expr = BooleanExpr::var("A");
    for _ in 0..10 {
        expr = BooleanExpr::not(expr);
    }
    
    let mut assignments = HashMap::new();
    assignments.insert("A".to_string(), true);
    
    let result = evaluator.evaluate_with_assignments(&expr, &assignments);
    assert!(result.is_err());
    assert!(format!("{}", result.unwrap_err()).contains("stack overflow"));
}

#[test]
fn test_batch_error_context() {
    let batch_evaluator = BatchEvaluator::default();
    let expr = BooleanExpr::var("MISSING");
    
    let variables = vec!["A".to_string()];
    let assignment_sets = vec![vec![true], vec![false]];
    
    let result = batch_evaluator.evaluate_batch(&expr, &variables, &assignment_sets);
    assert!(result.is_err());
    
    let error_msg = format!("{}", result.unwrap_err());
    assert!(error_msg.contains("Batch evaluation set"));
}