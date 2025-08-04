use std::collections::HashMap;

use kiln::{
    evaluation::{
        evaluator::utils, truth_table::{TruthRow, TruthTable}, variable_extraction::{
            contains_variable, count_variables, extract_variables, extract_variables_in_order, validate_variable_completeness
        }, BatchEvaluator, EvaluationError, Evaluator
    }, parsing::BooleanExpr};

// Truth table tests

#[test]
fn test_truth_row_creation() {
    let row = TruthRow::new(vec![true, false, true], false);
    assert_eq!(row.inputs, vec![true, false, true]);
    assert_eq!(row.output, false);
    assert_eq!(row.input_count(), 3);
    assert_eq!(row.inputs_as_binary_string(), "101");
}

#[test]
fn test_truth_table_from_single_variable() {
    let expr = BooleanExpr::Variable("A".to_string());
    let table = TruthTable::from_expression(&expr).unwrap();
    
    assert_eq!(table.variables, vec!["A"]);
    assert_eq!(table.row_count(), 2);
    
    // Row 0: A=false, output=false
    assert_eq!(table.rows[0].inputs, vec![false]);
    assert_eq!(table.rows[0].output, false);
    
    // Row 1: A=true, output=true
    assert_eq!(table.rows[1].inputs, vec![true]);
    assert_eq!(table.rows[1].output, true);
}

#[test]
fn test_truth_table_from_and_expression() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let table = TruthTable::from_expression(&expr).unwrap();
    
    assert_eq!(table.variables, vec!["A", "B"]);
    assert_eq!(table.row_count(), 4);
    
    // Verify AND truth table
    assert_eq!(table.rows[0].output, false); // 0,0 -> 0
    assert_eq!(table.rows[1].output, false); // 1,0 -> 0  
    assert_eq!(table.rows[2].output, false); // 0,1 -> 0
    assert_eq!(table.rows[3].output, true);  // 1,1 -> 1
}

#[test]
fn test_truth_table_from_not_expression() {
    let expr = BooleanExpr::not(BooleanExpr::var("A"));
    let table = TruthTable::from_expression(&expr).unwrap();
    
    assert_eq!(table.variables, vec!["A"]);
    assert_eq!(table.rows[0].output, true);  // !0 -> 1
    assert_eq!(table.rows[1].output, false); // !1 -> 0
}

#[test]
fn test_truth_table_equivalence() {
    let expr1 = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let expr2 = BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("A")); // Commutative
    
    let table1 = TruthTable::from_expression(&expr1).unwrap();
    let table2 = TruthTable::from_expression(&expr2).unwrap();
    
    assert!(table1.is_equivalent_to(&table2));
}

#[test]
fn test_truth_table_minterms_maxterms() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let table = TruthTable::from_expression(&expr).unwrap();
    
    let minterms = table.get_minterms();
    let maxterms = table.get_maxterms();
    
    assert_eq!(minterms.len(), 1); // Only A=1,B=1 gives true
    assert_eq!(maxterms.len(), 3); // Three combinations give false
    assert_eq!(table.count_true_outputs(), 1);
    assert_eq!(table.count_false_outputs(), 3);
}

#[test]
fn test_truth_table_find_row() {
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let table = TruthTable::from_expression(&expr).unwrap();
    
    let row = table.find_row_for_inputs(&[true, false]).unwrap();
    assert_eq!(row.output, true); // A=1, B=0 -> 1 for OR
    
    let row = table.find_row_for_inputs(&[false, false]).unwrap();
    assert_eq!(row.output, false); // A=0, B=0 -> 0 for OR
}

#[test]
fn test_truth_table_display_formatting() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let table = TruthTable::from_expression(&expr).unwrap();
    
    let output = format!("{}", table);
    assert!(output.contains("A"));
    assert!(output.contains("B"));
    assert!(output.contains("Output"));
    assert!(output.contains("---")); // Separator line
}