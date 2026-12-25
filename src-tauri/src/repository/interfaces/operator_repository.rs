use crate::{
    errors::repository_error::RepositoryError,
    models::operator::NewOperator,
};

/// Persistence contract required by operator registration.
pub trait OperatorRepository {
    fn create(
        &self,
        operator: &NewOperator,
    ) -> Result<i64, RepositoryError>;
}
