use kiln::minimization::{MinimizationError, helpers};
use kiln::minimization::canonical_forms::{
    CanonicalConverter, CanonicalForm, CanonicalTerm, CanonicalExpression
};
use kiln::minimization::quine_mccluskey::{QuineMcCluskey, QMTerm, PrimeImplicantChart};
use kiln::parsing::BooleanExpr;
use std::time::Duration;
use kiln::minimization::karnaugh_maps::{KarnaughMapMinimizer, KarnaughMap, KMapPosition, KMapGroup};
use kiln::evaluation::TruthTable;
use std::collections::HashSet;

#[test]
fn test_canonical_term_creation() {
    let variables = vec!["A".to_string(), "B".to_string()];
    let values = vec![true, false];
    
    let term = CanonicalTerm::new(variables.clone(), values.clone()).unwrap();
    assert_eq!(term.variables, variables);
    assert_eq!(term.values, values);
    assert_eq!(term.to_binary_string(), "10");
    assert_eq!(term.to_string_with_variables(), "A & !B");
}

#[test]
fn test_canonical_term_covers() {
    let term = CanonicalTerm::new(
        vec!["A".to_string(), "B".to_string()],
        vec![true, false],
    ).unwrap();

    assert!(term.covers(&[true, false]));
    assert!(!term.covers(&[true, true]));
    assert!(!term.covers(&[false, false]));
}

#[test]
fn test_canonical_term_to_boolean_expr() {
    let term = CanonicalTerm::new(
        vec!["A".to_string(), "B".to_string()],
        vec![true, false],
    ).unwrap();

    let expr = term.to_boolean_expr();
    // Should be: A & !B
    match expr {
        BooleanExpr::And(left, right) => {
            assert_eq!(*left, BooleanExpr::Variable("A".to_string()));
            match right.as_ref() {
                BooleanExpr::Not(inner) => {
                    assert_eq!(**inner, BooleanExpr::Variable("B".to_string()));
                }
                _ => panic!("Expected NOT expression"),
            }
        }
        _ => panic!("Expected AND expression"),
    }
}

#[test]
fn test_sop_conversion() {
    let converter = CanonicalConverter::default();
    let expr = BooleanExpr::or(
        BooleanExpr::var("A"),
        BooleanExpr::var("B"),
    );

    let sop = converter.to_sum_of_products(&expr).unwrap();
    assert_eq!(sop.form, CanonicalForm::SumOfProducts);
    assert_eq!(sop.terms.len(), 3); // A&!B, !A&B, A&B (three minterms for A|B)
}

#[test]
fn test_pos_conversion() {
    let converter = CanonicalConverter::default();
    let expr = BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::var("B"),
    );

    let pos = converter.to_product_of_sums(&expr).unwrap();
    assert_eq!(pos.form, CanonicalForm::ProductOfSums);
    assert_eq!(pos.terms.len(), 3); // Three maxterms for A&B
}

#[test]
fn test_canonical_form_detection() {
    let converter = CanonicalConverter::default();

    // Simple variable should be detected as SOP
    let var_expr = BooleanExpr::var("A");
    assert_eq!(converter.detect_canonical_form(&var_expr), Some(CanonicalForm::SumOfProducts));

    // A & B should be detected as SOP (single product term)
    let and_expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    assert_eq!(converter.detect_canonical_form(&and_expr), Some(CanonicalForm::SumOfProducts));
}

#[test]
fn test_canonical_expression_display() {
    let terms = vec![
        CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![true, true]).unwrap(),
        CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![false, true]).unwrap(),
    ];

    let sop_expr = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        terms,
        vec!["A".to_string(), "B".to_string()],
    );

    let display_str = format!("{}", sop_expr);
    assert!(display_str.contains("A & B"));
    assert!(display_str.contains("!A & B"));
    assert!(display_str.contains(" + "));
}

#[test]
fn test_empty_canonical_expression() {
    let empty_sop = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        vec![],
        vec!["A".to_string()],
    );

    let bool_expr = empty_sop.to_boolean_expr().unwrap();
    assert_eq!(bool_expr, BooleanExpr::Constant(false));

    let display_str = format!("{}", empty_sop);
    assert_eq!(display_str, "0");
}

