use kiln::minimization::{MinimizationError, helpers};
use kiln::minimization::canonical_forms::{
    CanonicalConverter, CanonicalForm, CanonicalTerm, CanonicalExpression
};
use kiln::minimization::optimization_stats::{
    OptimizationStats, ExpressionMetrics, ImprovementMetrics, 
    ComplexityAnalysis, MemoryUsage, PerformanceBenchmark
};
use kiln::parsing::BooleanExpr;
use std::time::Duration;
use kiln::evaluation::TruthTable;
use std::collections::HashSet;

#[test]
fn test_expression_metrics_calculation() {
    let expr = BooleanExpr::and(
        BooleanExpr::var("A"),
        BooleanExpr::or(BooleanExpr::var("B"), BooleanExpr::not(BooleanExpr::var("C")))
    );

    let metrics = ExpressionMetrics::from_expression(&expr).unwrap();
    
    assert_eq!(metrics.variable_count, 3);
    assert_eq!(metrics.gate_count, 3); // AND, OR, NOT
    assert_eq!(metrics.literal_count, 3); // A, B, C
    assert_eq!(metrics.depth, 3); // Standard logic depth: C → NOT → OR → AND
    assert!(metrics.complexity_score > 0.0);
}

#[test]
fn test_improvement_metrics_calculation() {
    // Create mock metrics for testing
    let original = ExpressionMetrics {
        variable_count: 3,
        gate_count: 10,
        literal_count: 8,
        depth: 4,
        term_count: 5,
        complexity_score: 15.0,
        expression_type: "Complex".to_string(),
    };

    let optimized = ExpressionMetrics {
        variable_count: 3,
        gate_count: 6,
        literal_count: 5,
        depth: 3,
        term_count: 3,
        complexity_score: 9.0,
        expression_type: "Optimized".to_string(),
    };

    let improvement = ImprovementMetrics::calculate(&original, &optimized);
    
    assert_eq!(improvement.gate_count_reduction, 4);
    assert_eq!(improvement.gate_count_reduction_percent, 40.0);
    assert_eq!(improvement.literal_count_reduction, 3);
    assert!(!improvement.has_degradation());
}

#[test]
fn test_optimization_stats_creation() {
    let original_expr = BooleanExpr::or(BooleanExpr::var("A"), BooleanExpr::var("B"));
    
    let optimized_terms = vec![
        CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap(),
    ];
    let optimized = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        optimized_terms,
        vec!["A".to_string(), "B".to_string()],
    );

    let stats = OptimizationStats::new(
        "Test Algorithm".to_string(),
        Duration::from_millis(100),
        &original_expr,
        &optimized,
    ).unwrap();

    assert_eq!(stats.algorithm_name, "Test Algorithm");
    assert_eq!(stats.execution_time, Duration::from_millis(100));
    assert!(stats.effectiveness_score() >= 0.0);
    assert!(stats.effectiveness_score() <= 1.0);
}

#[test]
fn test_complexity_analysis() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let canonical = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        vec![CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![true, true]).unwrap()],
        vec!["A".to_string(), "B".to_string()],
    );

    let analysis = ComplexityAnalysis::analyze(&expr, &canonical).unwrap();
    
    assert!(analysis.input_complexity_class.contains("Trivial"));
    assert!(analysis.scalability_assessment.contains("Excellent"));
}

#[test]
fn test_memory_usage_estimation() {
    let expr = BooleanExpr::var("A");
    let canonical = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        vec![CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap()],
        vec!["A".to_string()],
    );

    let memory_usage = MemoryUsage::estimate(&expr, &canonical);
    
    assert!(memory_usage.estimated_peak_mb >= 0.0);
    assert!(memory_usage.memory_efficiency_score >= 0.0);
    assert!(memory_usage.memory_efficiency_score <= 1.0);
}

#[test]
fn test_performance_benchmark() {
    let mut benchmark = PerformanceBenchmark::new();
    
    std::thread::sleep(Duration::from_millis(10));
    benchmark.checkpoint("Phase 1".to_string());
    
    std::thread::sleep(Duration::from_millis(5));
    benchmark.checkpoint("Phase 2".to_string());

    let total = benchmark.total_duration();
    let phases = benchmark.phase_durations();
    
    assert!(total >= Duration::from_millis(15));
    assert_eq!(phases.len(), 2);
    assert_eq!(phases[0].0, "Phase 1");
    assert_eq!(phases[1].0, "Phase 2");
}

