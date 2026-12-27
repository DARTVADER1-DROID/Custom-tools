use crate::models::available_slot::AvailableSlot;

/// The repository returns eligible slots ordered by floor number and slot
/// number. Automatic allocation deliberately selects the first item so the
/// same facility state always produces the same choice.
pub fn select_first_available(slots: &[AvailableSlot]) -> Option<&AvailableSlot> {
    slots.first()
}
