//! Syntax tree. Left-associative chains are stored flat (a head plus a vector
//! of continuations) so that long inputs never create deep trees.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnOp {
    Neg,
    Pos,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PostOp {
    Factorial,
    Percent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinOp {
    Or,
    Xor,
    And,
    Shl,
    Shr,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    ModKw,
    Per,
    Of,
}

impl BinOp {
    pub(crate) fn prec(self) -> u8 {
        match self {
            BinOp::Or => 2,
            BinOp::Xor => 3,
            BinOp::And => 4,
            BinOp::Shl | BinOp::Shr => 5,
            BinOp::Add | BinOp::Sub => 6,
            _ => 7,
        }
    }

    pub(crate) fn render(self) -> &'static str {
        match self {
            BinOp::Or => "|",
            BinOp::Xor => "xor",
            BinOp::And => "&",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul | BinOp::Of => "*",
            BinOp::Div | BinOp::Per => "/",
            BinOp::Rem => "%",
            BinOp::ModKw => "mod",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConvKw {
    To,
    As,
    In,
}

impl ConvKw {
    pub(crate) fn render(self) -> &'static str {
        match self {
            ConvKw::To => "to",
            ConvKw::As => "as",
            ConvKw::In => "in",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Target {
    /// binary / octal / hex
    Radix(u32),
    /// `base N` as written
    BaseN(u32),
    Decimal,
    Fraction,
    Scientific,
    Text,
    Unit(Expr),
}

#[derive(Debug, Clone)]
pub(crate) enum Expr {
    /// `text` is the normalized rendering for radix literals (empty for decimal).
    Num { value: f64, radix: u32, text: String },
    Str(String),
    Ident { name: String, pos: usize },
    /// bare currency symbol
    Cur(char),
    /// prefix currency symbol applied to a level-10 operand
    CurPrefix(char, Box<Expr>),
    Call { name: String, args: Vec<Expr>, pos: usize },
    Paren(Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Postfix(Box<Expr>, Vec<PostOp>),
    Juxt(Box<Expr>, Vec<Expr>),
    Bin(Box<Expr>, Vec<(BinOp, Expr)>),
    Conv(Box<Expr>, Vec<(ConvKw, Target)>),
}
