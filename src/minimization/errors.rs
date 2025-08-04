use std::fmt;

use crate::evaluation::EvaluationError;

#[derive(Debug, Clone, PartialEq)]
pub struct MinimizationError {
    pub kind: MinimizationErrorKind,
    pub context: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MinimizationErrorKind {
    OptimizationTimeout {
        max_duration_ms: u64,
        algorithm: String,
    },
    TooManyVariables {
        variable_count: usize,
        max_supported: usize,
        algorithm: String,
    },
    InvalidCanonicalForm {
        expected_form: String,
        found_form: String,
        reason: String,
    },
    MinimizationFailed {
        algorithm: String,
        reason: String,
        intermediate_steps: Vec<String>,
    },
    IncompatibleTruthTable {
        expected_variables: Vec<String>,
        found_variables: Vec<String>,
        variable_count_mismatch: bool,
    },
    EmptyExpression {
        operation: String,
    },
    UnsupportedOperation {
        operation: String,
        expression_type: String,
        supported_types: Vec<String>,
    },
    CyclicDependency {
        variables: Vec<String>,
        dependency_chain: Vec<String>,
    },
    MemoryExhaustion {
        operation: String,
        memory_limit_mb: usize,
        estimated_requirement_mb: usize,
    },
}

impl MinimizationError {
    pub fn new(kind: MinimizationErrorKind, context: String) -> Self {
        Self { kind, context }
    }

    pub fn optimization_timeout(
        max_duration_ms: u64,
        algorithm: String,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::OptimizationTimeout {
                max_duration_ms,
                algorithm,
            },
            context,
        )
    }

    pub fn too_many_variables(
        variable_count: usize,
        max_supported: usize,
        algorithm: String,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::TooManyVariables {
                variable_count,
                max_supported,
                algorithm,
            },
            context,
        )
    }

    pub fn invalid_canonical_form(
        expected_form: String,
        found_form: String,
        reason: String,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::InvalidCanonicalForm {
                expected_form,
                found_form,
                reason,
            },
            context,
        )
    }

    pub fn minimization_failed(
        algorithm: String,
        reason: String,
        intermediate_steps: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::MinimizationFailed {
                algorithm,
                reason,
                intermediate_steps,
            },
            context,
        )
    }

    pub fn incompatible_truth_table(
        expected_variables: Vec<String>,
        found_variables: Vec<String>,
        context: String,
    ) -> Self {
        let variable_count_mismatch = expected_variables.len() != found_variables.len();
        Self::new(
            MinimizationErrorKind::IncompatibleTruthTable {
                expected_variables,
                found_variables,
                variable_count_mismatch,
            },
            context,
        )
    }

    pub fn empty_expression(operation: String, context: String) -> Self {
        Self::new(
            MinimizationErrorKind::EmptyExpression { operation },
            context,
        )
    }

    pub fn inconsistent_variable_set(
        expected: Vec<String>,
        found: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::IncompatibleTruthTable {
                expected_variables: expected,
                found_variables: found,
                variable_count_mismatch: true,
            },
            context,
        )
    }

    pub fn unsupported_operation(
        operation: String,
        expression_type: String,
        supported_types: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::UnsupportedOperation {
                operation,
                expression_type,
                supported_types,
            },
            context,
        )
    }

    pub fn cyclic_dependency(
        variables: Vec<String>,
        dependency_chain: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::CyclicDependency {
                variables,
                dependency_chain,
            },
            context,
        )
    }

    pub fn memory_exhaustion(
        operation: String,
        memory_limit_mb: usize,
        estimated_requirement_mb: usize,
        context: String,
    ) -> Self {
        Self::new(
            MinimizationErrorKind::MemoryExhaustion {
                operation,
                memory_limit_mb,
                estimated_requirement_mb,
            },
            context,
        )
    }
}

impl fmt::Display for MinimizationErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MinimizationErrorKind::OptimizationTimeout { max_duration_ms, algorithm } => {
                write!(f, "Algorithm '{}' exceeded timeout limit of {}ms", algorithm, max_duration_ms)
            }
            MinimizationErrorKind::TooManyVariables { variable_count, max_supported, algorithm } => {
                write!(f, "Algorithm '{}' cannot handle {} variables (maximum: {})", 
                       algorithm, variable_count, max_supported)
            }
            MinimizationErrorKind::InvalidCanonicalForm { expected_form, found_form, reason } => {
                write!(f, "Expected {} form but found {} form: {}", 
                       expected_form, found_form, reason)
            }
            MinimizationErrorKind::MinimizationFailed { algorithm, reason, .. } => {
                write!(f, "Algorithm '{}' failed to minimize expression: {}", algorithm, reason)
            }
            MinimizationErrorKind::IncompatibleTruthTable { expected_variables, found_variables, variable_count_mismatch } => {
                if *variable_count_mismatch {
                    write!(f, "Truth table variable count mismatch: expected {} variables, found {}", 
                           expected_variables.len(), found_variables.len())
                } else {
                    write!(f, "Truth table variable set mismatch: expected [{}], found [{}]", 
                           expected_variables.join(", "), found_variables.join(", "))
                }
            }
            MinimizationErrorKind::EmptyExpression { operation } => {
                write!(f, "Cannot perform '{}' operation on empty expression", operation)
            }
            MinimizationErrorKind::UnsupportedOperation { operation, expression_type, supported_types } => {
                write!(f, "Operation '{}' not supported for {} expressions (supported: {})", 
                       operation, expression_type, supported_types.join(", "))
            }
            MinimizationErrorKind::CyclicDependency { variables, dependency_chain } => {
                write!(f, "Cyclic dependency detected in variables [{}]: {}", 
                       variables.join(", "), dependency_chain.join(" -> "))
            }
            MinimizationErrorKind::MemoryExhaustion { operation, memory_limit_mb, estimated_requirement_mb } => {
                write!(f, "Operation '{}' requires ~{}MB but limit is {}MB", 
                       operation, estimated_requirement_mb, memory_limit_mb)
            }
        }
    }
}