#[test]
fn test_complex_sop_conversion() {
    let converter = CanonicalConverter::default();
    
    // Test: (A & B) | (!A & C)
    let expr = BooleanExpr::or(
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
        BooleanExpr::and(
            BooleanExpr::not(BooleanExpr::var("A")),
            BooleanExpr::var("C"),
        ),
    );

    let sop = converter.to_sum_of_products(&expr).unwrap();
    assert_eq!(sop.form, CanonicalForm::SumOfProducts);
    assert!(sop.term_count() > 0);
    
    // Verify we can convert back to boolean expression
    let reconstructed = sop.to_boolean_expr().unwrap();
    
    // Both expressions should produce the same truth table
    use kiln::evaluation::TruthTable;
    let original_table = TruthTable::from_expression(&expr).unwrap();
    let reconstructed_table = TruthTable::from_expression(&reconstructed).unwrap();
    assert!(original_table.is_equivalent_to(&reconstructed_table));
}

#[test]
fn test_canonical_form_conversion_round_trip() {
    let converter = CanonicalConverter::default();
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));

    // Convert to SOP
    let sop = converter.to_sum_of_products(&expr).unwrap();
    println!("Original SOP: {:?}", sop);
    
    // Convert SOP to POS  
    let pos = converter.convert_form(&sop, CanonicalForm::ProductOfSums).unwrap();
    println!("Converted POS: {:?}", pos);
    
    // Convert POS back to SOP
    let sop_again = converter.convert_form(&pos, CanonicalForm::SumOfProducts).unwrap();
    println!("Round-trip SOP: {:?}", sop_again);
    
    // Debug the truth tables
    let original_expr = sop.to_boolean_expr().unwrap();
    let round_trip_expr = sop_again.to_boolean_expr().unwrap();
    
    let original_table = TruthTable::from_expression(&original_expr).unwrap();
    let round_trip_table = TruthTable::from_expression(&round_trip_expr).unwrap();
    
    println!("Original table: {:?}", original_table);
    println!("Round-trip table: {:?}", round_trip_table);
    
    assert!(original_table.is_equivalent_to(&round_trip_table));
}

#[test]
fn test_canonical_expression_optimization_metrics() {
    let terms = vec![
        CanonicalTerm::new(vec!["A".to_string(), "B".to_string(), "C".to_string()], 
                          vec![true, true, false]).unwrap(),
        CanonicalTerm::new(vec!["A".to_string(), "B".to_string(), "C".to_string()], 
                          vec![false, true, true]).unwrap(),
        CanonicalTerm::new(vec!["A".to_string(), "B".to_string(), "C".to_string()], 
                          vec![true, false, true]).unwrap(),
    ];

    let canonical_expr = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        terms,
        vec!["A".to_string(), "B".to_string(), "C".to_string()],
    );

    assert_eq!(canonical_expr.term_count(), 3);
    assert_eq!(canonical_expr.literal_count(), 9); // 3 terms × 3 variables each
}

#[test]
fn test_canonical_form_detection_edge_cases() {
    let converter = CanonicalConverter::default();

    // Constant expressions
    let true_expr = BooleanExpr::Constant(true);
    let false_expr = BooleanExpr::Constant(false);
    
    assert_eq!(converter.detect_canonical_form(&true_expr), Some(CanonicalForm::SumOfProducts));
    assert_eq!(converter.detect_canonical_form(&false_expr), Some(CanonicalForm::SumOfProducts));

    // Complex nested expression (should return None)
    let complex_expr = BooleanExpr::or(
        BooleanExpr::and(
            BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B")),
            BooleanExpr::var("C"),
        ),
        BooleanExpr::var("D"),
    );
    
    assert_eq!(converter.detect_canonical_form(&complex_expr), None);
}

#[test]
fn test_canonical_term_from_truth_table_row() {
    let variables = vec!["X".to_string(), "Y".to_string(), "Z".to_string()];
    let inputs = vec![true, false, true];
    
    let term = CanonicalTerm::from_inputs(&variables, &inputs).unwrap();
    
    assert_eq!(term.to_binary_string(), "101");
    assert_eq!(term.to_string_with_variables(), "X & !Y & Z");
    assert!(term.covers(&[true, false, true]));
    assert!(!term.covers(&[true, true, true]));
}

#[test]
fn test_canonical_expression_deduplication() {
    // Create duplicate terms
    let term1 = CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap();
    let term2 = CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap(); // Duplicate
    let term3 = CanonicalTerm::new(vec!["A".to_string()], vec![false]).unwrap();
    
    let mut canonical_expr = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        vec![term1, term2, term3],
        vec!["A".to_string()],
    );
    
    assert_eq!(canonical_expr.term_count(), 3); // Before deduplication
    
    canonical_expr.deduplicate();
    assert_eq!(canonical_expr.term_count(), 2); // After deduplication
}