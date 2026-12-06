use crate::{GetDeviceError, Reporter, Room, SmartDevice};
use std::collections::HashMap;

#[derive(Debug)]
pub struct SmartHome {
    rooms: HashMap<String, Room>,
}

impl SmartHome {
    pub fn new(rooms: impl IntoIterator<Item = Room>) -> Self {
        Self {
            rooms: rooms.into_iter().map(|r| (r.get_id().to_string(), r)).collect(),
        }
    }

    pub fn get_room(&self, key: &str) -> Option<&Room> {
        self.rooms.get(key)
    }

    pub fn get_room_mut(&mut self, key: &str) -> Option<&mut Room> {
        self.rooms.get_mut(key)
    }

    pub fn get_room_device(
        &self,
        room_key: String,
        device_key: String,
    ) -> Result<&SmartDevice, GetDeviceError> {
        let room = self
            .rooms
            .get(&room_key)
            .ok_or(GetDeviceError::RoomNotFound(room_key.clone()))?;
        room.get_device(&device_key)
            .ok_or(GetDeviceError::DeviceNotFound { room: room_key, device: device_key })
    }

    pub fn add_room(&mut self, key: String, room: Room) {
        self.rooms.insert(key, room);
    }

    pub fn remove_room(&mut self, key: &str) -> Option<Room> {
        self.rooms.remove(key)
    }
}

impl Reporter for SmartHome {
    fn print_report(&self) {
        println!("=== ОТЧЕТ ПО УМНОМУ ДОМУ ===");
        for (id, room) in self.rooms.iter() {
            println!("Комната {}", id);
            room.print_report();
            println!("-------------------------");
        }
        println!("=============================\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SmartDevice;
    use crate::outlet::Outlet;
    use crate::thermometer::Thermometer;
    use uuid::Uuid;

    #[test]
    fn test_rooms() {
        let home = SmartHome::new(vec![
            Room::new(vec![
                SmartDevice::Thermometer(Thermometer::new(22.0)),
                SmartDevice::Outlet(Outlet::new(true, 150.0)),
            ]),
            Room::new(vec![SmartDevice::Thermometer(Thermometer::new(19.5))]),
        ]);
        assert_eq!(home.rooms.len(), 2);
    }

    #[test]
    fn test_get_room() {
        let device_id = Uuid::new_v4();
        let room_id = Uuid::new_v4();
        let room_key = room_id.to_string();
        let device_key = device_id.to_string();
        let home = SmartHome::new(vec![
            Room::new(vec![SmartDevice::Thermometer(Thermometer::new(22.0))]),
            Room::with_id(
                room_id,
                vec![SmartDevice::Outlet(Outlet::with_id(device_id, true, 150.0))],
            ),
        ]);

        let room = home.get_room(&room_key).unwrap_or_else(|| {
            panic!("Room with key {room_key} not found");
        });
        if let SmartDevice::Outlet(outlet) =
            room.get_device(&device_key).unwrap_or_else(|| {
                panic!("Device with key {device_key} not found");
            })
        {
            assert!(outlet.is_on());
            assert_eq!(outlet.get_power(), 150.0);
        } else {
            panic!("Must be outlet");
        }
    }

    #[test]
    fn test_turn_off_outlet_via_mutable_access() {
        let device_id = Uuid::new_v4();
        let room_id = Uuid::new_v4();
        let room_key = room_id.to_string();
        let device_key = device_id.to_string();
        let mut home = SmartHome::new(vec![Room::with_id(
            room_id,
            vec![SmartDevice::Outlet(Outlet::with_id(device_id, true, 15.0))],
        )]);

        let room = home.get_room_mut(&room_key).unwrap_or_else(|| {
            panic!("Room with key {room_key} not found");
        });
        if let SmartDevice::Outlet(outlet) =
            room.get_device_mut(&device_key).unwrap_or_else(|| {
                panic!("Device with key {device_key} not found");
            })
        {
            assert_eq!(outlet.get_power(), 15.0);
            outlet.turn_off();
            assert!(!outlet.is_on());
            assert_eq!(outlet.get_power(), 0.0);
        } else {
            panic!("Must be outlet");
        }
    }

    #[test]
    fn test_get_room_not_found() {
        let home = SmartHome::new(vec![Room::new(vec![SmartDevice::Thermometer(
            Thermometer::new(22.0),
        )])]);
        let not_found_room = home.get_room(&Uuid::new_v4().to_string());
        assert!(not_found_room.is_none());
    }

    #[test]
    fn test_add_room() {
        let id = Uuid::new_v4();
        let key = id.to_string();
        let mut home = SmartHome::new(vec![]);
        let room = Room::with_id(id, vec![]);
        home.add_room(key.clone(), room);
        assert!(home.get_room(&key).is_some());
        assert_eq!(home.rooms.len(), 1);
    }

    #[test]
    fn test_remove_room() {
        let id = Uuid::new_v4();
        let key = id.to_string();
        let room = Room::with_id(id, vec![]);
        let mut home = SmartHome::new(vec![room]);
        assert!(home.remove_room(&key).is_some());
        assert!(home.remove_room(&key).is_none());
        assert!(home.rooms.is_empty());
    }

    #[test]
    fn test_get_room_device() {
        let (room_id, device_id) = (Uuid::new_v4(), Uuid::new_v4());
        let home = SmartHome::new(vec![Room::with_id(
            room_id,
            vec![SmartDevice::Thermometer(Thermometer::with_id(
                device_id, 22.0,
            ))],
        )]);

        assert!(matches!(
            home.get_room_device(room_id.to_string(), device_id.to_string()),
            Ok(SmartDevice::Thermometer(_))
        ));
    }

    #[test]
    fn test_get_room_device_room_not_found() {
        let room_key = Uuid::new_v4().to_string();
        let home = SmartHome::new(vec![]);

        assert_eq!(
            home.get_room_device(room_key.clone(), Uuid::new_v4().to_string())
                .unwrap_err(),
            GetDeviceError::RoomNotFound(room_key)
        );
    }

    #[test]
    fn test_get_room_device_device_not_found() {
        let room_id = Uuid::new_v4();
        let room_key = room_id.to_string();
        let device_key = Uuid::new_v4().to_string();
        let home = SmartHome::new(vec![Room::with_id(room_id, vec![])]);

        assert_eq!(
            home.get_room_device(room_key.clone(), device_key.clone())
                .unwrap_err(),
            GetDeviceError::DeviceNotFound { room: room_key, device: device_key }
        );
    }
}