impl fmt::Display for MinimizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Minimization error: {}", self.kind)?;
        if !self.context.is_empty() {
            writeln!(f, "Context: {}", self.context)?;
        }

        match &self.kind {
            MinimizationErrorKind::OptimizationTimeout { algorithm, .. } => {
                writeln!(f, "Help: Try using a different algorithm or increase the timeout limit")?;
                if algorithm.contains("Quine") {
                    writeln!(f, "      Consider using Karnaugh maps for expressions with ≤4 variables")?;
                }
            }
            MinimizationErrorKind::TooManyVariables { variable_count, max_supported, algorithm } => {
                writeln!(f, "Help: Reduce expression complexity or use a different algorithm")?;
                if algorithm.contains("Karnaugh") && *variable_count > 4 {
                    writeln!(f, "      Try Quine-McCluskey algorithm for expressions with >4 variables")?;
                }
                if *variable_count > 10 {
                    writeln!(f, "      Consider breaking the expression into smaller sub-expressions")?;
                }
            }
            MinimizationErrorKind::InvalidCanonicalForm { expected_form, .. } => {
                writeln!(f, "Help: Convert expression to {} form before minimization", expected_form)?;
                writeln!(f, "      Use canonical form conversion utilities")?;
            }
            MinimizationErrorKind::MinimizationFailed { intermediate_steps, .. } => {
                if !intermediate_steps.is_empty() {
                    writeln!(f, "Intermediate steps completed:")?;
                    for (i, step) in intermediate_steps.iter().enumerate() {
                        writeln!(f, "  {}. {}", i + 1, step)?;
                    }
                }
                writeln!(f, "Help: Try a different minimization algorithm or check expression validity")?;
            }
            MinimizationErrorKind::IncompatibleTruthTable { .. } => {
                writeln!(f, "Help: Ensure truth table variables match expression variables exactly")?;
                writeln!(f, "      Regenerate truth table from expression if needed")?;
            }
            MinimizationErrorKind::EmptyExpression { .. } => {
                writeln!(f, "Help: Provide a valid Boolean expression before attempting minimization")?;
            }
            MinimizationErrorKind::UnsupportedOperation { supported_types, .. } => {
                writeln!(f, "Help: Convert expression to one of: {}", supported_types.join(", "))?;
            }
            MinimizationErrorKind::CyclicDependency { dependency_chain, .. } => {
                writeln!(f, "Help: Break the dependency cycle by removing or reordering variables")?;
                writeln!(f, "      Cycle: {}", dependency_chain.join(" -> "))?;
            }
            MinimizationErrorKind::MemoryExhaustion { estimated_requirement_mb, .. } => {
                writeln!(f, "Help: Increase memory limit to at least {}MB", estimated_requirement_mb)?;
                writeln!(f, "      Or simplify the expression to reduce memory requirements")?;
            }
        }

        Ok(())
    }
}

impl From<EvaluationError> for MinimizationError {
    fn from(err: EvaluationError) -> Self {
        MinimizationError::new(
            MinimizationErrorKind::UnsupportedOperation {
                operation: "truth_table_conversion".to_string(),
                expression_type: "evaluation_error".to_string(),
                supported_types: vec!["valid_boolean_expression".to_string()],
            },
            format!("Evaluation error: {}", err),
        )
    }
}

impl std::error::Error for MinimizationError {}

pub type MinimizationResult<T> = Result<T, MinimizationError>;


pub mod helpers {
    use super::*;

    /// Timeout error with standard context
    pub fn timeout_error(algorithm: &str, duration_ms: u64) -> MinimizationError {
        MinimizationError::optimization_timeout(
            duration_ms,
            algorithm.to_string(),
            format!("Algorithm '{}' execution exceeded time limit", algorithm),
        )
    }

    /// Variable limit error with algorithm-specific context
    pub fn variable_limit_error(
        algorithm: &str,
        actual_count: usize,
        limit: usize,
    ) -> MinimizationError {
        MinimizationError::too_many_variables(
            actual_count,
            limit,
            algorithm.to_string(),
            format!("Expression has {} variables but {} supports maximum {}", 
                   actual_count, algorithm, limit),
        )
    }

    /// Canonical form error with conversion suggestion
    pub fn canonical_form_error(
        expected: &str,
        found: &str,
        expression_detail: &str,
    ) -> MinimizationError {
        MinimizationError::invalid_canonical_form(
            expected.to_string(),
            found.to_string(),
            format!("Expression analysis: {}", expression_detail),
            "Canonical form validation during minimization setup".to_string(),
        )
    }

    /// Memory exhaustion error with size estimation
    pub fn memory_limit_error(
        operation: &str,
        variables: usize,
        memory_limit_mb: usize,
    ) -> MinimizationError {
        // Rough estimation: 2^n truth table entries, each requiring some memory
        let estimated_mb = (1 << variables.min(20)) / (1024 * 1024 / 8); // Conservative estimate
        
        MinimizationError::memory_exhaustion(
            operation.to_string(),
            memory_limit_mb,
            estimated_mb,
            format!("Operation on {}-variable expression", variables),
        )
    }
}

