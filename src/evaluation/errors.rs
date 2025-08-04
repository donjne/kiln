use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct EvaluationError {
    pub kind: EvaluationErrorKind,
    pub context: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EvaluationErrorKind {
    UndefinedVariable {
        variable: String,
        available_variables: Vec<String>,
    },
    EvaluationStackOverflow {
        max_depth: usize,
    },
    InconsistentVariableSet {
        expected: Vec<String>,
        provided: Vec<String>,
    },
    InvalidTruthTableSize {
        expected_rows: usize,
        actual_rows: usize,
        variable_count: usize,
    },
}

impl EvaluationError {
    pub fn new(kind: EvaluationErrorKind, context: String) -> Self {
        Self { kind, context }
    }

    pub fn undefined_variable(
        variable: String,
        available_variables: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            EvaluationErrorKind::UndefinedVariable {
                variable,
                available_variables,
            },
            context,
        )
    }

    pub fn evaluation_stack_overflow(max_depth: usize, context: String) -> Self {
        Self::new(
            EvaluationErrorKind::EvaluationStackOverflow { max_depth },
            context,
        )
    }

    pub fn inconsistent_variable_set(
        expected: Vec<String>,
        provided: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            EvaluationErrorKind::InconsistentVariableSet { expected, provided },
            context,
        )
    }

    pub fn invalid_truth_table_size(
        expected_rows: usize,
        actual_rows: usize,
        variable_count: usize,
        context: String,
    ) -> Self {
        Self::new(
            EvaluationErrorKind::InvalidTruthTableSize {
                expected_rows,
                actual_rows,
                variable_count,
            },
            context,
        )
    }
}

impl fmt::Display for EvaluationErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvaluationErrorKind::UndefinedVariable { variable, available_variables } => {
                write!(f, "Undefined variable '{}'. Available variables: [{}]", 
                       variable, available_variables.join(", "))
            }
            EvaluationErrorKind::EvaluationStackOverflow { max_depth } => {
                write!(f, "Expression too deeply nested (max depth: {}). This could cause a stack overflow.", max_depth)
            }
            EvaluationErrorKind::InconsistentVariableSet { expected, provided } => {
                write!(f, "Variable set mismatch. Expected: [{}], Provided: [{}]", 
                       expected.join(", "), provided.join(", "))
            }
            EvaluationErrorKind::InvalidTruthTableSize { expected_rows, actual_rows, variable_count } => {
                write!(f, "Truth table size mismatch. Expected {} rows for {} variables, got {} rows", 
                       expected_rows, variable_count, actual_rows)
            }
        }
    }
}

impl fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Evaluation error: {}", self.kind)?;
        if !self.context.is_empty() {
            writeln!(f, "Context: {}", self.context)?;
        }
        
        match &self.kind {
            EvaluationErrorKind::UndefinedVariable { variable, available_variables } => {
                if available_variables.is_empty() {
                    writeln!(f, "Help: No variables are currently defined")
                } else {
                    writeln!(f, "Help: Did you mean one of: {}?", available_variables.join(", "))
                }
            }
            EvaluationErrorKind::EvaluationStackOverflow { .. } => {
                writeln!(f, "Help: Simplify your expression or reduce nesting depth")
            }
            EvaluationErrorKind::InconsistentVariableSet { .. } => {
                writeln!(f, "Help: Ensure all variables in the expression have assigned values")
            }
            EvaluationErrorKind::InvalidTruthTableSize { .. } => {
                writeln!(f, "Help: This is likely an internal error - please report this bug")
            }
        }
    }
}


impl std::error::Error for EvaluationError {}

pub type EvaluationResult<T> = Result<T, EvaluationError>;