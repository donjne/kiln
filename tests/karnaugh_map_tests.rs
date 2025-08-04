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
fn test_kmap_position() {
    let pos = KMapPosition::new(1, 2);
    assert_eq!(pos.row, 1);
    assert_eq!(pos.col, 2);
}

#[test]
fn test_kmap_from_simple_expression() {
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let truth_table = TruthTable::from_expression(&expr).unwrap();
    let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

    assert_eq!(kmap.rows, 2);
    assert_eq!(kmap.cols, 2);
    assert_eq!(kmap.variables.len(), 2);
}

#[test]
fn test_kmap_group_validation() {
    let variables = vec!["A".to_string(), "B".to_string()];
    let truth_table = TruthTable::from_expression(&BooleanExpr::var("A")).unwrap();
    let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

    // Valid group: single cell
    let single_cell = vec![KMapPosition::new(0, 0)].into_iter().collect();
    let group = KMapGroup::new(single_cell, variables.clone());
    assert!(group.is_valid_rectangular_group(&kmap));

    // Valid group: two adjacent cells
    let adjacent_cells = vec![KMapPosition::new(0, 0), KMapPosition::new(0, 1)].into_iter().collect();
    let group = KMapGroup::new(adjacent_cells, variables);
    assert!(group.is_valid_rectangular_group(&kmap));
}

#[test]
fn test_kmap_minimization() {
    let minimizer = KarnaughMapMinimizer::default();
    
    // Test A | B (should be minimized efficiently)
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let result = minimizer.minimize(&expr).unwrap();
    
    assert_eq!(result.form, CanonicalForm::SumOfProducts);
    
    // Verify correctness
    let original_table = TruthTable::from_expression(&expr).unwrap();
    let minimized_expr = result.to_boolean_expr().unwrap();
    let minimized_table = TruthTable::from_expression(&minimized_expr).unwrap();
    assert!(original_table.is_equivalent_to(&minimized_table));
}

#[test]
fn test_kmap_display() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let truth_table = TruthTable::from_expression(&expr).unwrap();
    let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

    let display_str = format!("{}", kmap);
    assert!(display_str.contains("0"));
    assert!(display_str.contains("1"));
    assert!(display_str.contains("+"));
    assert!(display_str.contains("|"));
}

#[test]
fn test_variable_limit_enforcement() {
    let minimizer = KarnaughMapMinimizer::new(3);
    
    // Create 4-variable expression
    let expr = BooleanExpr::and(
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
        BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("D")),
    );
    
    let result = minimizer.minimize(&expr);
    assert!(result.is_err());
    
    let error_msg = format!("{}", result.unwrap_err());
    assert!(error_msg.contains("cannot handle 4 variables"));
}

#[test]
fn test_gray_code_conversion() {
    // Test Gray code to binary conversion
    assert_eq!(KarnaughMap::gray_to_binary_2bit(0), [false, false]);
    assert_eq!(KarnaughMap::gray_to_binary_2bit(1), [false, true]);
    assert_eq!(KarnaughMap::gray_to_binary_2bit(2), [true, true]);
    assert_eq!(KarnaughMap::gray_to_binary_2bit(3), [true, false]);

    // Test binary to Gray code conversion
    assert_eq!(KarnaughMap::binary_to_gray_2bit([false, false]), 0);
    assert_eq!(KarnaughMap::binary_to_gray_2bit([false, true]), 1);
    assert_eq!(KarnaughMap::binary_to_gray_2bit([true, true]), 2);
    assert_eq!(KarnaughMap::binary_to_gray_2bit([true, false]), 3);
}

#[test]
fn test_group_literal_count() {
    let variables = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    let mut group = KMapGroup::new(HashSet::new(), variables);
    
    // Set some fixed values
    group.fixed_values = vec![Some(true), None, Some(false)]; // A=1, B=don't care, C=0
    
    assert_eq!(group.literal_count(), 2); // A and C are fixed
}

#[test]
fn test_minimization_steps() {
    let minimizer = KarnaughMapMinimizer::default();
    let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    
    let steps = minimizer.get_minimization_steps(&expr).unwrap();
    assert!(!steps.is_empty());
    assert!(steps[0].contains("Generated Karnaugh Map"));
    assert!(steps.iter().any(|step| step.contains("groups")));
}

#[test]
fn test_3_variable_kmap_minimization() {
    let minimizer = KarnaughMapMinimizer::default();
    
    // Test: A&B&C | A&B&!C | A&!B&C (should minimize to A&B | A&C)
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
        BooleanExpr::and(
            BooleanExpr::var("A"),
            BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("B")), BooleanExpr::var("C")),
        ),
    );

    let result = minimizer.minimize(&expr).unwrap();
    
    // Should be significantly minimized
    assert!(result.term_count() <= 2);
    
    // Verify functional equivalence
    let original_table = TruthTable::from_expression(&expr).unwrap();
    let minimized_expr = result.to_boolean_expr().unwrap();
    let minimized_table = TruthTable::from_expression(&minimized_expr).unwrap();
    assert!(original_table.is_equivalent_to(&minimized_table));
}

