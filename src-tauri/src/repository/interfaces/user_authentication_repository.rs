use crate::{
    errors::repository_error::RepositoryError,
    models::stored_user_credentials::StoredUserCredentials,
};

/// Reads stored credentials for authentication. It never verifies passwords.
pub trait UserAuthenticationRepository {
    fn find_by_username(
        &self,
        username: &str,
    ) -> Result<Option<StoredUserCredentials>, RepositoryError>;
}
