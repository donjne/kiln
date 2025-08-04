use crate::parsing::BooleanExpr;
use crate::evaluation::TruthTable;
use crate::minimization::{MinimizationError, MinimizationResult, helpers};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum CanonicalForm {
    SumOfProducts,
    ProductOfSums,
}

impl std::fmt::Display for CanonicalForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CanonicalForm::SumOfProducts => write!(f, "Sum of Products (SOP)"),
            CanonicalForm::ProductOfSums => write!(f, "Product of Sums (POS)"),
        }
    }
}

/// Represents a single term in canonical form
#[derive(Debug, Clone, PartialEq)]
pub struct CanonicalTerm {
    pub variables: Vec<String>,
    pub values: Vec<bool>, // true = positive literal, false = negative literal
}

impl CanonicalTerm {
    pub fn new(variables: Vec<String>, values: Vec<bool>) -> MinimizationResult<Self> {
        if variables.len() != values.len() {
            return Err(MinimizationError::inconsistent_variable_set(
                variables.clone(),
                (0..values.len()).map(|i| format!("value_{}", i)).collect(),
                "Creating canonical term with mismatched variable and value counts".to_string(),
            ));
        }

        Ok(Self { variables, values })
    }

    /// Convert this term to a BooleanExpr
    pub fn to_boolean_expr(&self) -> BooleanExpr {
        if self.variables.is_empty() {
            return BooleanExpr::Constant(true);
        }

        let mut expr = self.create_literal(0);
        for i in 1..self.variables.len() {
            let literal = self.create_literal(i);
            expr = BooleanExpr::and(expr, literal);
        }
        expr
    }

    /// Convert this term to a BooleanExpr for POS form (creates OR of literals)
    pub fn to_boolean_expr_pos(&self) -> BooleanExpr {
        if self.variables.is_empty() {
            return BooleanExpr::Constant(false);
        }

        let mut expr = self.create_literal(0);
        for i in 1..self.variables.len() {
            let literal = self.create_literal(i);
            expr = BooleanExpr::or(expr, literal);
        }
        expr
    }

    fn create_literal(&self, index: usize) -> BooleanExpr {
        let var = BooleanExpr::Variable(self.variables[index].clone());
        if self.values[index] {
            var
        } else {
            BooleanExpr::not(var)
        }
    }

    /// Check if this term covers a specific input combination
    pub fn covers(&self, inputs: &[bool]) -> bool {
        if inputs.len() != self.values.len() {
            return false;
        }
        
        self.values.iter().zip(inputs.iter()).all(|(&term_val, &input_val)| {
            term_val == input_val
        })
    }

    /// Convert input combination to canonical term
    pub fn from_inputs(variables: &[String], inputs: &[bool]) -> MinimizationResult<Self> {
        if variables.len() != inputs.len() {
            return Err(MinimizationError::inconsistent_variable_set(
                variables.to_vec(),
                (0..inputs.len()).map(|i| format!("input_{}", i)).collect(),
                "Creating term from inputs with mismatched lengths".to_string(),
            ));
        }

        Ok(Self {
            variables: variables.to_vec(),
            values: inputs.to_vec(),
        })
    }

    /// Get the binary representation of this term
    pub fn to_binary_string(&self) -> String {
        self.values.iter().map(|&b| if b { '1' } else { '0' }).collect()
    }

    /// Get the term as a string with variable names
    pub fn to_string_with_variables(&self) -> String {
        if self.variables.is_empty() {
            return "1".to_string();
        }

        let literals: Vec<String> = self.variables.iter()
            .zip(self.values.iter())
            .map(|(var, &val)| {
                if val {
                    var.clone()
                } else {
                    format!("!{}", var)
                }
            })
            .collect();

        literals.join(" & ")
    }
}

/// Represents an expression in canonical form
#[derive(Debug, Clone)]
pub struct CanonicalExpression {
    pub form: CanonicalForm,
    pub terms: Vec<CanonicalTerm>,
    pub variables: Vec<String>,
}

impl CanonicalExpression {
    pub fn new(form: CanonicalForm, terms: Vec<CanonicalTerm>, variables: Vec<String>) -> Self {
        Self { form, terms, variables }
    }

