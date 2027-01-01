//! Tests for the in-memory, process-wide operator session.
//!
//! Run with: cargo test --manifest-path src-tauri/Cargo.toml --test session_manager_tests

use std::sync::{Arc, Barrier};
use std::thread;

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

    manager.login(operator(7, "attendant_7")).unwrap();

    assert!(manager.is_authenticated().unwrap());
    let current = manager.current_operator().unwrap();
    assert_eq!(current.user_id, 7);
    assert_eq!(current.username, "attendant_7");
}

#[test]
fn second_login_is_rejected_without_replacing_the_current_operator() {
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
fn separate_managers_have_independent_sessions() {
    let first = SessionManager::new();
    let second = SessionManager::new();

    first.login(operator(1, "operator_one")).unwrap();

    assert!(first.is_authenticated().unwrap());
    assert!(!second.is_authenticated().unwrap());
}

#[test]
fn the_same_manager_shares_session_state_across_threads() {
    let manager = Arc::new(SessionManager::new());
    manager.login(operator(11, "shared_operator")).unwrap();

    let command_side_manager = Arc::clone(&manager);
    let worker = thread::spawn(move || {
        let current = command_side_manager.current_operator().unwrap();
        (current.user_id, current.username)
    });

    assert_eq!(
        worker.join().unwrap(),
        (11, "shared_operator".to_string())
    );
}

#[test]
fn concurrent_login_attempts_allow_exactly_one_active_operator() {
    let manager = Arc::new(SessionManager::new());
    let barrier = Arc::new(Barrier::new(3));

    let first_manager = Arc::clone(&manager);
    let first_barrier = Arc::clone(&barrier);
    let first = thread::spawn(move || {
        first_barrier.wait();
        first_manager.login(operator(21, "operator_twenty_one"))
    });

    let second_manager = Arc::clone(&manager);
    let second_barrier = Arc::clone(&barrier);
    let second = thread::spawn(move || {
        second_barrier.wait();
        second_manager.login(operator(22, "operator_twenty_two"))
    });

    // Release both login attempts at approximately the same time.
    barrier.wait();

    let results = [first.join().unwrap(), second.join().unwrap()];
    let successful_logins = results.iter().filter(|result| result.is_ok()).count();
    let rejected_logins = results
        .iter()
        .filter(|result| **result == Err(SessionError::AlreadyAuthenticated))
        .count();

    assert_eq!(successful_logins, 1);
    assert_eq!(rejected_logins, 1);

    let active_operator = manager.current_operator().unwrap();
    assert!([21, 22].contains(&active_operator.user_id));
}

#[test]
fn logout_on_one_thread_is_visible_to_other_threads() {
    let manager = Arc::new(SessionManager::new());
    manager.login(operator(31, "operator_thirty_one")).unwrap();

    let logout_manager = Arc::clone(&manager);
    thread::spawn(move || logout_manager.logout().unwrap())
        .join()
        .unwrap();

    assert!(!manager.is_authenticated().unwrap());
    assert_eq!(
        manager.current_operator(),
        Err(SessionError::NotAuthenticated)
    );
}
