use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use crate::{
    errors::repository_error::RepositoryError,
    models::{
        facility_availability_overview::FacilityAvailabilityOverview,
        floor_availability::FloorAvailability,
        slot_availability::SlotAvailability,
    },
    repository::interfaces::facility_availability_repository::FacilityAvailabilityRepository,
};

pub struct SqliteFacilityAvailabilityRepository<'a> {
    connection: &'a mut Connection,
}

impl<'a> SqliteFacilityAvailabilityRepository<'a> {
    pub fn new(connection: &'a mut Connection) -> Self {
        Self { connection }
    }
}

impl FacilityAvailabilityRepository for SqliteFacilityAvailabilityRepository<'_> {
    fn set_floor_availability(
        &mut self,
        floor_id: i64,
        is_available: bool,
        operator_id: i64,
        reason: Option<&str>,
    ) -> Result<(), RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let current: Option<bool> = transaction.query_row(
            "SELECT is_active = 1 FROM parking_floors WHERE floor_id = ?1",
            params![floor_id],
            |row| row.get(0),
        ).optional().map_err(RepositoryError::DatabaseFailure)?;

        let current = current.ok_or(RepositoryError::FloorNotFound)?;
        if current == is_available {
            transaction.commit().map_err(RepositoryError::DatabaseFailure)?;
            return Ok(());
        }

        if !is_available {
            let has_occupied_slots: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1
                    FROM parking_sessions AS ps
                    INNER JOIN parking_slots AS s ON s.slot_id = ps.slot_id
                    WHERE s.floor_id = ?1 AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                )",
                params![floor_id],
                |row| row.get(0),
            ).map_err(RepositoryError::DatabaseFailure)?;

            if has_occupied_slots {
                return Err(RepositoryError::FloorHasOccupiedSlots);
            }
        }

        transaction.execute(
            "UPDATE parking_floors SET is_active = ?1 WHERE floor_id = ?2",
            params![if is_available { 1_i64 } else { 0_i64 }, floor_id],
        ).map_err(RepositoryError::DatabaseFailure)?;

        transaction.execute(
            "INSERT INTO facility_availability_audit
                (target_type, target_id, previous_available, new_available, operator_id, reason)
             VALUES ('FLOOR', ?1, ?2, ?3, ?4, ?5)",
            params![floor_id, current, is_available, operator_id, reason],
        ).map_err(RepositoryError::DatabaseFailure)?;

        transaction.commit().map_err(RepositoryError::DatabaseFailure)
    }

    fn set_slot_availability(
        &mut self,
        slot_id: i64,
        is_available: bool,
        operator_id: i64,
        reason: Option<&str>,
    ) -> Result<(), RepositoryError> {
        let transaction = self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(RepositoryError::DatabaseFailure)?;

        let current: Option<bool> = transaction.query_row(
            "SELECT status = 'AVAILABLE' FROM parking_slots WHERE slot_id = ?1",
            params![slot_id],
            |row| row.get(0),
        ).optional().map_err(RepositoryError::DatabaseFailure)?;

        let current = current.ok_or(RepositoryError::SlotNotFound)?;
        if current == is_available {
            transaction.commit().map_err(RepositoryError::DatabaseFailure)?;
            return Ok(());
        }

        if !is_available {
            let is_occupied: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM parking_sessions
                    WHERE slot_id = ?1 AND status IN ('ACTIVE', 'AWAITING_PAYMENT')
                )",
                params![slot_id],
                |row| row.get(0),
            ).map_err(RepositoryError::DatabaseFailure)?;

            if is_occupied {
                return Err(RepositoryError::SlotIsOccupied);
            }
        }

        transaction.execute(
            "UPDATE parking_slots SET status = ?1 WHERE slot_id = ?2",
            params![if is_available { "AVAILABLE" } else { "UNAVAILABLE" }, slot_id],
        ).map_err(RepositoryError::DatabaseFailure)?;

        transaction.execute(
            "INSERT INTO facility_availability_audit
                (target_type, target_id, previous_available, new_available, operator_id, reason)
             VALUES ('SLOT', ?1, ?2, ?3, ?4, ?5)",
            params![slot_id, current, is_available, operator_id, reason],
        ).map_err(RepositoryError::DatabaseFailure)?;

        transaction.commit().map_err(RepositoryError::DatabaseFailure)
    }

    fn get_floor_availability(
        &self,
        floor_id: i64,
    ) -> Result<FloorAvailability, RepositoryError> {
        self.connection.query_row(
            "SELECT f.floor_id, f.floor_name, f.is_active,
                    COUNT(s.slot_id) AS total_slots,
                    SUM(CASE WHEN s.status = 'AVAILABLE'
                                  AND f.is_active = 1
                                  AND NOT EXISTS (
                                      SELECT 1 FROM parking_sessions ps
                                      WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                                  )
                             THEN 1 ELSE 0 END) AS available_slots,
                    SUM(CASE WHEN s.slot_id IS NOT NULL AND EXISTS (
                                      SELECT 1 FROM parking_sessions ps
                                      WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                                  )
                             THEN 1 ELSE 0 END) AS occupied_slots,
                    SUM(CASE WHEN s.slot_id IS NOT NULL
                                  AND NOT EXISTS (
                                      SELECT 1 FROM parking_sessions ps
                                      WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                                  )
                                  AND (s.status = 'UNAVAILABLE' OR f.is_active = 0)
                             THEN 1 ELSE 0 END) AS unavailable_slots
             FROM parking_floors f
             LEFT JOIN parking_slots s ON s.floor_id = f.floor_id
             WHERE f.floor_id = ?1
             GROUP BY f.floor_id, f.floor_name, f.is_active",
            params![floor_id],
            |row| Ok(FloorAvailability {
                floor_id: row.get(0)?,
                floor_name: row.get(1)?,
                is_available: row.get::<_, i64>(2)? == 1,
                total_slots: row.get::<_, i64>(3)? as u32,
                available_slots: row.get::<_, Option<i64>>(4)?.unwrap_or(0) as u32,
                occupied_slots: row.get::<_, Option<i64>>(5)?.unwrap_or(0) as u32,
                unavailable_slots: row.get::<_, Option<i64>>(6)?.unwrap_or(0) as u32,
            }),
        ).optional().map_err(RepositoryError::DatabaseFailure)?
         .ok_or(RepositoryError::FloorNotFound)
    }

    fn get_slot_availability(
        &self,
        slot_id: i64,
    ) -> Result<SlotAvailability, RepositoryError> {
        self.connection.query_row(
            "SELECT s.slot_id, s.floor_id, s.slot_number,
                    s.status = 'AVAILABLE',
                    EXISTS (
                        SELECT 1 FROM parking_sessions ps
                        WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                    ),
                    f.is_active = 1
             FROM parking_slots s
             INNER JOIN parking_floors f ON f.floor_id = s.floor_id
             WHERE s.slot_id = ?1",
            params![slot_id],
            |row| {
                let is_available: bool = row.get(3)?;
                let is_occupied: bool = row.get(4)?;
                let is_floor_available: bool = row.get(5)?;
                Ok(SlotAvailability {
                    slot_id: row.get(0)?,
                    floor_id: row.get(1)?,
                    slot_number: row.get(2)?,
                    is_available,
                    is_occupied,
                    is_floor_available,
                })
            },
        ).optional().map_err(RepositoryError::DatabaseFailure)?
         .ok_or(RepositoryError::SlotNotFound)
    }

    fn get_facility_availability_overview(
        &self,
    ) -> Result<FacilityAvailabilityOverview, RepositoryError> {
        self.connection.query_row(
            "SELECT
                (SELECT COUNT(*) FROM parking_floors),
                (SELECT COUNT(*) FROM parking_floors WHERE is_active = 1),
                (SELECT COUNT(*) FROM parking_floors WHERE is_active = 0),
                (SELECT COUNT(*) FROM parking_slots),
                (SELECT COUNT(*)
                 FROM parking_slots s
                 INNER JOIN parking_floors f ON f.floor_id = s.floor_id
                 WHERE s.status = 'AVAILABLE' AND f.is_active = 1
                   AND NOT EXISTS (
                       SELECT 1 FROM parking_sessions ps
                       WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                   )),
                (SELECT COUNT(*)
                 FROM parking_slots s
                 WHERE EXISTS (
                     SELECT 1 FROM parking_sessions ps
                     WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                 )),
                (SELECT COUNT(*)
                 FROM parking_slots s
                 INNER JOIN parking_floors f ON f.floor_id = s.floor_id
                 WHERE NOT EXISTS (
                     SELECT 1 FROM parking_sessions ps
                     WHERE ps.slot_id = s.slot_id AND ps.status IN ('ACTIVE', 'AWAITING_PAYMENT')
                 )
                   AND (s.status = 'UNAVAILABLE' OR f.is_active = 0)
                )",
            [],
            |row| Ok(FacilityAvailabilityOverview {
                total_floors: row.get::<_, i64>(0)? as u32,
                active_floors: row.get::<_, i64>(1)? as u32,
                inactive_floors: row.get::<_, i64>(2)? as u32,
                total_slots: row.get::<_, i64>(3)? as u32,
                usable_slots: row.get::<_, i64>(4)? as u32,
                occupied_slots: row.get::<_, i64>(5)? as u32,
                unavailable_slots: row.get::<_, i64>(6)? as u32,
            }),
        ).map_err(RepositoryError::DatabaseFailure)
    }
}