    /// Convert to BooleanExpr
    pub fn to_boolean_expr(&self) -> MinimizationResult<BooleanExpr> {
        if self.terms.is_empty() {
            return Ok(match self.form {
                CanonicalForm::SumOfProducts => BooleanExpr::Constant(false),
                CanonicalForm::ProductOfSums => BooleanExpr::Constant(true),
            });
        }

        let mut expr = match self.form {
            CanonicalForm::SumOfProducts => self.terms[0].to_boolean_expr(),
            CanonicalForm::ProductOfSums => self.terms[0].to_boolean_expr_pos(),
        };
        
        for term in self.terms.iter().skip(1) {
            let term_expr = match self.form {
                CanonicalForm::SumOfProducts => term.to_boolean_expr(),
                CanonicalForm::ProductOfSums => term.to_boolean_expr_pos(),
            };
            expr = match self.form {
                CanonicalForm::SumOfProducts => BooleanExpr::or(expr, term_expr),
                CanonicalForm::ProductOfSums => BooleanExpr::and(expr, term_expr),
            };
        }

        Ok(expr)
    }

    /// Validate that all terms use the same variables
    pub fn validate(&self) -> MinimizationResult<()> {
        for (index, term) in self.terms.iter().enumerate() {
            if term.variables != self.variables {
                return Err(MinimizationError::inconsistent_variable_set(
                    self.variables.clone(),
                    term.variables.clone(),
                    format!("Term {} has inconsistent variable set", index),
                ));
            }
        }
        Ok(())
    }

    /// Get unique terms (remove duplicates)
    pub fn deduplicate(&mut self) {
        let mut seen = HashSet::new();
        self.terms.retain(|term| {
            let key = term.to_binary_string();
            seen.insert(key)
        });
    }

    /// Count the number of literals in the expression
    pub fn literal_count(&self) -> usize {
        self.terms.iter().map(|term| term.variables.len()).sum()
    }

    /// Count the number of terms
    pub fn term_count(&self) -> usize {
        self.terms.len()
    }
}

impl std::fmt::Display for CanonicalExpression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.terms.is_empty() {
            return write!(f, "{}", match self.form {
                CanonicalForm::SumOfProducts => "0",
                CanonicalForm::ProductOfSums => "1",
            });
        }

        let connector = match self.form {
            CanonicalForm::SumOfProducts => " + ",
            CanonicalForm::ProductOfSums => " · ",
        };

        let term_strings: Vec<String> = self.terms.iter()
            .map(|term| {
                if self.form == CanonicalForm::ProductOfSums {
                    format!("({})", term.to_string_with_variables().replace(" & ", " + "))
                } else {
                    term.to_string_with_variables()
                }
            })
            .collect();

        write!(f, "{}", term_strings.join(connector))
    }
}

/// Converter for expressions to canonical forms
pub struct CanonicalConverter {
    max_variables: usize,
}

impl Default for CanonicalConverter {
    fn default() -> Self {
        Self {
            max_variables: 16, // Reasonable limit for memory usage
        }
    }
}

impl CanonicalConverter {
    pub fn new(max_variables: usize) -> Self {
        Self { max_variables }
    }

    /// Convert expression to Sum of Products form
    pub fn to_sum_of_products(&self, expr: &BooleanExpr) -> MinimizationResult<CanonicalExpression> {
        let truth_table = TruthTable::from_expression(expr)?;
        self.truth_table_to_sop(&truth_table)
    }

    /// Convert expression to Product of Sums form
    pub fn to_product_of_sums(&self, expr: &BooleanExpr) -> MinimizationResult<CanonicalExpression> {
        let truth_table = TruthTable::from_expression(expr)?;
        self.truth_table_to_pos(&truth_table)
    }

    /// Convert truth table to SOP form using minterms
    pub fn truth_table_to_sop(&self, truth_table: &TruthTable) -> MinimizationResult<CanonicalExpression> {
        if truth_table.variable_count() > self.max_variables {
            return Err(helpers::variable_limit_error(
                "Sum-of-Products converter",
                truth_table.variable_count(),
                self.max_variables,
            ));
        }

        let minterms = truth_table.get_minterms();
        let mut terms = Vec::new();

        for minterm in minterms {
            let term = CanonicalTerm::from_inputs(&truth_table.variables, &minterm.inputs)?;
            terms.push(term);
        }

        let mut canonical_expr = CanonicalExpression::new(
            CanonicalForm::SumOfProducts,
            terms,
            truth_table.variables.clone(),
        );
        
        canonical_expr.deduplicate();
        canonical_expr.validate()?;
        
        Ok(canonical_expr)
    }