#[test]
fn test_4_variable_kmap_complex_case() {
   let minimizer = KarnaughMapMinimizer::default();
   
   // Create a 4-variable expression with optimization potential
   // A&B&C&D | A&B&C&!D | A&!B&C&D | !A&B&C&D
   let expr = BooleanExpr::or(
       BooleanExpr::or(
           BooleanExpr::and(
               BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
               BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("D")),
           ),
           BooleanExpr::and(
               BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
               BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::not(BooleanExpr::var("D"))),
           ),
       ),
       BooleanExpr::or(
           BooleanExpr::and(
               BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::not(BooleanExpr::var("B"))),
               BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("D")),
           ),
           BooleanExpr::and(
               BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("A")), BooleanExpr::var("B")),
               BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("D")),
           ),
       ),
   );

   let result = minimizer.minimize(&expr).unwrap();
   
   // Should be minimized (original has 4 terms)
   assert!(result.term_count() < 4);
   
   // Verify correctness
   let original_table = TruthTable::from_expression(&expr).unwrap();
   let minimized_expr = result.to_boolean_expr().unwrap();
   let minimized_table = TruthTable::from_expression(&minimized_expr).unwrap();
   assert!(original_table.is_equivalent_to(&minimized_table));
}

#[test]
fn test_kmap_wraparound_groups() {
   // Test K-map's ability to handle wraparound groups (corners, edges)
   let variables = vec!["A".to_string(), "B".to_string()];
   let truth_table = TruthTable::from_expression(&BooleanExpr::var("A")).unwrap();
   let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

   // Create a wraparound group (corners of 2x2 K-map)
   let corner_positions = vec![
       KMapPosition::new(0, 0),
       KMapPosition::new(0, 1),
       KMapPosition::new(1, 0), 
       KMapPosition::new(1, 1),
   ].into_iter().collect();

   let group = KMapGroup::new(corner_positions, variables);
   
   // This should be valid as it covers the entire 2x2 K-map
   assert!(group.is_valid_rectangular_group(&kmap));
   assert_eq!(group.size(), 4);
}

#[test]
fn test_kmap_essential_prime_implicant_detection() {
   let minimizer = KarnaughMapMinimizer::default();
   
   // Create expression where some prime implicants are essential
   // Use A&!B | !A&B (XOR-like, should have essential prime implicants)
   let expr = BooleanExpr::or(
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::not(BooleanExpr::var("B"))),
       BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("A")), BooleanExpr::var("B")),
   );

   let truth_table = TruthTable::from_expression(&expr).unwrap();
   let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();
   let groups = kmap.find_all_groups();
   let essential = minimizer.find_essential_prime_implicants(&groups, &kmap);

   // For XOR pattern, each 1 should be covered by only one minimal group
   assert!(!essential.is_empty());
}

#[test]
fn test_kmap_position_to_variable_mapping() {
   let expr = BooleanExpr::or(
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
       BooleanExpr::var("C"),
   );
   let truth_table = TruthTable::from_expression(&expr).unwrap();
   let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

   // Test that K-map positions correctly map back to variable assignments
   for row in 0..kmap.rows {
       for col in 0..kmap.cols {
           let pos = KMapPosition::new(row, col);
           let inputs = kmap.kmap_position_to_inputs(pos);
           
           // Should have correct number of variables
           assert_eq!(inputs.len(), kmap.variables.len());
           
           // Test a specific known mapping
           if kmap.variables.len() == 3 {
               // For 3 variables, verify Gray code ordering works
               let reconstructed_pos = KarnaughMap::truth_table_to_kmap_position(&inputs, 3);
               assert_eq!(reconstructed_pos, (row, col));
           }
       }
   }
}

#[test]
fn test_kmap_group_implication_calculation() {
   let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
   let truth_table = TruthTable::from_expression(&expr).unwrap();
   let mut kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

   // Create a group that should have specific variable implications
   let positions = vec![KMapPosition::new(1, 1)].into_iter().collect(); // A=1, B=1
   let mut group = KMapGroup::new(positions, kmap.variables.clone());
   
   kmap.calculate_group_implications(&mut group);
   
   // Both A and B should be fixed to true for this group
   assert_eq!(group.fixed_values[0], Some(true));  // A
   assert_eq!(group.fixed_values[1], Some(true));  // B
   assert_eq!(group.literal_count(), 2);
}

#[test]
fn test_kmap_display_formatting() {
   let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
   let truth_table = TruthTable::from_expression(&expr).unwrap();
   let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

   let display_output = format!("{}", kmap);
   
   // Should have proper table structure
   assert!(display_output.contains("+"));  // Table borders
   assert!(display_output.contains("|"));  // Column separators
   assert!(display_output.contains("0"));  // Some zero values
   assert!(display_output.contains("1"));  // Some one values
   
   // Should have row/column indices
   assert!(display_output.lines().count() >= 4); // Header, separator, rows, footer
}

