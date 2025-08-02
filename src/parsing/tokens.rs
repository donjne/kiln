use crate::parsing::errors::{ParseError, ParseResult};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Variable(String),
    And,
    Or,
    Not,
    LeftParen,
    RightParen,
    Constant(bool),
}

impl Token {
    pub fn is_binary_operator(&self) -> bool {
        matches!(self, Token::And | Token::Or)
    }

    pub fn is_unary_operator(&self) -> bool {
        matches!(self, Token::Not)
    }

    pub fn is_operand(&self) -> bool {
        matches!(self, Token::Variable(_) | Token::Constant(_))
    }
}

#[derive(Debug)]
pub struct Tokenizer {
    input: String,
    position: usize,
    current_char: Option<char>,
}

impl Tokenizer {
    pub fn new(input: String) -> Self {
        let tokenizer = Self {
            current_char: input.chars().next(),
            input,
            position: 0,
        };
        tokenizer
    }

    pub fn tokenize(mut self) -> ParseResult<Vec<Token>> {
        let mut tokens = Vec::new();

        while self.current_char.is_some() {
            match self.current_char.unwrap() {
                // Skip whitespace
                ' ' | '\t' | '\n' | '\r' => {
                    self.advance();
                }
                // Parentheses
                '(' => {
                    tokens.push(Token::LeftParen);
                    self.advance();
                }
                ')' => {
                    tokens.push(Token::RightParen);
                    self.advance();
                }
                // Symbolic operators
                '&' => {
                    tokens.push(Token::And);
                    self.advance();
                }
                '|' => {
                    tokens.push(Token::Or);
                    self.advance();
                }
                '!' => {
                    tokens.push(Token::Not);
                    self.advance();
                }
                // Variables, word operators, constants and potential invalid variable names
                ch if ch.is_alphabetic() || ch == '_' || ch.is_ascii_digit() => {
                    let start_pos = self.position;
                    let word = self.read_word()?;
                    let token = self.classify_word(word, start_pos)?;
                    tokens.push(token);
                }
                // Invalid characters
                ch => {
                    return Err(ParseError::invalid_character(
                        ch,
                        self.position,
                        self.input.clone(),
                    ));
                }
            }
        }

        if tokens.is_empty() {
            return Err(ParseError::empty_expression(self.input));
        }

        Ok(tokens)
    }

    fn advance(&mut self) {
        self.position += 1;
        self.current_char = self.input.chars().nth(self.position);
    }

    fn read_word(&mut self) -> ParseResult<String> {
        let start_position = self.position; 
        let mut word = String::new();

        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                word.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        if word.is_empty() {
            return Err(ParseError::invalid_character(
                self.current_char.unwrap_or('\0'),
                self.position,
                self.input.clone(),
            ));
        }
        if let Some(first_char) = word.chars().next() {
            if first_char.is_ascii_digit() {
                return Err(ParseError::invalid_variable_name(
                    word,
                    "variable names cannot start with digits".to_string(),
                    start_position,
                    self.input.clone(),
                ));
            }
        }

        Ok(word)
    }

    fn classify_word(&self, word: String, start_position: usize) -> ParseResult<Token> {
        // Checking for reserved keywords (case-sensitive)
        match word.as_str() {
            "and" | "or" | "not" | "true" | "false" => {
                return Err(ParseError::invalid_variable_name(
                    word.clone(),
                    format!("'{}' is a reserved keyword", word),
                    start_position, 
                    self.input.clone(),
                ));
            }
            _ => {}
        }

        // Now checking for operators and constants (case-insensitive)
        match word.to_uppercase().as_str() {
            "AND" => Ok(Token::And),
            "OR" => Ok(Token::Or),
            "NOT" => Ok(Token::Not),
            "TRUE" => Ok(Token::Constant(true)),
            "FALSE" => Ok(Token::Constant(false)),
            _ => Ok(Token::Variable(word)),
        }
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Variable(name) => write!(f, "{}", name),
            Token::And => write!(f, "&"),
            Token::Or => write!(f, "|"),
            Token::Not => write!(f, "!"),
            Token::LeftParen => write!(f, "("),
            Token::RightParen => write!(f, ")"),
            Token::Constant(true) => write!(f, "true"),
            Token::Constant(false) => write!(f, "false"),
        }
    }
}