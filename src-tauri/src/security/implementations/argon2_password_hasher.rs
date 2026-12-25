use argon2::{Algorithm, Argon2, Params, Version};
use password_hash::{
    PasswordHasher as ArgonPasswordHasher,
    SaltString,
};
use rand_core::OsRng;

use crate::{
    errors::password_error::PasswordError,
    security::interfaces::password_hasher::PasswordHasher,
};

/// Argon2id with validated parameters, constructed once and reused.
pub struct Argon2PasswordHasher {
    argon2: Argon2<'static>,
}

impl Argon2PasswordHasher {
    pub fn new() -> Result<Self, PasswordError> {
        let params = Params::new(19 * 1024, 2, 1, None)
            .map_err(PasswordError::ConfigurationFailure)?;

        let argon2 = Argon2::new(
            Algorithm::Argon2id,
            Version::V0x13,
            params,
        );

        Ok(Self { argon2 })
    }
}

impl PasswordHasher for Argon2PasswordHasher {
    fn hash(
        &self,
        password: &str,
    ) -> Result<String, PasswordError> {
        let salt = SaltString::generate(&mut OsRng);

        let password_hash = self.argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(PasswordError::HashingFailure)?;

        Ok(password_hash.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_argon2id_encoded_hash() {
        let hasher = Argon2PasswordHasher::new().unwrap();
        let hash = hasher.hash("MyStrongPassword123").unwrap();

        assert!(hash.starts_with("$argon2id$"));
        assert_ne!(hash, "MyStrongPassword123");
    }

    #[test]
    fn generates_a_unique_salt_for_each_hash() {
        let hasher = Argon2PasswordHasher::new().unwrap();
        let first = hasher.hash("MyStrongPassword123").unwrap();
        let second = hasher.hash("MyStrongPassword123").unwrap();

        assert_ne!(first, second);
    }
}
