use crate::{
    domain::rules::operator_registration_rules::{
        normalize_username,
        validate_password,
    },
    errors::{
        registration_error::RegistrationError,
        repository_error::RepositoryError,
    },
    models::operator::{NewOperator, Operator},
    repository::interfaces::operator_repository::OperatorRepository,
    security::interfaces::password_hasher::PasswordHasher,
};

/// Coordinates the operator registration use case.
pub struct RegistrationService<R, H> {
    operator_repository: R,
    password_hasher: H,
}

impl<R, H> RegistrationService<R, H>
where
    R: OperatorRepository,
    H: PasswordHasher,
{
    pub fn new(
        operator_repository: R,
        password_hasher: H,
    ) -> Self {
        Self {
            operator_repository,
            password_hasher,
        }
    }

    pub fn register(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Operator, RegistrationError> {
        let username = normalize_username(username)?;
        validate_password(password)?;

        let password_hash = self.password_hasher
            .hash(password)
            .map_err(RegistrationError::PasswordHashFailure)?;

        let new_operator = NewOperator {
            username,
            password_hash,
        };

        let user_id = self.operator_repository
            .create(&new_operator)
            .map_err(|error| match error {
                RepositoryError::DuplicateUsername =>
                    RegistrationError::UsernameAlreadyExists,
                other =>
                    RegistrationError::RepositoryFailure(other),
            })?;

        Ok(Operator {
            user_id,
            username: new_operator.username,
        })
    }
}
