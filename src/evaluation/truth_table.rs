use crate::evaluation::{EvaluationError, EvaluationResult};
use crate::parsing::BooleanExpr;
use crate::evaluation::variable_extraction::extract_variables;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct TruthRow {
    pub inputs: Vec<bool>,
    pub output: bool,
}

impl TruthRow {
    pub fn new(inputs: Vec<bool>, output: bool) -> Self {
        Self { inputs, output }
    }

    pub fn input_count(&self) -> usize {
        self.inputs.len()
    }

    /// Get the boolean value for a specific variable by index
    pub fn get_input(&self, index: usize) -> Option<bool> {
        self.inputs.get(index).copied()
    }

    /// Create a string representation of inputs (e.g., "101" for [true, false, true])
    pub fn inputs_as_binary_string(&self) -> String {
        self.inputs
            .iter()
            .map(|&b| if b { '1' } else { '0' })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct TruthTable {
    pub variables: Vec<String>,
    pub rows: Vec<TruthRow>,
}

impl TruthTable {
    pub fn new(variables: Vec<String>) -> Self {
        let expected_rows = 1 << variables.len(); // 2^n rows
        Self {
            variables,
            rows: Vec::with_capacity(expected_rows),
        }
    }

    /// Create a truth table from a Boolean expression
    pub fn from_expression(expr: &BooleanExpr) -> EvaluationResult<Self> {
        let variables = extract_variables(expr);
        let mut table = Self::new(variables.clone());
        
        let num_vars = variables.len();
        let total_rows = 1 << num_vars;

        // Generate all possible input combinations
        for i in 0..total_rows {
            let mut inputs = Vec::with_capacity(num_vars);
            
            // Convert row index to binary representation
            for j in 0..num_vars {
                inputs.push((i >> j) & 1 == 1);
            }

            // Evaluate expression for this input combination
            let output = evaluate_expression_with_inputs(expr, &variables, &inputs)?;
            table.rows.push(TruthRow::new(inputs, output));
        }

        table.validate()?;
        Ok(table)
    }

    /// Validate that the truth table is internally consistent
    pub fn validate(&self) -> EvaluationResult<()> {
        let expected_rows = 1 << self.variables.len();
        
        if self.rows.len() != expected_rows {
            return Err(EvaluationError::invalid_truth_table_size(
                expected_rows,
                self.rows.len(),
                self.variables.len(),
                format!("Truth table for variables: [{}]", self.variables.join(", ")),
            ));
        }

        // Validate each row has correct number of inputs
        for (index, row) in self.rows.iter().enumerate() {
            if row.inputs.len() != self.variables.len() {
                return Err(EvaluationError::inconsistent_variable_set(
                    self.variables.clone(),
                    (0..row.inputs.len()).map(|i| format!("input_{}", i)).collect(),
                    format!("Row {} has {} inputs but {} variables expected", 
                           index, row.inputs.len(), self.variables.len()),
                ));
            }
        }

        Ok(())
    }

    /// Get the number of variables in this truth table
    pub fn variable_count(&self) -> usize {
        self.variables.len()
    }

    /// Get the number of rows in this truth table
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Check if two truth tables are logically equivalent
    pub fn is_equivalent_to(&self, other: &TruthTable) -> bool {
        // Must have same variables (order doesn't matter for equivalence)
        let mut our_vars = self.variables.clone();
        let mut their_vars = other.variables.clone();
        our_vars.sort();
        their_vars.sort();
        
        if our_vars != their_vars {
            return false;
        }

        // Must have same number of rows
        if self.rows.len() != other.rows.len() {
            return false;
        }

        // For each row in our table, find corresponding row in their table
        for our_row in &self.rows {
            let corresponding_row = other.find_row_for_inputs(&our_row.inputs);
            match corresponding_row {
                Some(their_row) => {
                    if our_row.output != their_row.output {
                        return false;
                    }
                }
                None => return false,
            }
        }

        true
    }

    /// Find a row with specific input values
    pub fn find_row_for_inputs(&self, inputs: &[bool]) -> Option<&TruthRow> {
        self.rows.iter().find(|row| row.inputs == inputs)
    }

    /// Get all rows where the output is true (minterms)
    pub fn get_minterms(&self) -> Vec<&TruthRow> {
        self.rows.iter().filter(|row| row.output).collect()
    }

    /// Get all rows where the output is false (maxterms)
    pub fn get_maxterms(&self) -> Vec<&TruthRow> {
        self.rows.iter().filter(|row| !row.output).collect()
    }

    /// Count the number of true outputs
    pub fn count_true_outputs(&self) -> usize {
        self.rows.iter().filter(|row| row.output).count()
    }

    /// Count the number of false outputs  
    pub fn count_false_outputs(&self) -> usize {
        self.rows.len() - self.count_true_outputs()
    }
}

/// Helper function to evaluate an expression with specific variable assignments
fn evaluate_expression_with_inputs(
    expr: &BooleanExpr,
    variables: &[String],
    inputs: &[bool],
) -> EvaluationResult<bool> {
    if variables.len() != inputs.len() {
        return Err(EvaluationError::inconsistent_variable_set(
            variables.to_vec(),
            (0..inputs.len()).map(|i| format!("input_{}", i)).collect(),
            "Variable count mismatch during evaluation".to_string(),
        ));
    }

    evaluate_recursive(expr, variables, inputs, 0)
}

fn evaluate_recursive(
    expr: &BooleanExpr,
    variables: &[String],
    inputs: &[bool],
    depth: usize,
) -> EvaluationResult<bool> {
    const MAX_DEPTH: usize = 1000;
    
    if depth > MAX_DEPTH {
        return Err(EvaluationError::evaluation_stack_overflow(
            MAX_DEPTH,
            "Expression evaluation exceeded maximum recursion depth".to_string(),
        ));
    }

    match expr {
        BooleanExpr::Variable(name) => {
            match variables.iter().position(|v| v == name) {
                Some(index) => Ok(inputs[index]),
                None => Err(EvaluationError::undefined_variable(
                    name.clone(),
                    variables.to_vec(),
                    format!("Evaluating variable '{}' at depth {}", name, depth),
                )),
            }
        }
        BooleanExpr::Constant(value) => Ok(*value),
        BooleanExpr::Not(inner) => {
            let inner_result = evaluate_recursive(inner, variables, inputs, depth + 1)?;
            Ok(!inner_result)
        }
        BooleanExpr::And(left, right) => {
            let left_result = evaluate_recursive(left, variables, inputs, depth + 1)?;
            let right_result = evaluate_recursive(right, variables, inputs, depth + 1)?;
            Ok(left_result && right_result)
        }
        BooleanExpr::Or(left, right) => {
            let left_result = evaluate_recursive(left, variables, inputs, depth + 1)?;
            let right_result = evaluate_recursive(right, variables, inputs, depth + 1)?;
            Ok(left_result || right_result)
        }
    }
}

impl fmt::Display for TruthTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.variables.is_empty() {
            return writeln!(f, "Empty truth table");
        }

        // Calculate column widths
        let var_width = self.variables.iter().map(|v| v.len()).max().unwrap_or(1).max(3);
        let total_width = var_width * self.variables.len() + self.variables.len() - 1 + 9; // +9 for " | Output"

        // Print header
        for (i, var) in self.variables.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }
            write!(f, "{:>width$}", var, width = var_width)?;
        }
        writeln!(f, " | Output")?;

        // Print separator
        for _ in 0..total_width {
            write!(f, "-")?;
        }
        writeln!(f)?;

        // Print rows
        for row in &self.rows {
            for (i, &input) in row.inputs.iter().enumerate() {
                if i > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:>width$}", if input { "1" } else { "0" }, width = var_width)?;
            }
            writeln!(f, " |   {}", if row.output { "1" } else { "0" })?;
        }

        Ok(())
    }
}