#[test]
fn test_kmap_empty_expression_handling() {
   let minimizer = KarnaughMapMinimizer::default();
   
   // Create expression that's always false
   let false_expr = BooleanExpr::and(
       BooleanExpr::var("A"),
       BooleanExpr::not(BooleanExpr::var("A")),
   );

   let result = minimizer.minimize(&false_expr).unwrap();
   assert_eq!(result.term_count(), 0); // Should produce empty SOP (false)
   
   let minimized_expr = result.to_boolean_expr().unwrap();
   assert_eq!(minimized_expr, BooleanExpr::Constant(false));
}

#[test]
fn test_kmap_minimization_steps_detail() {
   let minimizer = KarnaughMapMinimizer::default();
   let expr = BooleanExpr::and(
       BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B")),
       BooleanExpr::var("C"),
   );

   let steps = minimizer.get_minimization_steps(&expr).unwrap();
   
   // Should have detailed step-by-step information
   assert!(steps.len() >= 4); // At least 4 major steps
   
   // Check for specific step content
   assert!(steps.iter().any(|step| step.contains("Generated Karnaugh Map")));
   assert!(steps.iter().any(|step| step.contains("Found") && step.contains("groups")));
   assert!(steps.iter().any(|step| step.contains("essential prime implicants")));
   assert!(steps.iter().any(|step| step.contains("minimal cover")));
   
   // Should include K-map visualization
   assert!(steps.iter().any(|step| step.contains("K-map:") && step.contains("+")));
}

#[test]
fn test_kmap_vs_truth_table_consistency() {
   let expr = BooleanExpr::or(
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::not(BooleanExpr::var("B"))),
       BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("A")), BooleanExpr::var("B")),
   );

   let truth_table = TruthTable::from_expression(&expr).unwrap();
   let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

   // Verify that every truth table row maps correctly to K-map
   for (row_idx, row) in truth_table.rows.iter().enumerate() {
       let (kmap_row, kmap_col) = KarnaughMap::truth_table_to_kmap_position(
           &row.inputs, 
           truth_table.variable_count()
       );
       
       let kmap_value = kmap.get_value(KMapPosition::new(kmap_row, kmap_col)).unwrap();
       assert_eq!(kmap_value, row.output, 
                 "Mismatch at truth table row {}: expected {}, got {}", 
                 row_idx, row.output, kmap_value);
   }
}

#[test]
fn test_kmap_large_group_preference() {
   let minimizer = KarnaughMapMinimizer::default();
   
   // Create expression where larger groups should be preferred
   // A&B | A&!B should minimize to just A
   let expr = BooleanExpr::or(
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::not(BooleanExpr::var("B"))),
   );

   let result = minimizer.minimize(&expr).unwrap();
   
   // Should minimize to single term: A
   assert_eq!(result.term_count(), 1);
   
   let minimized_expr = result.to_boolean_expr().unwrap();
   
   // Verify this is indeed just A
   use kiln::evaluation::evaluator::utils;
   let test_cases = [
       (vec![("A", true), ("B", true)], true),
       (vec![("A", true), ("B", false)], true),
       (vec![("A", false), ("B", true)], false),
       (vec![("A", false), ("B", false)], false),
   ];

   for (assignments, expected) in test_cases {
       let result = utils::quick_eval(&minimized_expr, &assignments).unwrap();
       assert_eq!(result, expected, "Failed for assignments: {:?}", assignments);
   }
}

#[test]
fn test_kmap_single_variable_edge_case() {
   let minimizer = KarnaughMapMinimizer::default();
   
   // Single variable expression
   let expr = BooleanExpr::var("X");
   let result = minimizer.minimize(&expr).unwrap();
   
   assert_eq!(result.term_count(), 1);
   assert_eq!(result.variables, vec!["X".to_string()]);
   
   let minimized_expr = result.to_boolean_expr().unwrap();
   assert_eq!(minimized_expr, BooleanExpr::Variable("X".to_string()));
}

#[test]
fn test_kmap_power_of_2_group_validation() {
   let variables = vec!["A".to_string(), "B".to_string()];
   let expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
   let truth_table = TruthTable::from_expression(&expr).unwrap();
   let kmap = KarnaughMap::from_truth_table(&truth_table).unwrap();

   // Test various group sizes
   let single_cell = vec![KMapPosition::new(0, 0)].into_iter().collect();
   let group1 = KMapGroup::new(single_cell, variables.clone());
   assert!(group1.is_valid_rectangular_group(&kmap)); // Size 1 is power of 2

   let two_cells = vec![KMapPosition::new(0, 0), KMapPosition::new(0, 1)].into_iter().collect();
   let group2 = KMapGroup::new(two_cells, variables.clone());
   assert!(group2.is_valid_rectangular_group(&kmap)); // Size 2 is power of 2

   // Test invalid group size (3 is not power of 2)
   let three_cells = vec![
       KMapPosition::new(0, 0), 
       KMapPosition::new(0, 1), 
       KMapPosition::new(1, 0)
   ].into_iter().collect();
   let group3 = KMapGroup::new(three_cells, variables);
   assert!(!group3.is_valid_rectangular_group(&kmap)); // Size 3 is not power of 2
}
