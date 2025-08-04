use crate::parsing::{ParseError, ParseResult, Token};

#[derive(Debug, Clone, PartialEq)]
pub enum BooleanExpr {
    Variable(String),
    And(Box<BooleanExpr>, Box<BooleanExpr>),
    Or(Box<BooleanExpr>, Box<BooleanExpr>),
    Not(Box<BooleanExpr>),
    Constant(bool),
}

impl BooleanExpr {
    pub fn var(name: &str) -> Self {
        BooleanExpr::Variable(name.to_string())
    }
    
    pub fn and(left: Self, right: Self) -> Self {
        BooleanExpr::And(Box::new(left), Box::new(right))
    }
    
    pub fn or(left: Self, right: Self) -> Self {
        BooleanExpr::Or(Box::new(left), Box::new(right))
    }
    
    pub fn not(expr: Self) -> Self {
        BooleanExpr::Not(Box::new(expr))
    }
}

impl From<bool> for BooleanExpr {
    fn from(value: bool) -> Self {
        BooleanExpr::Constant(value)
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
    input: String,
}

impl Parser {
    pub fn new(tokens: Vec<Token>, input: String) -> Self {
        Self {
            tokens,
            position: 0,
            input,
        }
    }

    pub fn parse(mut self) -> ParseResult<BooleanExpr> {
        let expr = self.parse_or()?;
        
        if self.position < self.tokens.len() {
            return Err(ParseError::unexpected_token(
                format!("{}", self.current_token().unwrap()),
                vec!["end of input".to_string()],
                self.position,
                self.input,
            ));
        }
        
        Ok(expr)
    }

    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Option<&Token> {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
        self.current_token()
    }

    fn expect_token(&mut self, expected: &[&str]) -> ParseResult<Token> {
        match self.current_token() {
            Some(token) => {
                let token = token.clone();
                self.advance();
                Ok(token)
            }
            None => Err(ParseError::unexpected_end_of_input(
                expected.iter().map(|s| s.to_string()).collect(),
                self.input.clone(),
            )),
        }
    }

    // OR has lowest precedence
    fn parse_or(&mut self) -> ParseResult<BooleanExpr> {
        let mut left = self.parse_and()?;

        while let Some(Token::Or) = self.current_token() {
            self.advance();
            let right = self.parse_and()?;
            left = BooleanExpr::or(left, right);
        }

        Ok(left)
    }

    // AND has middle precedence
    fn parse_and(&mut self) -> ParseResult<BooleanExpr> {
        let mut left = self.parse_not()?;

        while let Some(Token::And) = self.current_token() {
            self.advance();
            let right = self.parse_not()?;
            left = BooleanExpr::and(left, right);
        }

        Ok(left)
    }

    // NOT has highest precedence
    fn parse_not(&mut self) -> ParseResult<BooleanExpr> {
        match self.current_token() {
            Some(Token::Not) => {
                self.advance();
                let expr = self.parse_not()?; // Right-associative for multiple NOTs
                Ok(BooleanExpr::not(expr))
            }
            _ => self.parse_primary(),
        }
    }

    // Primary expressions: variables, constants, and parenthesized expressions
    fn parse_primary(&mut self) -> ParseResult<BooleanExpr> {
        match self.current_token() {
            Some(Token::Variable(name)) => {
                let name = name.clone();
                self.advance();
                Ok(BooleanExpr::Variable(name))
            }
            Some(Token::Constant(value)) => {
                let value = *value;
                self.advance();
                Ok(BooleanExpr::Constant(value))
            }
            Some(Token::LeftParen) => {
                self.advance(); // consume '('
                let expr = self.parse_or()?; // Parsing the full expression inside
                
                match self.current_token() {
                    Some(Token::RightParen) => {
                        self.advance(); // consume ')'
                        Ok(expr)
                    }
                    Some(token) => Err(ParseError::unexpected_token(
                        format!("{}", token),
                        vec![")".to_string()],
                        self.position,
                        self.input.clone(),
                    )),
                    None => Err(ParseError::unexpected_end_of_input(
                        vec![")".to_string()],
                        self.input.clone(),
                    )),
                }
            }
            Some(token) => Err(ParseError::unexpected_token(
                format!("{}", token),
                vec!["variable".to_string(), "constant".to_string(), "(".to_string(), "!".to_string()],
                self.position,
                self.input.clone(),
            )),
            None => Err(ParseError::unexpected_end_of_input(
                vec!["variable".to_string(), "constant".to_string(), "(".to_string(), "!".to_string()],
                self.input.clone(),
            )),
        }
    }
}