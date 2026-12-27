use crate::{
    domain::rules::operator_registration_rules::normalize_username,
    errors::{
        login_error::LoginError,
        password_error::PasswordError,
        repository_error::RepositoryError,
    },
    models::operator::Operator,
    repository::interfaces::user_authentication_repository::UserAuthenticationRepository,
    security::interfaces::password_verifier::PasswordVerifier,
};

/// Coordinates credential lookup and password verification.
/// Session creation is deliberately handled by the Tauri command layer.
pub struct LoginService<R, V> {
    user_authentication_repository: R,
    password_verifier: V,
}

impl<R, V> LoginService<R, V>
where
    R: UserAuthenticationRepository,
    V: PasswordVerifier,
{
    pub fn new(
        user_authentication_repository: R,
        password_verifier: V,
    ) -> Self {
        Self {
            user_authentication_repository,
            password_verifier,
        }
    }

    pub fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Operator, LoginError> {
        let normalized_username = normalize_username(username)
            .map_err(|_| LoginError::InvalidCredentials)?;

        // Do not trim or otherwise transform passwords.
        if password.is_empty() {
            return Err(LoginError::InvalidCredentials);
        }

        let credentials = self.user_authentication_repository
            .find_by_username(&normalized_username)
            .map_err(|error| match error {
                RepositoryError::DatabaseFailure(_) =>
                    LoginError::RepositoryFailure(error),
                RepositoryError::DuplicateUsername =>
                    LoginError::RepositoryFailure(error),
            })?
            .ok_or(LoginError::InvalidCredentials)?;

        let password_matches = self.password_verifier
            .verify(password, &credentials.password_hash)
            .map_err(LoginError::PasswordVerificationFailure)?;

        if !password_matches {
            return Err(LoginError::InvalidCredentials);
        }

        Ok(Operator {
            user_id: credentials.user_id,
            username: credentials.username,
        })
    }
}

// Keep the error type imports explicit at this service boundary.
const _: Option<PasswordError> = None;
