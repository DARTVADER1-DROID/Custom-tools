import { Injectable, inject } from '@angular/core';
import { TauriBridge } from './tauri-bridge.service';

export interface Operator { user_id: number; username: string; }
export interface Floor { floor_id: number; floor_name: string; floor_number: number; is_active: boolean; }
export interface ParkingSlot { slot_id: number; floor_id: number; slot_number: string; vehicle_type: string; status: string; }
export interface AvailableSlot { slot_id: number; floor_name: string; floor_number: number; slot_number: string; vehicle_type: string; }
export interface FacilityOverview { total_floors: number; active_floors: number; inactive_floors: number; total_slots: number; usable_slots: number; occupied_slots: number; unavailable_slots: number; }
export interface FloorAvailability { floor_id: number; floor_name: string; is_available: boolean; total_slots: number; available_slots: number; occupied_slots: number; unavailable_slots: number; }
export interface SlotAvailability { slot_id: number; floor_id: number; slot_number: string; is_available: boolean; is_occupied: boolean; is_floor_available: boolean; }
export interface ParkingSettings { hourly_rate_paise: number; grace_period_minutes: number; }
export interface CheckoutQuote {
  session_id:number; ticket_number:string; registration_number:string; floor_name:string; slot_number:string;
  entry_time_unix:number; exit_time_unix:number; duration_seconds:number; grace_period_minutes:number;
  billable_seconds:number; billable_hours:number; hourly_rate_paise:number; amount_paise:number;
}
export interface PaymentReceipt {
  payment_id:number; session_id:number; ticket_number:string; registration_number:string;
  amount_paise:number; payment_method:string; transaction_reference:string|null;
  verified_by_user_id:number; verified_at:number;
}
export interface ParkingTicket { session_id: number; ticket_number: string; registration_number: string; floor_name: string; slot_number: string; entry_time: string; hourly_rate_paise: number; }

@Injectable({ providedIn: 'root' })
export class ParkWiseApi {
  private readonly bridge = inject(TauriBridge);
  private call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    return this.bridge.invoke<T>(command, args);
  }

  currentOperator(): Promise<Operator | null> { return this.call('get_current_operator'); }
  login(username: string, password: string): Promise<Operator> { return this.call('login', { input: { username, password } }); }
  register(username: string, password: string): Promise<Operator> { return this.call('register_operator', { input: { username, password } }); }
  logout(): Promise<void> { return this.call('logout'); }

  listFloors(): Promise<Floor[]> { return this.call('list_floors'); }
  createFloor(floorName: string, floorNumber: number): Promise<Floor> { return this.call('create_floor', { input: { floorName, floorNumber } }); }
  updateFloor(floorId: number, floorName: string, floorNumber: number): Promise<Floor> { return this.call('update_floor', { floorId, input: { floorName, floorNumber } }); }
  deleteFloor(floorId: number): Promise<void> { return this.call('delete_floor', { floorId }); }

  listSlots(floorId?: number): Promise<ParkingSlot[]> { return this.call('list_slots', { floorId: floorId ?? null }); }
  createSlot(floorId: number, slotNumber: string, vehicleType: string): Promise<ParkingSlot> { return this.call('create_slot', { input: { floorId, slotNumber, vehicleType } }); }
  updateSlot(slotId: number, floorId: number, slotNumber: string, vehicleType: string): Promise<ParkingSlot> { return this.call('update_slot', { slotId, input: { floorId, slotNumber, vehicleType } }); }
  deleteSlot(slotId: number): Promise<void> { return this.call('delete_slot', { slotId }); }

  facilityOverview(): Promise<FacilityOverview> { return this.call('get_facility_overview'); }
  floorAvailability(floorId: number): Promise<FloorAvailability> { return this.call('get_floor_availability', { floorId }); }
  slotAvailability(slotId: number): Promise<SlotAvailability> { return this.call('get_slot_availability', { slotId }); }
  setFloorAvailability(targetId: number, isAvailable: boolean, reason?: string): Promise<void> { return this.call('set_floor_availability', { input: { targetId, isAvailable, reason: reason ?? null } }); }
  setSlotAvailability(targetId: number, isAvailable: boolean, reason?: string): Promise<void> { return this.call('set_slot_availability', { input: { targetId, isAvailable, reason: reason ?? null } }); }

  availableSlots(vehicleType: string): Promise<AvailableSlot[]> { return this.call('get_available_slots', { vehicleType }); }
  checkIn(registrationNumber: string, vehicleType: string, selectionMode: 'automatic' | 'manual', slotId?: number): Promise<ParkingTicket> {
    return this.call('check_in', { input: { registrationNumber, vehicleType, selectionMode, slotId: slotId ?? null } });
  }

  getParkingSettings(): Promise<ParkingSettings | null> { return this.call('get_parking_settings'); }
  updateParkingSettings(hourlyRatePaise: number, gracePeriodMinutes: number): Promise<ParkingSettings> {
    return this.call('update_parking_settings', { input: { hourlyRatePaise, gracePeriodMinutes } });
  }
  prepareCheckout(registrationNumber: string): Promise<CheckoutQuote> {
    return this.call('prepare_checkout', { registrationNumber });
  }
  confirmPayment(sessionId: number, amountPaise: number, paymentMethod: 'UPI' | 'NO_PAYMENT_REQUIRED', transactionReference?: string): Promise<PaymentReceipt> {
    return this.call('confirm_payment', { input: { sessionId, amountPaise, paymentMethod, transactionReference: transactionReference ?? null } });
  }
}