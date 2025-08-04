use crate::parsing::BooleanExpr;
use crate::minimization::{MinimizationResult, CanonicalExpression};
use std::time::{Duration, Instant};
use std::collections::HashMap;

/// Statistics about an optimization run
#[derive(Debug, Clone)]
pub struct OptimizationStats {
    pub algorithm_name: String,
    pub execution_time: Duration,
    pub original_metrics: ExpressionMetrics,
    pub optimized_metrics: ExpressionMetrics,
    pub improvement_metrics: ImprovementMetrics,
    pub complexity_analysis: ComplexityAnalysis,
    pub memory_usage: MemoryUsage,
    pub algorithm_specific_data: HashMap<String, String>,
}

impl OptimizationStats {
    pub fn new(
        algorithm_name: String,
        execution_time: Duration,
        original_expr: &BooleanExpr,
        optimized_expr: &CanonicalExpression,
    ) -> MinimizationResult<Self> {
        let original_metrics = ExpressionMetrics::from_expression(original_expr)?;
        let optimized_metrics = ExpressionMetrics::from_canonical(optimized_expr)?;
        let improvement_metrics = ImprovementMetrics::calculate(&original_metrics, &optimized_metrics);
        let complexity_analysis = ComplexityAnalysis::analyze(original_expr, optimized_expr)?;
        let memory_usage = MemoryUsage::estimate(original_expr, optimized_expr);

        Ok(Self {
            algorithm_name,
            execution_time,
            original_metrics,
            optimized_metrics,
            improvement_metrics,
            complexity_analysis,
            memory_usage,
            algorithm_specific_data: HashMap::new(),
        })
    }

    /// Add algorithm-specific metadata
    pub fn add_algorithm_data(&mut self, key: String, value: String) {
        self.algorithm_specific_data.insert(key, value);
    }

    /// Get the overall optimization effectiveness score (0.0 to 1.0)
    pub fn effectiveness_score(&self) -> f64 {
        // Only consider positive improvements (negative values mean degradation)
        let gate_improvement = (self.improvement_metrics.gate_count_reduction_percent / 100.0).max(0.0);
        let literal_improvement = (self.improvement_metrics.literal_count_reduction_percent / 100.0).max(0.0);
        let depth_improvement = (self.improvement_metrics.depth_reduction_percent / 100.0).max(0.0);

        // More generous weighting that rewards any significant improvement
        let score = gate_improvement * 0.4 + literal_improvement * 0.4 + depth_improvement * 0.2;
        
        // Boost score if we have significant improvements in multiple areas
        let significant_improvements = [gate_improvement > 0.1, literal_improvement > 0.1, depth_improvement > 0.1]
            .iter().filter(|&&x| x).count();
        
        let boost = if significant_improvements >= 2 { 0.2 } else { 0.0 };
        
        (score + boost).max(0.0).min(1.0)
    }

    /// Check if the optimization was significant
    pub fn is_significant_improvement(&self) -> bool {
        self.improvement_metrics.gate_count_reduction_percent > 10.0 ||
        self.improvement_metrics.literal_count_reduction_percent > 15.0
    }

    /// Generate a human-readable summary
    pub fn summary(&self) -> String {
        format!(
            "Algorithm: {} | Time: {:.2}ms | Gates: {} → {} ({:.1}% reduction) | Literals: {} → {} ({:.1}% reduction) | Effectiveness: {:.1}%",
            self.algorithm_name,
            self.execution_time.as_secs_f64() * 1000.0,
            self.original_metrics.gate_count,
            self.optimized_metrics.gate_count,
            self.improvement_metrics.gate_count_reduction_percent,
            self.original_metrics.literal_count,
            self.optimized_metrics.literal_count,
            self.improvement_metrics.literal_count_reduction_percent,
            self.effectiveness_score() * 100.0
        )
    }
}

/// Detailed metrics about a Boolean expression
#[derive(Debug, Clone)]
pub struct ExpressionMetrics {
    pub variable_count: usize,
    pub gate_count: usize,
    pub literal_count: usize,
    pub depth: usize,
    pub term_count: usize,
    pub complexity_score: f64,
    pub expression_type: String,
}

impl ExpressionMetrics {
    pub fn from_expression(expr: &BooleanExpr) -> MinimizationResult<Self> {
        use crate::evaluation::variable_extraction::extract_variables;

        let variables = extract_variables(expr);
        let variable_count = variables.len();
        let gate_count = Self::count_gates(expr);
        let literal_count = Self::count_literals(expr);
        let depth = Self::calculate_depth(expr);
        let term_count = Self::estimate_term_count(expr);
        let complexity_score = Self::calculate_complexity_score(gate_count, literal_count, depth);
        let expression_type = Self::classify_expression_type(expr);

        Ok(Self {
            variable_count,
            gate_count,
            literal_count,
            depth,
            term_count,
            complexity_score,
            expression_type,
        })
    }