#[test]
fn test_optimization_stats_summary() {
    let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
    let canonical = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        vec![CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![true, true]).unwrap()],
        vec!["A".to_string(), "B".to_string()],
    );

    let stats = OptimizationStats::new(
        "Test".to_string(),
        Duration::from_millis(50),
        &expr,
        &canonical,
    ).unwrap();

    let summary = stats.summary();
    assert!(summary.contains("Test"));
    assert!(summary.contains("ms"));
    assert!(summary.contains("Gates:"));
    assert!(summary.contains("Literals:"));
}

#[test]
fn test_significant_improvement_detection() {
    let original = ExpressionMetrics {
        variable_count: 2,
        gate_count: 20,
        literal_count: 15,
        depth: 3,
        term_count: 8,
        complexity_score: 25.0,
        expression_type: "Original".to_string(),
    };

    let optimized = ExpressionMetrics {
        variable_count: 2,
        gate_count: 5,
        literal_count: 4,
        depth: 2,
        term_count: 2,
        complexity_score: 8.0,
        expression_type: "Optimized".to_string(),
    };

    let improvement = ImprovementMetrics::calculate(&original, &optimized);
    
    // 75% gate reduction and ~73% literal reduction should be significant
    assert!(improvement.gate_count_reduction_percent > 10.0);
    assert!(improvement.literal_count_reduction_percent > 15.0);
}

#[test]
fn test_comprehensive_optimization_analysis() {
    // Create a complex original expression
    let original_expr = BooleanExpr::or(
        BooleanExpr::or(
            BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::var("C"))),
            BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::and(BooleanExpr::var("B"), BooleanExpr::not(BooleanExpr::var("C")))),
        ),
        BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("B")), BooleanExpr::var("C"))),
    );

    // Create optimized version (should be just A&(B|C))
    let optimized_terms = vec![
        CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![true, true]).unwrap(),
        CanonicalTerm::new(vec!["A".to_string(), "C".to_string()], vec![true, true]).unwrap(),
    ];
    let optimized = CanonicalExpression::new(
        CanonicalForm::SumOfProducts,
        optimized_terms,
        vec!["A".to_string(), "B".to_string(), "C".to_string()],
    );

    let mut stats = OptimizationStats::new(
        "Test-Quine-McCluskey".to_string(),
        Duration::from_millis(250),
        &original_expr,
        &optimized,
    ).unwrap();

    // Add algorithm-specific data
    stats.add_algorithm_data("prime_implicants_found".to_string(), "8".to_string());
    stats.add_algorithm_data("essential_prime_implicants".to_string(), "2".to_string());

    // Verify comprehensive analysis
    assert_eq!(stats.algorithm_name, "Test-Quine-McCluskey");
    assert!(stats.original_metrics.gate_count > stats.optimized_metrics.gate_count);
    assert!(stats.is_significant_improvement());
    assert!(stats.effectiveness_score() > 0.5); // Should be a good optimization
   assert!(stats.algorithm_specific_data.contains_key("prime_implicants_found"));
   
   // Test summary generation
   let summary = stats.summary();
   assert!(summary.contains("Test-Quine-McCluskey"));
   assert!(summary.contains("250"));
   assert!(summary.contains("reduction"));
   
   // Verify improvement metrics
   assert!(!stats.improvement_metrics.has_degradation());
   assert!(stats.improvement_metrics.gate_count_reduction > 0);
   assert!(stats.improvement_metrics.literal_count_reduction > 0);
}