    /// Convert truth table to POS form using maxterms
    pub fn truth_table_to_pos(&self, truth_table: &TruthTable) -> MinimizationResult<CanonicalExpression> {
        if truth_table.variable_count() > self.max_variables {
            return Err(helpers::variable_limit_error(
                "Product-of-Sums converter",
                truth_table.variable_count(),
                self.max_variables,
            ));
        }

        let maxterms = truth_table.get_maxterms();
        let mut terms = Vec::new();

        for maxterm in maxterms {
            // For POS, each maxterm becomes a sum clause where:
            // - If the variable was 0 in the false row, it appears positive in the clause
            // - If the variable was 1 in the false row, it appears negative in the clause
            // This is because we want the clause to be false only for this specific input combination
            let complemented_inputs: Vec<bool> = maxterm.inputs.iter().map(|&x| !x).collect();
            let term = CanonicalTerm::from_inputs(&truth_table.variables, &complemented_inputs)?;
            terms.push(term);
        }

        let mut canonical_expr = CanonicalExpression::new(
            CanonicalForm::ProductOfSums,
            terms,
            truth_table.variables.clone(),
        );
        
        canonical_expr.deduplicate();
        canonical_expr.validate()?;
        
        Ok(canonical_expr)
    }

    /// Detect the canonical form of an expression
    pub fn detect_canonical_form(&self, expr: &BooleanExpr) -> Option<CanonicalForm> {
        match expr {
            BooleanExpr::Constant(_) => Some(CanonicalForm::SumOfProducts),
            BooleanExpr::Variable(_) => Some(CanonicalForm::SumOfProducts),
            BooleanExpr::Not(inner) => {
                match inner.as_ref() {
                    BooleanExpr::Variable(_) => Some(CanonicalForm::SumOfProducts),
                    _ => None,
                }
            }
            BooleanExpr::And(left, right) => {
                // AND of literals is a product term (part of SOP)
                if self.is_literal(left) && self.is_literal(right) {
                    Some(CanonicalForm::SumOfProducts)
                } else if self.is_or_term(left) && self.is_or_term(right) {
                    Some(CanonicalForm::ProductOfSums)
                } else {
                    None
                }
            }
            BooleanExpr::Or(left, right) => {
                // OR of AND terms is SOP
                if self.is_and_term(left) && self.is_and_term(right) {
                    Some(CanonicalForm::SumOfProducts)
                } else if self.is_literal(left) && self.is_literal(right) {
                    Some(CanonicalForm::SumOfProducts) // OR of literals is also SOP
                } else {
                    None
                }
            }
        }
    }

    fn is_literal(&self, expr: &BooleanExpr) -> bool {
        match expr {
            BooleanExpr::Variable(_) => true,
            BooleanExpr::Not(inner) => {
                matches!(inner.as_ref(), BooleanExpr::Variable(_))
            }
            _ => false,
        }
    }

    fn is_and_term(&self, expr: &BooleanExpr) -> bool {
        match expr {
            BooleanExpr::Variable(_) | BooleanExpr::Not(_) => true,
            BooleanExpr::And(left, right) => self.is_literal(left) && self.is_literal(right),
            _ => false,
        }
    }

    fn is_or_term(&self, expr: &BooleanExpr) -> bool {
        match expr {
            BooleanExpr::Variable(_) | BooleanExpr::Not(_) => true,
            BooleanExpr::Or(left, right) => self.is_literal(left) && self.is_literal(right),
            _ => false,
        }
    }

    /// Convert between canonical forms
    pub fn convert_form(
        &self,
        canonical_expr: &CanonicalExpression,
        target_form: CanonicalForm,
    ) -> MinimizationResult<CanonicalExpression> {
        if canonical_expr.form == target_form {
            return Ok(canonical_expr.clone());
        }

        // Convert via truth table (De Morgan's laws applied systematically)
        let bool_expr = canonical_expr.to_boolean_expr()?;
        match target_form {
            CanonicalForm::SumOfProducts => self.to_sum_of_products(&bool_expr),
            CanonicalForm::ProductOfSums => self.to_product_of_sums(&bool_expr),
        }
    }
}