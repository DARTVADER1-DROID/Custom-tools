/// Safe operator identity. Password hashes are deliberately excluded.
#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct Operator {
    pub user_id: i64,
    pub username: String,
}

/// Internal persistence model used when creating an operator account.
#[derive(Debug)]
pub struct NewOperator {
    pub username: String,
    pub password_hash: String,
}