#[test]
fn test_expression_metrics_for_different_types() {
   // Test constant expression
   let constant_expr = BooleanExpr::Constant(true);
   let constant_metrics = ExpressionMetrics::from_expression(&constant_expr).unwrap();
   assert_eq!(constant_metrics.variable_count, 0);
   assert_eq!(constant_metrics.gate_count, 0);
   assert_eq!(constant_metrics.literal_count, 0);
   assert_eq!(constant_metrics.depth, 0);

   // Test single variable
   let var_expr = BooleanExpr::var("X");
   let var_metrics = ExpressionMetrics::from_expression(&var_expr).unwrap();
   assert_eq!(var_metrics.variable_count, 1);
   assert_eq!(var_metrics.gate_count, 0);
   assert_eq!(var_metrics.literal_count, 1);
   assert_eq!(var_metrics.depth, 0);
   assert_eq!(var_metrics.expression_type, "Single Variable");

   // Test negated variable
   let not_expr = BooleanExpr::not(BooleanExpr::var("Y"));
   let not_metrics = ExpressionMetrics::from_expression(&not_expr).unwrap();
   assert_eq!(not_metrics.variable_count, 1);
   assert_eq!(not_metrics.gate_count, 1);
   assert_eq!(not_metrics.literal_count, 1);
   assert_eq!(not_metrics.depth, 1);
   assert_eq!(not_metrics.expression_type, "Negated Variable");

   // Test complex expression
   let complex_expr = BooleanExpr::or(
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::not(BooleanExpr::var("B"))),
       BooleanExpr::and(BooleanExpr::not(BooleanExpr::var("C")), BooleanExpr::var("D")),
   );
   let complex_metrics = ExpressionMetrics::from_expression(&complex_expr).unwrap();
   assert_eq!(complex_metrics.variable_count, 4);
   assert!(complex_metrics.gate_count >= 5); // OR, 2×AND, 2×NOT
   assert_eq!(complex_metrics.literal_count, 4);
   assert!(complex_metrics.depth >= 2);
   assert!(complex_metrics.expression_type.contains("Complex"));
}

#[test]
fn test_improvement_metrics_edge_cases() {
   // Test case where optimization makes things worse
   let worse_original = ExpressionMetrics {
       variable_count: 2,
       gate_count: 3,
       literal_count: 2,
       depth: 2,
       term_count: 1,
       complexity_score: 5.0,
       expression_type: "Simple".to_string(),
   };

   let worse_optimized = ExpressionMetrics {
       variable_count: 2,
       gate_count: 5,
       literal_count: 4,
       depth: 3,
       term_count: 2,
       complexity_score: 8.0,
       expression_type: "Worse".to_string(),
   };

   let degraded_improvement = ImprovementMetrics::calculate(&worse_original, &worse_optimized);
   assert!(degraded_improvement.has_degradation());
   assert!(degraded_improvement.gate_count_reduction < 0);
   assert!(degraded_improvement.gate_count_reduction_percent < 0.0);

   // Test perfect optimization (to constants)
   let perfect_original = ExpressionMetrics {
       variable_count: 3,
       gate_count: 10,
       literal_count: 8,
       depth: 4,
       term_count: 5,
       complexity_score: 20.0,
       expression_type: "Complex".to_string(),
   };

   let perfect_optimized = ExpressionMetrics {
       variable_count: 0,
       gate_count: 0,
       literal_count: 0,
       depth: 0,
       term_count: 1,
       complexity_score: 0.0,
       expression_type: "Constant".to_string(),
   };

   let perfect_improvement = ImprovementMetrics::calculate(&perfect_original, &perfect_optimized);
   assert_eq!(perfect_improvement.gate_count_reduction_percent, 100.0);
   assert_eq!(perfect_improvement.literal_count_reduction_percent, 100.0);
   assert_eq!(perfect_improvement.primary_improvement(), "Gate Count");
}

#[test]
fn test_complexity_analysis_scaling() {
   // Test small input
   let small_expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
   let small_canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![true, true]).unwrap()],
       vec!["A".to_string(), "B".to_string()],
   );

   let small_analysis = ComplexityAnalysis::analyze(&small_expr, &small_canonical).unwrap();
   assert!(small_analysis.input_complexity_class.contains("Trivial"));
   assert!(small_analysis.scalability_assessment.contains("Excellent"));
   assert!(small_analysis.algorithm_time_complexity.contains("O(1)"));

   // Test medium input
   let mut medium_expr = BooleanExpr::var("A");
   for i in 1..6 {
       let var_name = format!("V{}", i);
       medium_expr = BooleanExpr::or(medium_expr, BooleanExpr::var(&var_name));
   }

   let medium_canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap()],
       vec!["A".to_string(), "V1".to_string(), "V2".to_string(), "V3".to_string(), "V4".to_string(), "V5".to_string()],
   );

   let medium_analysis = ComplexityAnalysis::analyze(&medium_expr, &medium_canonical).unwrap();
   assert!(medium_analysis.input_complexity_class.contains("Medium"));
   assert!(medium_analysis.algorithm_time_complexity.contains("O(2^"));
}