    pub fn from_canonical(canonical: &CanonicalExpression) -> MinimizationResult<Self> {
        let bool_expr = canonical.to_boolean_expr()?;
        let mut metrics = Self::from_expression(&bool_expr)?;
        
        // Update with canonical-specific information
        metrics.term_count = canonical.term_count();
        metrics.literal_count = canonical.literal_count();
        metrics.expression_type = format!("{}", canonical.form);
        
        Ok(metrics)
    }

    fn count_gates(expr: &BooleanExpr) -> usize {
        match expr {
            BooleanExpr::Variable(_) | BooleanExpr::Constant(_) => 0,
            BooleanExpr::Not(inner) => 1 + Self::count_gates(inner),
            BooleanExpr::And(left, right) | BooleanExpr::Or(left, right) => {
                1 + Self::count_gates(left) + Self::count_gates(right)
            }
        }
    }

    fn count_literals(expr: &BooleanExpr) -> usize {
        match expr {
            BooleanExpr::Variable(_) => 1,
            BooleanExpr::Constant(_) => 0,
            BooleanExpr::Not(inner) => Self::count_literals(inner),
            BooleanExpr::And(left, right) | BooleanExpr::Or(left, right) => {
                Self::count_literals(left) + Self::count_literals(right)
            }
        }
    }

    fn calculate_depth(expr: &BooleanExpr) -> usize {
        // Standard logic depth: maximum number of gates in any path from input to output
        match expr {
            BooleanExpr::Variable(_) | BooleanExpr::Constant(_) => 0,
            BooleanExpr::Not(inner) => 1 + Self::calculate_depth(inner),
            BooleanExpr::And(left, right) | BooleanExpr::Or(left, right) => {
                let left_depth = Self::calculate_depth(left);
                let right_depth = Self::calculate_depth(right);
                1 + left_depth.max(right_depth)
            }
        }
    }

    fn estimate_term_count(expr: &BooleanExpr) -> usize {
        match expr {
            BooleanExpr::Variable(_) | BooleanExpr::Constant(_) => 1,
            BooleanExpr::Not(_) => 1,
            BooleanExpr::And(left, right) => {
                // AND doesn't increase term count significantly
                Self::estimate_term_count(left).max(Self::estimate_term_count(right))
            }
            BooleanExpr::Or(left, right) => {
                // OR typically adds terms
                Self::estimate_term_count(left) + Self::estimate_term_count(right)
            }
        }
    }

    fn calculate_complexity_score(gate_count: usize, literal_count: usize, depth: usize) -> f64 {
        // Weighted complexity score considering multiple factors
        let gate_weight = 0.4;
        let literal_weight = 0.4;
        let depth_weight = 0.2;

        (gate_count as f64 * gate_weight) + 
        (literal_count as f64 * literal_weight) + 
        (depth as f64 * depth_weight)
    }

    fn classify_expression_type(expr: &BooleanExpr) -> String {
        match expr {
            BooleanExpr::Variable(_) => "Single Variable".to_string(),
            BooleanExpr::Constant(_) => "Constant".to_string(),
            BooleanExpr::Not(inner) => {
                match inner.as_ref() {
                    BooleanExpr::Variable(_) => "Negated Variable".to_string(),
                    _ => "Complex Negation".to_string(),
                }
            }
            BooleanExpr::And(_, _) => {
                if Self::is_simple_conjunction(expr) {
                    "Simple Conjunction".to_string()
                } else {
                    "Complex AND Expression".to_string()
                }
            }
            BooleanExpr::Or(_, _) => {
                if Self::is_simple_disjunction(expr) {
                    "Simple Disjunction".to_string()
                } else {
                    "Complex OR Expression".to_string()
                }
            }
        }
    }

    fn is_simple_conjunction(expr: &BooleanExpr) -> bool {
        match expr {
            BooleanExpr::And(left, right) => {
                Self::is_literal(left) && Self::is_literal(right)
            }
            _ => false,
        }
    }

    fn is_simple_disjunction(expr: &BooleanExpr) -> bool {
        match expr {
            BooleanExpr::Or(left, right) => {
                Self::is_literal(left) && Self::is_literal(right)
            }
            _ => false,
        }
    }

    fn is_literal(expr: &BooleanExpr) -> bool {
        match expr {
            BooleanExpr::Variable(_) => true,
            BooleanExpr::Not(inner) => matches!(inner.as_ref(), BooleanExpr::Variable(_)),
            _ => false,
        }
    }
}

/// Metrics comparing original and optimized expressions
#[derive(Debug, Clone)]
pub struct ImprovementMetrics {
    pub gate_count_reduction: i32,
    pub gate_count_reduction_percent: f64,
    pub literal_count_reduction: i32,
    pub literal_count_reduction_percent: f64,
    pub depth_reduction: i32,
    pub depth_reduction_percent: f64,
    pub complexity_reduction: f64,
    pub complexity_reduction_percent: f64,
}

