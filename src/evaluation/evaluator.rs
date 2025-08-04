use crate::evaluation::{EvaluationError, EvaluationResult};
use crate::parsing::BooleanExpr;
use std::collections::HashMap;

/// Core expression evaluator that handles variable substitution and recursive evaluation
pub struct Evaluator {
    max_recursion_depth: usize,
}

impl Default for Evaluator {
    fn default() -> Self {
        Self {
            max_recursion_depth: 1000,
        }
    }
}

impl Evaluator {
    /// Create a new evaluator with custom recursion limit
    pub fn new(max_recursion_depth: usize) -> Self {
        Self {
            max_recursion_depth,
        }
    }

    /// Evaluate an expression with a variable assignment map
    pub fn evaluate_with_assignments(
        &self,
        expr: &BooleanExpr,
        assignments: &HashMap<String, bool>,
    ) -> EvaluationResult<bool> {
        self.evaluate_recursive(expr, assignments, 0)
    }

    /// Evaluate an expression with ordered variable assignments
    pub fn evaluate_with_ordered_assignments(
        &self,
        expr: &BooleanExpr,
        variables: &[String],
        values: &[bool],
    ) -> EvaluationResult<bool> {
        if variables.len() != values.len() {
            return Err(EvaluationError::inconsistent_variable_set(
                variables.to_vec(),
                (0..values.len()).map(|i| format!("value_{}", i)).collect(),
                "Variable count doesn't match value count".to_string(),
            ));
        }

        let assignments: HashMap<String, bool> = variables
            .iter()
            .zip(values.iter())
            .map(|(var, &val)| (var.clone(), val))
            .collect();

        self.evaluate_with_assignments(expr, &assignments)
    }

    /// Recursively evaluate the expression
    fn evaluate_recursive(
        &self,
        expr: &BooleanExpr,
        assignments: &HashMap<String, bool>,
        depth: usize,
    ) -> EvaluationResult<bool> {
        if depth > self.max_recursion_depth {
            return Err(EvaluationError::evaluation_stack_overflow(
                self.max_recursion_depth,
                format!("Expression evaluation at depth {}", depth),
            ));
        }

        match expr {
            BooleanExpr::Variable(name) => {
                match assignments.get(name) {
                    Some(&value) => Ok(value),
                    None => {
                        let available_vars: Vec<String> = assignments.keys().cloned().collect();
                        Err(EvaluationError::undefined_variable(
                            name.clone(),
                            available_vars,
                            format!("Variable '{}' at evaluation depth {}", name, depth),
                        ))
                    }
                }
            }
            BooleanExpr::Constant(value) => Ok(*value),
            BooleanExpr::Not(inner) => {
                let inner_result = self.evaluate_recursive(inner, assignments, depth + 1)?;
                Ok(!inner_result)
            }
            BooleanExpr::And(left, right) => {
                // Short-circuit evaluation: if left is false, don't evaluate right
                let left_result = self.evaluate_recursive(left, assignments, depth + 1)?;
                if !left_result {
                    return Ok(false);
                }
                let right_result = self.evaluate_recursive(right, assignments, depth + 1)?;
                Ok(right_result)
            }
            BooleanExpr::Or(left, right) => {
                // Short-circuit evaluation: if left is true, don't evaluate right
                let left_result = self.evaluate_recursive(left, assignments, depth + 1)?;
                if left_result {
                    return Ok(true);
                }
                let right_result = self.evaluate_recursive(right, assignments, depth + 1)?;
                Ok(right_result)
            }
        }
    }
}

/// Batch evaluator for efficiently evaluating expressions against multiple variable assignments
pub struct BatchEvaluator {
    evaluator: Evaluator,
}

impl Default for BatchEvaluator {
    fn default() -> Self {
        Self {
            evaluator: Evaluator::default(),
        }
    }
}

impl BatchEvaluator {
    pub fn new(max_recursion_depth: usize) -> Self {
        Self {
            evaluator: Evaluator::new(max_recursion_depth),
        }
    }

