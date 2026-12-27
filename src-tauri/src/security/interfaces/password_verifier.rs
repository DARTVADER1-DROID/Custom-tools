use crate::errors::password_error::PasswordError;

/// Verifies a plaintext candidate against an encoded password hash.
pub trait PasswordVerifier {
    fn verify(
        &self,
        password: &str,
        password_hash: &str,
    ) -> Result<bool, PasswordError>;
}
