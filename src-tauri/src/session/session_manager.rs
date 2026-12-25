use std::sync::Mutex;

use crate::{
    errors::session_error::SessionError,
    models::operator::Operator,
    session::authenticated_session::AuthenticatedSession,
};

/// One in-memory authenticated session per Tauri application process.
///
/// Tauri manages one instance of this type and shares it with all commands.
#[derive(Debug, Default)]
pub struct SessionManager {
    session: Mutex<Option<AuthenticatedSession>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a session for an already-authenticated operator.
    ///
    /// Credential verification belongs to LoginService, not this type.
    pub fn login(&self, operator: Operator) -> Result<(), SessionError> {
        let mut session = self
            .session
            .lock()
            .map_err(|_| SessionError::LockFailure)?;

        if session.is_some() {
            return Err(SessionError::AlreadyAuthenticated);
        }

        *session = Some(AuthenticatedSession::new(operator));
        Ok(())
    }

    /// Returns a safe copy of the current operator identity.
    pub fn current_operator(&self) -> Result<Operator, SessionError> {
        let session = self
            .session
            .lock()
            .map_err(|_| SessionError::LockFailure)?;

        session
            .as_ref()
            .map(|active| active.operator().clone())
            .ok_or(SessionError::NotAuthenticated)
    }

    /// Ends the current session. Calling logout while logged out is harmless.
    pub fn logout(&self) -> Result<(), SessionError> {
        let mut session = self
            .session
            .lock()
            .map_err(|_| SessionError::LockFailure)?;

        *session = None;
        Ok(())
    }

    pub fn is_authenticated(&self) -> Result<bool, SessionError> {
        let session = self
            .session
            .lock()
            .map_err(|_| SessionError::LockFailure)?;

        Ok(session.is_some())
    }
}