impl ImprovementMetrics {
    pub fn calculate(original: &ExpressionMetrics, optimized: &ExpressionMetrics) -> Self {
        let gate_reduction = original.gate_count as i32 - optimized.gate_count as i32;
        let gate_reduction_percent = if original.gate_count > 0 {
            (gate_reduction as f64 / original.gate_count as f64) * 100.0
        } else {
            0.0
        };

        let literal_reduction = original.literal_count as i32 - optimized.literal_count as i32;
        let literal_reduction_percent = if original.literal_count > 0 {
            (literal_reduction as f64 / original.literal_count as f64) * 100.0
        } else {
            0.0
        };

        let depth_reduction = original.depth as i32 - optimized.depth as i32;
        let depth_reduction_percent = if original.depth > 0 {
            (depth_reduction as f64 / original.depth as f64) * 100.0
        } else {
            0.0
        };

        let complexity_reduction = original.complexity_score - optimized.complexity_score;
        let complexity_reduction_percent = if original.complexity_score > 0.0 {
            (complexity_reduction / original.complexity_score) * 100.0
        } else {
            0.0
        };

        Self {
            gate_count_reduction: gate_reduction,
            gate_count_reduction_percent: gate_reduction_percent,
            literal_count_reduction: literal_reduction,
            literal_count_reduction_percent: literal_reduction_percent,
            depth_reduction,
            depth_reduction_percent,
            complexity_reduction,
            complexity_reduction_percent,
        }
    }

    /// Check if any metric shows degradation (negative improvement)
    pub fn has_degradation(&self) -> bool {
        self.gate_count_reduction < 0 || 
        self.literal_count_reduction < 0 || 
        self.depth_reduction < 0
    }

    /// Get the most significant improvement category
    pub fn primary_improvement(&self) -> String {
        // Explicit ordering to ensure Gate Count wins ties
        let gate_reduction = self.gate_count_reduction_percent.abs();
        let literal_reduction = self.literal_count_reduction_percent.abs();
        let depth_reduction = self.depth_reduction_percent.abs();
        let complexity_reduction = self.complexity_reduction_percent.abs() * 0.5; // Lower weight
        
        // Gate Count gets priority in ties
        if gate_reduction >= literal_reduction && gate_reduction >= depth_reduction && gate_reduction >= complexity_reduction {
            "Gate Count".to_string()
        } else if literal_reduction >= depth_reduction && literal_reduction >= complexity_reduction {
            "Literal Count".to_string()
        } else if depth_reduction >= complexity_reduction {
            "Depth".to_string()
        } else {
            "Complexity".to_string()
        }
    }
}

/// Analysis of algorithmic complexity for the optimization
#[derive(Debug, Clone)]
pub struct ComplexityAnalysis {
    pub input_complexity_class: String,
    pub algorithm_time_complexity: String,
    pub space_complexity: String,
    pub scalability_assessment: String,
    pub bottleneck_analysis: String,
}

impl ComplexityAnalysis {
    pub fn analyze(original: &BooleanExpr, optimized: &CanonicalExpression) -> MinimizationResult<Self> {
        use crate::evaluation::variable_extraction::extract_variables;

        let variable_count = extract_variables(original).len();
        let input_complexity = Self::classify_input_complexity(variable_count);
        let algorithm_complexity = Self::estimate_algorithm_complexity(variable_count);
        let space_complexity = Self::estimate_space_complexity(variable_count);
        let scalability = Self::assess_scalability(variable_count);
        let bottleneck = Self::identify_bottleneck(variable_count, optimized);

        Ok(Self {
            input_complexity_class: input_complexity,
            algorithm_time_complexity: algorithm_complexity,
            space_complexity,
            scalability_assessment: scalability,
            bottleneck_analysis: bottleneck,
        })
    }

    fn classify_input_complexity(variable_count: usize) -> String {
        match variable_count {
            0..=2 => "Trivial (≤2 variables)".to_string(),
            3..=4 => "Small (3-4 variables)".to_string(),
            5..=8 => "Medium (5-8 variables)".to_string(),
            9..=12 => "Large (9-12 variables)".to_string(),
            _ => "Very Large (>12 variables)".to_string(),
        }
    }

    fn estimate_algorithm_complexity(variable_count: usize) -> String {
        // Conservative estimate for most minimization algorithms
        if variable_count <= 4 {
            "O(1) - Constant".to_string()
        } else if variable_count <= 8 {
            format!("O(2^{}) - Exponential in variables", variable_count)
        } else {
            format!("O(3^{}) - Super-exponential", variable_count)
        }
    }

