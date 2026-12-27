/// Internal credentials record loaded only for authentication.
/// Never serialize this type or return it to the frontend.
#[derive(Debug, Clone)]
pub struct StoredUserCredentials {
    pub user_id: i64,
    pub username: String,
    pub password_hash: String,
}
