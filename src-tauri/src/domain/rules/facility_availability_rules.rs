/// Availability is a requested operational state. Occupancy is derived from
/// active parking sessions and is never stored in the slot status column.
pub fn validate_operator_id(operator_id: i64) -> bool {
    operator_id > 0
}

pub fn is_floor_transition_allowed(
    currently_available: bool,
    requested_available: bool,
    has_occupied_slots: bool,
) -> bool {
    currently_available == requested_available
        || requested_available
        || !has_occupied_slots
}

pub fn is_slot_transition_allowed(
    currently_available: bool,
    requested_available: bool,
    is_occupied: bool,
) -> bool {
    currently_available == requested_available
        || requested_available
        || !is_occupied
}
