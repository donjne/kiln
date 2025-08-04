use crate::parsing::BooleanExpr;
use std::collections::HashSet;

/// Extracts all unique variable names from a Boolean expression
/// Variables are returned in sorted order for consistent truth table generation
pub fn extract_variables(expr: &BooleanExpr) -> Vec<String> {
    let mut variables = HashSet::new();
    extract_variables_recursive(expr, &mut variables);
    let mut result: Vec<String> = variables.into_iter().collect();
    result.sort(); // For consistent ordering
    result
}

/// Recursively traverses the AST to collect variable names
fn extract_variables_recursive(expr: &BooleanExpr, variables: &mut HashSet<String>) {
    match expr {
        BooleanExpr::Variable(name) => {
            variables.insert(name.clone());
        }
        BooleanExpr::And(left, right) | BooleanExpr::Or(left, right) => {
            extract_variables_recursive(left, variables);
            extract_variables_recursive(right, variables);
        }
        BooleanExpr::Not(inner) => {
            extract_variables_recursive(inner, variables);
        }
        BooleanExpr::Constant(_) => {
            // Constants don't contribute variables
        }
    }
}

/// Validates that all variables in an expression are present in the provided variable list
pub fn validate_variable_completeness(
    expr: &BooleanExpr,
    provided_variables: &[String],
) -> Result<(), Vec<String>> {
    let expr_variables = extract_variables(expr);
    let provided_set: HashSet<&String> = provided_variables.iter().collect();
    
    let missing_variables: Vec<String> = expr_variables
        .into_iter()
        .filter(|var| !provided_set.contains(var))
        .collect();
    
    if missing_variables.is_empty() {
        Ok(())
    } else {
        Err(missing_variables)
    }
}

/// Counts the total number of unique variables in an expression
pub fn count_variables(expr: &BooleanExpr) -> usize {
    extract_variables(expr).len()
}

/// Checks if an expression contains a specific variable
pub fn contains_variable(expr: &BooleanExpr, target_variable: &str) -> bool {
    contains_variable_recursive(expr, target_variable)
}

fn contains_variable_recursive(expr: &BooleanExpr, target_variable: &str) -> bool {
    match expr {
        BooleanExpr::Variable(name) => name == target_variable,
        BooleanExpr::And(left, right) | BooleanExpr::Or(left, right) => {
            contains_variable_recursive(left, target_variable) ||
            contains_variable_recursive(right, target_variable)
        }
        BooleanExpr::Not(inner) => contains_variable_recursive(inner, target_variable),
        BooleanExpr::Constant(_) => false,
    }
}

/// Returns variables in the order they appear in the expression (left-to-right traversal)
/// Useful for maintaining user's intended variable ordering
pub fn extract_variables_in_order(expr: &BooleanExpr) -> Vec<String> {
    let mut variables = Vec::new();
    let mut seen = HashSet::new();
    extract_variables_in_order_recursive(expr, &mut variables, &mut seen);
    variables
}

fn extract_variables_in_order_recursive(
    expr: &BooleanExpr,
    variables: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    match expr {
        BooleanExpr::Variable(name) => {
            if !seen.contains(name) {
                variables.push(name.clone());
                seen.insert(name.clone());
            }
        }
        BooleanExpr::And(left, right) | BooleanExpr::Or(left, right) => {
            extract_variables_in_order_recursive(left, variables, seen);
            extract_variables_in_order_recursive(right, variables, seen);
        }
        BooleanExpr::Not(inner) => {
            extract_variables_in_order_recursive(inner, variables, seen);
        }
        BooleanExpr::Constant(_) => {}
    }
}