#[test]
fn test_memory_usage_estimation_accuracy() {
   // Test with different variable counts
   let single_var = BooleanExpr::var("A");
   let single_canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap()],
       vec!["A".to_string()],
   );

   let single_memory = MemoryUsage::estimate(&single_var, &single_canonical);
   assert!(single_memory.estimated_peak_mb < 1.0); // Should be very small

   // Test with more variables
   let multi_var = BooleanExpr::and(
       BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
       BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("D")),
   );
   let multi_canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(
           vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()], 
           vec![true, true, true, true]
       ).unwrap()],
       vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()],
   );

   let multi_memory = MemoryUsage::estimate(&multi_var, &multi_canonical);
   assert!(multi_memory.estimated_peak_mb > single_memory.estimated_peak_mb);
   assert!(multi_memory.truth_table_size_mb > 0.0);
}

#[test]
fn test_performance_benchmark_detailed() {
   let mut benchmark = PerformanceBenchmark::new();
   
   // Simulate algorithm phases
   std::thread::sleep(Duration::from_millis(20));
   benchmark.checkpoint("Parse Expression".to_string());
   
   std::thread::sleep(Duration::from_millis(30));
   benchmark.checkpoint("Generate Truth Table".to_string());
   
   std::thread::sleep(Duration::from_millis(50));
   benchmark.checkpoint("Find Prime Implicants".to_string());
   
   std::thread::sleep(Duration::from_millis(10));
   benchmark.checkpoint("Select Minimal Cover".to_string());

   let total_duration = benchmark.total_duration();
   let phase_durations = benchmark.phase_durations();
   let slowest_phase = benchmark.slowest_phase();

   // Verify timing measurements
   assert!(total_duration >= Duration::from_millis(110));
   assert_eq!(phase_durations.len(), 4);
   
   // Check phase names
   let phase_names: Vec<&String> = phase_durations.iter().map(|(name, _)| name).collect();
   assert!(phase_names.contains(&&"Parse Expression".to_string()));
   assert!(phase_names.contains(&&"Find Prime Implicants".to_string()));
   
   // Slowest phase should be "Find Prime Implicants" (50ms)
   assert!(slowest_phase.is_some());
   let (slowest_name, slowest_duration) = slowest_phase.unwrap();
   assert_eq!(slowest_name, "Find Prime Implicants");
   assert!(slowest_duration >= Duration::from_millis(45)); // Allow some tolerance
}

#[test]
fn test_optimization_stats_effectiveness_scoring() {
   // Test high effectiveness optimization
   let high_eff_original = BooleanExpr::or(
       BooleanExpr::or(
           BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")),
           BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::not(BooleanExpr::var("B"))),
       ),
       BooleanExpr::and(BooleanExpr::var("C"), BooleanExpr::var("D")),
   );

   let high_eff_optimized = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![
           CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap(), // A
           CanonicalTerm::new(vec!["C".to_string(), "D".to_string()], vec![true, true]).unwrap(), // C&D
       ],
       vec!["A".to_string(), "B".to_string(), "C".to_string(), "D".to_string()],
   );

   let high_stats = OptimizationStats::new(
       "High-Effectiveness".to_string(),
       Duration::from_millis(100),
       &high_eff_original,
       &high_eff_optimized,
   ).unwrap();

   assert!(high_stats.effectiveness_score() > 0.6);
   assert!(high_stats.is_significant_improvement());

   // Test low effectiveness (minimal improvement)
   let low_eff_original = BooleanExpr::var("A");
   let low_eff_optimized = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(vec!["A".to_string()], vec![true]).unwrap()],
       vec!["A".to_string()],
   );

   let low_stats = OptimizationStats::new(
       "Low-Effectiveness".to_string(),
       Duration::from_millis(10),
       &low_eff_original,
       &low_eff_optimized,
   ).unwrap();

   assert!(low_stats.effectiveness_score() < 0.2); // Minimal improvement
   assert!(!low_stats.is_significant_improvement());
}

