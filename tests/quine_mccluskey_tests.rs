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
fn test_complex_expression_minimization() {
    let qm = QuineMcCluskey::default();
    
    // Test: A&B&C | A&B&!C | A&!B&C | !A&B&C
    let expr = BooleanExpr::or(
        BooleanExpr::or(
            BooleanExpr::and(
                BooleanExpr::var("A"),
                BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("C")),
            ),
            BooleanExpr::and(
                BooleanExpr::var("A"),
                BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::not(BooleanExpr::var("C"))),
            ),
        ),
        BooleanExpr::or(
            BooleanExpr::and(
                BooleanExpr::var("A"),
                BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("B")), BooleanExpr::var("C")),
            ),
            BooleanExpr::and(
                BooleanExpr::not(BooleanExpr::var("A")),
                BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("C")),
            ),
        ),
    );

    let result = qm.minimize(&expr).unwrap();
    
    // Should be significantly minimized
    assert!(result.term_count() < 4); // Original had 4 terms
    
    // Verify functional equivalence
    use kiln::evaluation::TruthTable;
    let original_table = TruthTable::from_expression(&expr).unwrap();
    let minimized_expr = result.to_boolean_expr().unwrap();
    let minimized_table = TruthTable::from_expression(&minimized_expr).unwrap();
    assert!(original_table.is_equivalent_to(&minimized_table));
}

#[test]
fn test_dont_care_optimization_effectiveness() {
    let qm = QuineMcCluskey::default();
    
    let variables = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    let minterms = vec![0, 2, 4]; // Specific minterms we care about
    let dont_cares = vec![1, 3, 5]; // Don't care conditions
    
    // Minimize without don't-cares
    let without_dc = qm.minimize_with_dont_cares(&variables, &minterms, &[]).unwrap();
    
    // Minimize with don't-cares
    let with_dc = qm.minimize_with_dont_cares(&variables, &minterms, &dont_cares).unwrap();
    
    // Don't-cares should enable better minimization
    assert!(with_dc.literal_count() <= without_dc.literal_count());
}

#[test]
fn test_timeout_behavior() {
    let qm = QuineMcCluskey::new(8, Duration::from_millis(1)); // Very short timeout
    
    // Create a complex expression that might take time to minimize
    let mut expr = BooleanExpr::var("A");
    for i in 1..6 {
        let var_name = format!("V{}", i);
        expr = BooleanExpr::or(
            expr,
            BooleanExpr::and(BooleanExpr::var(&var_name), BooleanExpr::not(BooleanExpr::var("A"))),
        );
    }
    
    let result = qm.minimize(&expr);
    // Might timeout or succeed depending on system speed
    if result.is_err() {
        let error_msg = format!("{}", result.unwrap_err());
        assert!(error_msg.contains("timeout") || error_msg.contains("exceeded"));
    }
}

#[test]
fn test_prime_implicant_chart_complex_case() {
    // Create a case where not all prime implicants are essential
    let pi1 = QMTerm::new(
        vec![Some(true), Some(false), None], // 10-
        vec![4, 6].into_iter().collect(),
    );
    let pi2 = QMTerm::new(
        vec![Some(false), Some(true), None], // 01-
        vec![2, 3].into_iter().collect(),
    );
    let pi3 = QMTerm::new(
        vec![None, Some(false), Some(true)], // -01
        vec![1, 5].into_iter().collect(),
    );
    
    let chart = PrimeImplicantChart::new(vec![pi1, pi2, pi3], vec![1, 2, 3, 4, 5, 6]);
    
    let essential = chart.find_essential_prime_implicants();
    let minimal_cover = chart.find_minimal_cover().unwrap();
    
    // Should find a valid minimal cover
    assert!(!minimal_cover.is_empty());
    assert!(minimal_cover.len() <= 3);
}

#[test]
fn test_algorithm_stats() {
    let qm = QuineMcCluskey::new(10, Duration::from_secs(60));
    let stats = qm.get_stats();
    
    assert_eq!(stats.algorithm_name, "Quine-McCluskey");
    assert_eq!(stats.max_variables_supported, 10);
    assert_eq!(stats.timeout_duration, Duration::from_secs(60));
    assert!(stats.guaranteed_minimal);
}

#[test]
fn test_qm_term_string_representation() {
    let term = QMTerm::new(
        vec![Some(true), None, Some(false), None],
        vec![1, 5].into_iter().collect(),
    );
    
    assert_eq!(term.to_string(), "1-0-");
    assert_eq!(term.count_ones(), 1);
    assert_eq!(term.count_dont_cares(), 2);
}

