#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Attribute(String, String),
}

impl Default for Expr {
    fn default() -> Self {
        Expr::Attribute("foo".to_string(), "bar".to_string())
    }
}
