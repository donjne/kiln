use crate::parsing::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precedence {
    Lowest = 0,
    Or = 1,
    And = 2,
    Not = 3,
    Primary = 4,
}

impl Precedence {
    pub fn from_token(token: &Token) -> Self {
        match token {
            Token::Or => Precedence::Or,
            Token::And => Precedence::And,
            Token::Not => Precedence::Not,
            Token::Variable(_) | Token::Constant(_) | Token::LeftParen => Precedence::Primary,
            Token::RightParen => Precedence::Lowest,
        }
    }

    pub fn is_left_associative(self) -> bool {
        match self {
            Precedence::Or | Precedence::And => true,
            Precedence::Not => false, // Right-associative for chaining: !!A
            Precedence::Primary | Precedence::Lowest => false,
        }
    }

    pub fn is_right_associative(self) -> bool {
        !self.is_left_associative()
    }

    pub fn next_higher(self) -> Self {
        match self {
            Precedence::Lowest => Precedence::Or,
            Precedence::Or => Precedence::And,
            Precedence::And => Precedence::Not,
            Precedence::Not => Precedence::Primary,
            Precedence::Primary => Precedence::Primary,
        }
    }

    pub fn binding_power(self) -> (u8, u8) {
        match self {
            Precedence::Lowest => (0, 0),
            Precedence::Or => (1, 2),
            Precedence::And => (3, 4),
            Precedence::Not => (6, 5), // Right-associative: higher right binding power
            Precedence::Primary => (7, 8),
        }
    }
}

pub trait OperatorInfo {
    fn precedence(&self) -> Precedence;
    fn is_binary_operator(&self) -> bool;
    fn is_unary_operator(&self) -> bool;
    fn is_left_associative(&self) -> bool;
    fn is_right_associative(&self) -> bool;
}

impl OperatorInfo for Token {
    fn precedence(&self) -> Precedence {
        Precedence::from_token(self)
    }

    fn is_binary_operator(&self) -> bool {
        matches!(self, Token::And | Token::Or)
    }

    fn is_unary_operator(&self) -> bool {
        matches!(self, Token::Not)
    }

    fn is_left_associative(&self) -> bool {
        self.precedence().is_left_associative()
    }

    fn is_right_associative(&self) -> bool {
        self.precedence().is_right_associative()
    }
}