#[test]
fn test_algorithm_specific_data_management() {
   let expr = BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B"));
   let canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(vec!["A".to_string(), "B".to_string()], vec![true, true]).unwrap()],
       vec!["A".to_string(), "B".to_string()],
   );

   let mut stats = OptimizationStats::new(
       "Algorithm-Test".to_string(),
       Duration::from_millis(50),
       &expr,
       &canonical,
   ).unwrap();

   // Add various algorithm-specific metrics
   stats.add_algorithm_data("iterations".to_string(), "15".to_string());
   stats.add_algorithm_data("convergence_threshold".to_string(), "0.001".to_string());
   stats.add_algorithm_data("heuristic_used".to_string(), "greedy".to_string());
   stats.add_algorithm_data("memory_peak_mb".to_string(), "2.5".to_string());

   // Verify data storage
   assert_eq!(stats.algorithm_specific_data.len(), 4);
   assert_eq!(stats.algorithm_specific_data.get("iterations"), Some(&"15".to_string()));
   assert_eq!(stats.algorithm_specific_data.get("heuristic_used"), Some(&"greedy".to_string()));
   assert!(stats.algorithm_specific_data.contains_key("convergence_threshold"));

   // Verify data persists in summary (though not directly displayed)
   let summary = stats.summary();
   assert!(summary.contains("Algorithm-Test"));
}

#[test]
fn test_expression_type_classification_comprehensive() {
   // Test various expression types
   let test_cases = vec![
       (BooleanExpr::Constant(false), "Constant"),
       (BooleanExpr::var("X"), "Single Variable"),
       (BooleanExpr::not(BooleanExpr::var("Y")), "Negated Variable"),
       (BooleanExpr::and(BooleanExpr::var("A"), BooleanExpr::var("B")), "Simple Conjunction"),
       (BooleanExpr::or(BooleanExpr::var("C"), BooleanExpr::var("D")), "Simple Disjunction"),
       (BooleanExpr::not(BooleanExpr::and(BooleanExpr::var("E"), BooleanExpr::var("F"))), "Complex Negation"),
       (BooleanExpr::and(
           BooleanExpr::or(BooleanExpr::var("G"), BooleanExpr::var("H")),
           BooleanExpr::var("I")
       ), "Complex AND Expression"),
       (BooleanExpr::or(
           BooleanExpr::and(BooleanExpr::var("J"), BooleanExpr::var("K")),
           BooleanExpr::var("L")
       ), "Complex OR Expression"),
   ];

   for (expr, expected_type) in test_cases {
       let metrics = ExpressionMetrics::from_expression(&expr).unwrap();
       assert!(metrics.expression_type.contains(expected_type), 
              "Expression {:?} should be classified as containing '{}', but got '{}'", 
              expr, expected_type, metrics.expression_type);
   }
}

#[test]
fn test_bottleneck_identification() {
   // Test variable count bottleneck
   let many_vars : Vec<String> = vec!["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"]
       .into_iter()
       .map(|s| s.to_string())
       .collect();

   let many_var_canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       vec![CanonicalTerm::new(many_vars.clone(), vec![true; 12]).unwrap()],
       many_vars,
   );

   let var_expr = BooleanExpr::var("A"); // Placeholder
   let var_analysis = ComplexityAnalysis::analyze(&var_expr, &many_var_canonical).unwrap();
   assert!(var_analysis.bottleneck_analysis.contains("Variable count"));

   // Test term count bottleneck
   let many_terms: Vec<CanonicalTerm> = (0..60)
       .map(|i| CanonicalTerm::new(vec![format!("V{}", i)], vec![true]).unwrap())
       .collect();

   let term_canonical = CanonicalExpression::new(
       CanonicalForm::SumOfProducts,
       many_terms,
       vec!["V0".to_string()],
   );

   let term_analysis = ComplexityAnalysis::analyze(&var_expr, &term_canonical).unwrap();
   assert!(term_analysis.bottleneck_analysis.contains("Term count"));
}