    fn estimate_space_complexity(variable_count: usize) -> String {
        if variable_count <= 6 {
            format!("O(2^{}) - Truth table size", variable_count)
        } else {
            format!("O(2^{}) - Exponential memory requirement", variable_count)
        }
    }

    fn assess_scalability(variable_count: usize) -> String {
        match variable_count {
            0..=4 => "Excellent - Scales well".to_string(),
            5..=8 => "Good - Manageable complexity".to_string(),
            9..=12 => "Fair - Requires optimization".to_string(),
            13..=16 => "Poor - Approaching limits".to_string(),
            _ => "Critical - May require approximation algorithms".to_string(),
        }
    }

    fn identify_bottleneck(variable_count: usize, optimized: &CanonicalExpression) -> String {
        // Use the maximum of input variables and optimized variables for bottleneck analysis
        let max_variable_count = variable_count.max(optimized.variables.len());
        
        if max_variable_count > 10 {
            "Variable count - Too many variables for exact algorithms".to_string()
        } else if optimized.term_count() > 50 {
            "Term count - Large number of terms to process".to_string()
        } else if optimized.literal_count() > 100 {
            "Literal count - High literal complexity".to_string()
        } else {
            "No significant bottleneck identified".to_string()
        }
    }
}

/// Memory usage estimation for optimization process
#[derive(Debug, Clone)]
pub struct MemoryUsage {
    pub estimated_peak_mb: f64,
    pub truth_table_size_mb: f64,
    pub intermediate_storage_mb: f64,
    pub output_size_mb: f64,
    pub memory_efficiency_score: f64,
}

impl MemoryUsage {
    pub fn estimate(original: &BooleanExpr, optimized: &CanonicalExpression) -> Self {
        use crate::evaluation::variable_extraction::extract_variables;

        let variable_count = extract_variables(original).len();
        let truth_table_size = Self::estimate_truth_table_memory(variable_count);
        let intermediate_size = Self::estimate_intermediate_memory(variable_count);
        let output_size = Self::estimate_output_memory(optimized);
        let peak_memory = truth_table_size + intermediate_size + output_size;
        let efficiency = Self::calculate_memory_efficiency(variable_count, peak_memory);

        Self {
            estimated_peak_mb: peak_memory,
            truth_table_size_mb: truth_table_size,
            intermediate_storage_mb: intermediate_size,
            output_size_mb: output_size,
            memory_efficiency_score: efficiency,
        }
    }

    fn estimate_truth_table_memory(variable_count: usize) -> f64 {
        if variable_count == 0 {
            return 0.0;
        }
        
        let rows = 1_u64 << variable_count.min(20); // Prevent overflow
        let bytes_per_row = 8 + (variable_count * 1); // Row overhead + boolean values
        (rows * bytes_per_row as u64) as f64 / (1024.0 * 1024.0)
    }

    fn estimate_intermediate_memory(variable_count: usize) -> f64 {
        // Estimate memory for prime implicants, groupings, etc.
        if variable_count <= 4 {
            0.1 // Very small
        } else if variable_count <= 8 {
            variable_count as f64 * 0.5
        } else {
            variable_count as f64 * variable_count as f64 * 0.1
        }
    }

    fn estimate_output_memory(optimized: &CanonicalExpression) -> f64 {
        let term_size = optimized.term_count() * 100; // Rough estimate in bytes
        let variable_size = optimized.variables.len() * 50;
        (term_size + variable_size) as f64 / (1024.0 * 1024.0)
    }

    fn calculate_memory_efficiency(variable_count: usize, peak_memory: f64) -> f64 {
        let theoretical_minimum = variable_count as f64 * 0.001; // Very rough baseline
        if peak_memory <= theoretical_minimum {
            1.0
        } else {
            (theoretical_minimum / peak_memory).min(1.0).max(0.0)
        }
    }
}

/// Performance benchmarking utilities
pub struct PerformanceBenchmark {
    pub start_time: Instant,
    pub checkpoints: Vec<(String, Instant)>,
}

impl PerformanceBenchmark {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            checkpoints: Vec::new(),
        }
    }

    pub fn checkpoint(&mut self, name: String) {
        self.checkpoints.push((name, Instant::now()));
    }

    pub fn total_duration(&self) -> Duration {
        Instant::now().duration_since(self.start_time)
    }

    pub fn phase_durations(&self) -> Vec<(String, Duration)> {
        let mut durations = Vec::new();
        let mut last_time = self.start_time;

        for (name, time) in &self.checkpoints {
            durations.push((name.clone(), time.duration_since(last_time)));
            last_time = *time;
        }

        durations
    }

    pub fn slowest_phase(&self) -> Option<(String, Duration)> {
        self.phase_durations().into_iter()
            .max_by_key(|(_, duration)| *duration)
    }
}

impl Default for PerformanceBenchmark {
    fn default() -> Self {
        Self::new()
    }
}