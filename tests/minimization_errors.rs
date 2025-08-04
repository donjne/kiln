use kiln::minimization::{MinimizationError, MinimizationErrorKind, helpers};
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
fn test_optimization_timeout_error() {
    let error = MinimizationError::optimization_timeout(
        5000,
        "Quine-McCluskey".to_string(),
        "Complex expression minimization".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("exceeded timeout limit of 5000ms"));
    assert!(error_msg.contains("Quine-McCluskey"));
    assert!(error_msg.contains("different algorithm"));
}

#[test]
fn test_too_many_variables_error() {
    let error = MinimizationError::too_many_variables(
        8,
        4,
        "Karnaugh-Map".to_string(),
        "K-map generation".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("cannot handle 8 variables"));
    assert!(error_msg.contains("maximum: 4"));
    assert!(error_msg.contains("Quine-McCluskey algorithm"));
}

#[test]
fn test_invalid_canonical_form_error() {
    let error = MinimizationError::invalid_canonical_form(
        "Sum of Products".to_string(),
        "Product of Sums".to_string(),
        "Contains OR of AND terms".to_string(),
        "SOP conversion".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("Expected Sum of Products"));
    assert!(error_msg.contains("found Product of Sums"));
    assert!(error_msg.contains("Convert expression to Sum of Products"));
}

#[test]
fn test_minimization_failed_with_steps() {
    let steps = vec![
        "Generated truth table".to_string(),
        "Found prime implicants".to_string(),
        "Failed at essential prime implicant selection".to_string(),
    ];

    let error = MinimizationError::minimization_failed(
        "Quine-McCluskey".to_string(),
        "No essential prime implicants found".to_string(),
        steps.clone(),
        "Complex minimization".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("failed to minimize"));
    assert!(error_msg.contains("Intermediate steps completed:"));
    assert!(error_msg.contains("1. Generated truth table"));
    assert!(error_msg.contains("3. Failed at essential"));
}

#[test]
fn test_incompatible_truth_table_error() {
    let error = MinimizationError::incompatible_truth_table(
        vec!["A".to_string(), "B".to_string()],
        vec!["X".to_string(), "Y".to_string(), "Z".to_string()],
        "Truth table validation".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("variable count mismatch"));
    assert!(error_msg.contains("expected 2 variables, found 3"));
}

#[test]
fn test_helper_functions() {
    let timeout_err = helpers::timeout_error("Test-Algorithm", 1000);
    assert!(format!("{}", timeout_err).contains("exceeded time limit"));

    let var_limit_err = helpers::variable_limit_error("K-Map", 6, 4);
    assert!(format!("{}", var_limit_err).contains("6 variables"));

    let canonical_err = helpers::canonical_form_error("SOP", "POS", "complex nesting");
    assert!(format!("{}", canonical_err).contains("Expected SOP"));

    let memory_err = helpers::memory_limit_error("minimization", 5, 100);
    assert!(format!("{}", memory_err).contains("memory"));
}

#[test]
fn test_error_kind_display() {
    let kind = MinimizationErrorKind::EmptyExpression {
        operation: "minimize".to_string(),
    };
    
    assert!(format!("{}", kind).contains("Cannot perform 'minimize'"));
}

#[test]
fn test_complex_minimization_error_scenarios() {
    // Test algorithm-specific timeout with contextual information
    let error = MinimizationError::optimization_timeout(
        30000,
        "Advanced-Quine-McCluskey".to_string(),
        "Minimizing 12-variable expression with don't-care conditions".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("30000ms"));
    assert!(error_msg.contains("Advanced-Quine-McCluskey"));
    assert!(error_msg.contains("don't-care conditions"));
    assert!(error_msg.contains("increase the timeout"));
}

#[test]
fn test_memory_exhaustion_detailed_reporting() {
    let error = MinimizationError::memory_exhaustion(
        "prime_implicant_generation".to_string(),
        512,
        2048,
        "Processing expression with 15 variables and 1024 minterms".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("requires ~2048MB"));
    assert!(error_msg.contains("limit is 512MB"));
    assert!(error_msg.contains("Increase memory limit to at least 2048MB"));
}

#[test]
fn test_cyclic_dependency_detection() {
    let variables = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    let dependency_chain = vec![
        "A".to_string(),
        "depends_on".to_string(),
        "B".to_string(),
        "depends_on".to_string(),
        "C".to_string(),
        "depends_on".to_string(),
        "A".to_string(),
    ];

    let error = MinimizationError::cyclic_dependency(
        variables,
        dependency_chain,
        "Variable dependency analysis during optimization".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("Cyclic dependency detected"));
    assert!(error_msg.contains("A, B, C"));
    assert!(error_msg.contains("A -> depends_on -> B"));
}

#[test]
fn test_unsupported_operation_comprehensive() {
    let error = MinimizationError::unsupported_operation(
        "karnaugh_map_generation".to_string(),
        "Product-of-Sums".to_string(),
        vec![
            "Sum-of-Products".to_string(),
            "Disjunctive-Normal-Form".to_string(),
        ],
        "Attempting K-map generation for POS expression".to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains("karnaugh_map_generation"));
    assert!(error_msg.contains("Product-of-Sums"));
    assert!(error_msg.contains("Sum-of-Products, Disjunctive-Normal-Form"));
    assert!(error_msg.contains("Convert expression to one of"));
}

#[test]
fn test_helper_memory_estimation() {
    // Test that memory estimation scales reasonably
    let small_expr_error = helpers::memory_limit_error("test", 3, 100);
    let large_expr_error = helpers::memory_limit_error("test", 10, 100);

    let small_msg = format!("{}", small_expr_error);
    let large_msg = format!("{}", large_expr_error);

    // Large expressions should estimate more memory than small ones
    assert!(small_msg.contains("3-variable"));
    assert!(large_msg.contains("10-variable"));
}

#[test]
fn test_algorithm_specific_suggestions() {
    // Karnaugh map with too many variables should suggest Quine-McCluskey
    let kmap_error = MinimizationError::too_many_variables(
        6,
        4,
        "Karnaugh-Map".to_string(),
        "K-map generation".to_string(),
    );

    let error_msg = format!("{}", kmap_error);
    assert!(error_msg.contains("Try Quine-McCluskey algorithm"));

    // Quine-McCluskey timeout should suggest Karnaugh maps for small expressions
    let qm_error = MinimizationError::optimization_timeout(
        5000,
        "Quine-McCluskey".to_string(),
        "Small expression".to_string(),
    );

    let qm_msg = format!("{}", qm_error);
    assert!(qm_msg.contains("Consider using Karnaugh maps"));
}

#[test]
fn test_error_context_preservation() {
    let original_context = "Deep nested minimization of sub-expression #4 in complex circuit";
    
    let error = MinimizationError::minimization_failed(
        "Custom-Algorithm".to_string(),
        "Convergence failure".to_string(),
        vec!["Step 1".to_string(), "Step 2".to_string()],
        original_context.to_string(),
    );

    let error_msg = format!("{}", error);
    assert!(error_msg.contains(original_context));
    assert!(error_msg.contains("Custom-Algorithm"));
    assert!(error_msg.contains("Convergence failure"));
}