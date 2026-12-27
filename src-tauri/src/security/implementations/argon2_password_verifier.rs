use argon2::{Algorithm, Argon2, Params, Version};
use password_hash::{PasswordHash, PasswordVerifier as ArgonPasswordVerifier};

use crate::{
    errors::password_error::PasswordError,
    security::interfaces::password_verifier::PasswordVerifier,
};

/// Verifies Argon2id hashes using the same algorithm configuration as registration.
pub struct Argon2PasswordVerifier {
    argon2: Argon2<'static>,
}

impl Argon2PasswordVerifier {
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

impl PasswordVerifier for Argon2PasswordVerifier {
    fn verify(
        &self,
        password: &str,
        encoded_hash: &str,
    ) -> Result<bool, PasswordError> {
        let parsed_hash = PasswordHash::new(encoded_hash)
            .map_err(PasswordError::VerificationFailure)?;

        match self.argon2.verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(password_hash::Error::Password) => Ok(false),
            Err(error) => Err(PasswordError::VerificationFailure(error)),
        }
    }
}