    /// Evaluate an expression against multiple sets of variable assignments
    pub fn evaluate_batch(
        &self,
        expr: &BooleanExpr,
        variable_names: &[String],
        assignment_sets: &[Vec<bool>],
    ) -> EvaluationResult<Vec<bool>> {
        let mut results = Vec::with_capacity(assignment_sets.len());

        for (index, assignments) in assignment_sets.iter().enumerate() {
            let result = self.evaluator.evaluate_with_ordered_assignments(
                expr,
                variable_names,
                assignments,
            ).map_err(|mut err| {
                // Add batch context to error
                let batch_context = format!("Batch evaluation set {} of {}: {:?}", 
                                           index + 1, assignment_sets.len(), assignments);
                err.context = format!("{}\n{}", err.context, batch_context);
                err
            })?;
            
            results.push(result);
        }

        Ok(results)
    }

    /// Generate all possible truth value combinations for given variables
    pub fn generate_all_combinations(&self, variable_count: usize) -> Vec<Vec<bool>> {
        let total_combinations = 1 << variable_count;
        let mut combinations = Vec::with_capacity(total_combinations);

        for i in 0..total_combinations {
            let mut combination = Vec::with_capacity(variable_count);
            for j in 0..variable_count {
                combination.push((i >> j) & 1 == 1);
            }
            combinations.push(combination);
        }

        combinations
    }

    /// Evaluate an expression against all possible variable combinations
    pub fn evaluate_exhaustive(
        &self,
        expr: &BooleanExpr,
        variables: &[String],
    ) -> EvaluationResult<Vec<(Vec<bool>, bool)>> {
        let combinations = self.generate_all_combinations(variables.len());
        let results = self.evaluate_batch(expr, variables, &combinations)?;
        
        Ok(combinations.into_iter().zip(results).collect())
    }
}

/// Utility functions for common evaluation patterns
pub mod utils {
    use super::*;

    /// Quick evaluation for simple expressions with a few variables
    pub fn quick_eval(
        expr: &BooleanExpr,
        assignments: &[(&str, bool)],
    ) -> EvaluationResult<bool> {
        let assignment_map: HashMap<String, bool> = assignments
            .iter()
            .map(|(name, value)| (name.to_string(), *value))
            .collect();

        let evaluator = Evaluator::default();
        evaluator.evaluate_with_assignments(expr, &assignment_map)
    }

    /// Evaluate expression with all variables set to the same value
    pub fn eval_all_same(expr: &BooleanExpr, value: bool) -> EvaluationResult<bool> {
        use crate::evaluation::variable_extraction::extract_variables;
        
        let variables = extract_variables(expr);
        let assignments: HashMap<String, bool> = variables
            .into_iter()
            .map(|var| (var, value))
            .collect();

        let evaluator = Evaluator::default();
        evaluator.evaluate_with_assignments(expr, &assignments)
    }

    /// Check if an expression is a tautology (always true)
    pub fn is_tautology(expr: &BooleanExpr) -> EvaluationResult<bool> {
        use crate::evaluation::variable_extraction::extract_variables;
        
        let variables = extract_variables(expr);
        let batch_evaluator = BatchEvaluator::default();
        let results = batch_evaluator.evaluate_exhaustive(expr, &variables)?;
        
        Ok(results.iter().all(|(_, output)| *output))
    }

    /// Check if an expression is a contradiction (always false)
    pub fn is_contradiction(expr: &BooleanExpr) -> EvaluationResult<bool> {
        use crate::evaluation::variable_extraction::extract_variables;
        
        let variables = extract_variables(expr);
        let batch_evaluator = BatchEvaluator::default();
        let results = batch_evaluator.evaluate_exhaustive(expr, &variables)?;
        
        Ok(results.iter().all(|(_, output)| !*output))
    }

    /// Check if an expression is satisfiable (has at least one true result)
    pub fn is_satisfiable(expr: &BooleanExpr) -> EvaluationResult<bool> {
        use crate::evaluation::variable_extraction::extract_variables;
        
        let variables = extract_variables(expr);
        let batch_evaluator = BatchEvaluator::default();
        let results = batch_evaluator.evaluate_exhaustive(expr, &variables)?;
        
        Ok(results.iter().any(|(_, output)| *output))
    }
}

