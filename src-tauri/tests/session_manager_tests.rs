//! Tests for the in-memory, process-wide operator session.
//!
//! Run with: cargo test --manifest-path src-tauri/Cargo.toml --test session_manager_tests

use parkwise_lib::{
    errors::session_error::SessionError,
    models::operator::Operator,
    session::SessionManager,
};

fn operator(user_id: i64, username: &str) -> Operator {
    Operator {
        user_id,
        username: username.to_string(),
    }
}

#[test]
fn new_session_manager_starts_unauthenticated() {
    let manager = SessionManager::new();

    assert!(!manager.is_authenticated().unwrap());
    assert!(matches!(
        manager.current_operator(),
        Err(SessionError::NotAuthenticated)
    ));
}

#[test]
fn login_stores_the_authenticated_operator_identity() {
    let manager = SessionManager::new();
    let expected = operator(7, "attendant_7");

    manager.login(expected).unwrap();

    assert!(manager.is_authenticated().unwrap());
    let current = manager.current_operator().unwrap();
    assert_eq!(current.user_id, 7);
    assert_eq!(current.username, "attendant_7");
}

#[test]
fn second_login_is_rejected_until_current_operator_logs_out() {
    let manager = SessionManager::new();

    manager.login(operator(1, "operator_one")).unwrap();

    assert_eq!(
        manager.login(operator(2, "operator_two")),
        Err(SessionError::AlreadyAuthenticated)
    );

    let current = manager.current_operator().unwrap();
    assert_eq!(current.user_id, 1);
    assert_eq!(current.username, "operator_one");
}

#[test]
fn logout_clears_the_current_operator() {
    let manager = SessionManager::new();
    manager.login(operator(1, "operator_one")).unwrap();

    manager.logout().unwrap();

    assert!(!manager.is_authenticated().unwrap());
    assert_eq!(
        manager.current_operator(),
        Err(SessionError::NotAuthenticated)
    );
}

#[test]
fn logout_when_already_logged_out_is_safe() {
    let manager = SessionManager::new();

    assert!(manager.logout().is_ok());
    assert!(!manager.is_authenticated().unwrap());
}

#[test]
fn a_different_operator_can_login_after_logout() {
    let manager = SessionManager::new();

    manager.login(operator(1, "operator_one")).unwrap();
    manager.logout().unwrap();
    manager.login(operator(2, "operator_two")).unwrap();

    let current = manager.current_operator().unwrap();
    assert_eq!(current.user_id, 2);
    assert_eq!(current.username, "operator_two");
}

#[test]
fn returned_operator_is_a_copy_and_cannot_mutate_the_active_session() {
    let manager = SessionManager::new();
    manager.login(operator(3, "operator_three")).unwrap();

    let mut returned = manager.current_operator().unwrap();
    returned.username = "tampered_copy".to_string();

    assert_eq!(
        manager.current_operator().unwrap().username,
        "operator_three"
    );
}

#[test]
fn separate_managers_have_independent_process_local_sessions() {
    let first = SessionManager::new();
    let second = SessionManager::new();

    first.login(operator(1, "operator_one")).unwrap();

    assert!(first.is_authenticated().unwrap());
    assert!(!second.is_authenticated().unwrap());
}