#[test]
fn test_minimization_preserves_satisfiability() {
    let qm = QuineMcCluskey::default();
    
    // Create a satisfiable but not tautological expression
    let expr = BooleanExpr::or(
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
        BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("A")), BooleanExpr::var("C")),
    );
    
    let minimized = qm.minimize(&expr).unwrap();
    let minimized_expr = minimized.to_boolean_expr().unwrap();
    
    // Check that satisfiability is preserved
    use kiln::evaluation::evaluator::utils;
    let original_satisfiable = utils::is_satisfiable(&expr).unwrap();
    let minimized_satisfiable = utils::is_satisfiable(&minimized_expr).unwrap();
    
    assert_eq!(original_satisfiable, minimized_satisfiable);
    
    // Also check tautology/contradiction preservation
    let original_tautology = utils::is_tautology(&expr).unwrap();
    let minimized_tautology = utils::is_tautology(&minimized_expr).unwrap();
    assert_eq!(original_tautology, minimized_tautology);
}

#[test]
fn test_qm_term_creation() {
    let term = QMTerm::from_minterm(5, 3); // 5 = 101 in binary
    assert_eq!(term.bits, vec![Some(true), Some(false), Some(true)]);
    assert_eq!(term.count_ones(), 2);
    assert_eq!(term.count_dont_cares(), 0);
    assert!(term.covers_minterm(5));
}

#[test]
fn test_qm_term_combination() {
    let term1 = QMTerm::from_minterm(5, 3); // 101 -> [1,0,1] in LSB-first
    let term2 = QMTerm::from_minterm(7, 3); // 111 -> [1,1,1] in LSB-first
    
    assert!(term1.can_combine_with(&term2));
    
    let combined = term1.combine_with(&term2).unwrap();
    assert_eq!(combined.bits, vec![Some(true), None, Some(true)]); // 1-1
    assert!(combined.covers_minterm(5));
    assert!(combined.covers_minterm(7));
}

#[test]
fn test_qm_term_no_combination() {
    let term1 = QMTerm::from_minterm(1, 3); // 001
    let term2 = QMTerm::from_minterm(6, 3); // 110
    
    assert!(!term1.can_combine_with(&term2)); // Differ in 2 positions
    assert!(term1.combine_with(&term2).is_none());
}

#[test]
fn test_simple_minimization() {
    let qm = QuineMcCluskey::default();
    
    // Test A | B
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let result = qm.minimize(&expr).unwrap();
    
    assert_eq!(result.form, CanonicalForm::SumOfProducts);
    assert!(result.term_count() <= 3); // Should be minimized
    
    // Verify correctness by comparing truth tables
    let original_table = TruthTable::from_expression(&expr).unwrap();
    let minimized_expr = result.to_boolean_expr().unwrap();
    let minimized_table = TruthTable::from_expression(&minimized_expr).unwrap();
    assert!(original_table.is_equivalent_to(&minimized_table));
}

#[test]
fn test_minimization_with_dont_cares() {
    let qm = QuineMcCluskey::default();
    
    let variables = vec!["A".to_string(), "B".to_string()];
    let minterms = vec![0, 1]; // A=0,B=0 and A=1,B=0
    let dont_cares = vec![3]; // A=1,B=1 is don't care
    
    let result = qm.minimize_with_dont_cares(&variables, &minterms, &dont_cares).unwrap();
    
    // Should produce a more minimal result than without don't-cares
    assert!(result.term_count() <= 2);
}

#[test]
fn test_prime_implicant_chart() {
    let pi1 = QMTerm::from_minterm(0, 2); // 00
    let pi2 = QMTerm::from_minterm(1, 2); // 01
    let pi3 = QMTerm::from_minterm(2, 2); // 10
    
    let chart = PrimeImplicantChart::new(vec![pi1, pi2, pi3], vec![0, 1, 2]);
    
    // Each prime implicant should cover exactly one minterm
    let essential = chart.find_essential_prime_implicants();
    assert_eq!(essential.len(), 3); // All are essential
    
    let minimal_cover = chart.find_minimal_cover().unwrap();
    assert_eq!(minimal_cover.len(), 3); // Need all three
}

#[test]
fn test_constant_expressions() {
    let qm = QuineMcCluskey::default();
    
    // Test constant false (should produce empty SOP)
    let false_expr = BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::not(BooleanExpr::var("A")),
    );
    
    let result = qm.minimize(&false_expr).unwrap();
    assert_eq!(result.term_count(), 0); // Empty SOP = false
}

#[test]
fn test_variable_limit_enforcement() {
    let qm = QuineMcCluskey::new(2, Duration::from_secs(1)); // Limit to 2 variables
    
    // Create expression with 3 variables
    let expr = BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("C")),
    );
    
    let result = qm.minimize(&expr);
    assert!(result.is_err());
    
    let error_msg = format!("{}", result.unwrap_err());
    assert!(error_msg.contains("cannot handle 3 variables"));
    assert!(error_msg.contains("maximum: 2"));
}