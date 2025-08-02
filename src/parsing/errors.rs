use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub position: usize,
    pub input: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseErrorKind {
    UnexpectedToken {
        found: String,
        expected: Vec<String>,
    },
    UnexpectedEndOfInput {
        expected: Vec<String>,
    },
    InvalidCharacter {
        character: char,
    },
    MismatchedParentheses {
        opening_position: Option<usize>,
    },
    EmptyExpression,
    InvalidVariableName {
        name: String,
        reason: String,
    },
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseErrorKind::UnexpectedToken { found, expected } => {
                write!(f, "Unexpected token '{}', expected: {}", found, expected.join(", "))
            }
            ParseErrorKind::UnexpectedEndOfInput { expected } => {
                write!(f, "Unexpected end of input, expected: {}", expected.join(", "))
            }
            ParseErrorKind::InvalidCharacter { character } => {
                write!(f, "Invalid character '{}'", character)
            }
            ParseErrorKind::MismatchedParentheses { opening_position: _ } => {
                write!(f, "Mismatched parentheses")
            }
            ParseErrorKind::EmptyExpression => {
                write!(f, "Empty expression")
            }
            ParseErrorKind::InvalidVariableName { name, reason } => {
                write!(f, "Invalid variable name '{}': {}", name, reason)
            }
        }
    }
}

impl ParseError {
    pub fn new(kind: ParseErrorKind, position: usize, input: String) -> Self {
        Self {
            kind,
            position,
            input,
        }
    }

    pub fn unexpected_token(
        found: String,
        expected: Vec<String>,
        position: usize,
        input: String,
    ) -> Self {
        Self::new(
            ParseErrorKind::UnexpectedToken { found, expected },
            position,
            input,
        )
    }

    pub fn unexpected_end_of_input(expected: Vec<String>, input: String) -> Self {
        Self::new(
            ParseErrorKind::UnexpectedEndOfInput { expected },
            input.len(),
            input,
        )
    }

    pub fn invalid_character(character: char, position: usize, input: String) -> Self {
        Self::new(
            ParseErrorKind::InvalidCharacter { character },
            position,
            input,
        )
    }

    pub fn mismatched_parentheses(
        opening_position: Option<usize>,
        position: usize,
        input: String,
    ) -> Self {
        Self::new(
            ParseErrorKind::MismatchedParentheses { opening_position },
            position,
            input,
        )
    }

    pub fn empty_expression(input: String) -> Self {
        Self::new(ParseErrorKind::EmptyExpression, 0, input)
    }

    pub fn invalid_variable_name(
        name: String,
        reason: String,
        position: usize,
        input: String,
    ) -> Self {
        Self::new(
            ParseErrorKind::InvalidVariableName { name, reason },
            position,
            input,
        )
    }

    fn position_indicator(&self) -> String {
        let mut indicator = String::new();
        for _ in 0..self.position {
            indicator.push(' ');
        }
        indicator.push('^');
        indicator
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Parse error at position {}: {}", self.position, self.kind)?;
        writeln!(f, "Input: {}", self.input)?;
        writeln!(f, "       {}", self.position_indicator())?;
        
        match &self.kind {
            ParseErrorKind::UnexpectedToken { found, expected } => {
                if expected.len() == 1 {
                    writeln!(f, "Help: Try replacing '{}' with '{}'", found, expected[0])
                } else {
                    writeln!(f, "Help: Expected one of: {}", expected.join(", "))
                }
            }
            ParseErrorKind::UnexpectedEndOfInput { expected } => {
                writeln!(f, "Help: Add one of: {}", expected.join(", "))
            }
            ParseErrorKind::InvalidCharacter { character } => {
                writeln!(f, "Help: '{}' is not allowed in Boolean expressions", character)
            }
            ParseErrorKind::MismatchedParentheses { opening_position } => {
                if let Some(pos) = opening_position {
                    writeln!(f, "Help: This ')' doesn't match the '(' at position {}", pos)
                } else {
                    writeln!(f, "Help: This ')' has no matching '('")
                }
            }
            ParseErrorKind::EmptyExpression => {
                writeln!(f, "Help: Enter a Boolean expression like 'A & B' or '!A | B'")
            }
            ParseErrorKind::InvalidVariableName { name, reason } => {
                writeln!(f, "Help: Variable '{}' is invalid: {}", name, reason)
            }
        }
    }
}

impl std::error::Error for ParseError {}

pub type ParseResult<T> = Result<T, ParseError>;