use crate::models::operator::Operator;

/// Represents the identity authenticated in this ParkWise application process.
///
/// This is intentionally in-memory only and is never serialized to the frontend.
#[derive(Debug)]
pub struct AuthenticatedSession {
    operator: Operator,
}

impl AuthenticatedSession {
    pub fn new(operator: Operator) -> Self {
        Self { operator }
    }

    pub fn operator(&self) -> &Operator {
        &self.operator
    }
}
