use crate::{GetDeviceError, Reporter, Room, SmartDevice};
use std::collections::HashMap;

#[derive(Debug)]
pub struct SmartHome {
    rooms: HashMap<String, Room>,
}

impl SmartHome {
    pub fn new(rooms: impl IntoIterator<Item = (String, Room)>) -> Self {
        Self {
            rooms: rooms.into_iter().collect(),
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

    #[test]
    fn test_rooms() {
        let home = SmartHome::new(vec![
            (
                "кухня".to_string(),
                Room::new(vec![
                    (
                        "термометр 1".to_string(),
                        SmartDevice::Thermometer(Thermometer::new(22.0)),
                    ),
                    (
                        "розетка 1".to_string(),
                        SmartDevice::Outlet(Outlet::new(true, 150.0)),
                    ),
                ]),
            ),
            (
                "гостиная".to_string(),
                Room::new(vec![(
                    "термометр 1".to_string(),
                    SmartDevice::Thermometer(Thermometer::new(19.5)),
                )]),
            ),
        ]);
        assert_eq!(home.rooms.len(), 2);
    }

    #[test]
    fn test_get_room() {
        let home = SmartHome::new(vec![
            (
                "кухня".to_string(),
                Room::new(vec![(
                    "термометр 1".to_string(),
                    SmartDevice::Thermometer(Thermometer::new(22.0)),
                )]),
            ),
            (
                "гостиная".to_string(),
                Room::new(vec![(
                    "розетка 1".to_string(),
                    SmartDevice::Outlet(Outlet::new(true, 150.0)),
                )]),
            ),
        ]);

        let room = home
            .get_room("гостиная")
            .unwrap_or_else(|| panic!("Room with key 'гостиная' not found"));
        if let SmartDevice::Outlet(outlet) = room
            .get_device("розетка 1")
            .unwrap_or_else(|| panic!("Device with key 'розетка 1' not found"))
        {
            assert!(outlet.is_on());
            assert_eq!(outlet.get_power(), 150.0);
        } else {
            panic!("Must be outlet");
        }
    }

    #[test]
    fn test_turn_off_outlet_via_mutable_access() {
        let mut home = SmartHome::new(vec![(
            "спальня".to_string(),
            Room::new(vec![(
                "розетка 1".to_string(),
                SmartDevice::Outlet(Outlet::new(true, 15.0)),
            )]),
        )]);

        let room = home
            .get_room_mut("спальня")
            .unwrap_or_else(|| panic!("Room with key 'спальня' not found"));
        if let SmartDevice::Outlet(outlet) = room
            .get_device_mut("розетка 1")
            .unwrap_or_else(|| panic!("Device with key 'розетка 1' not found"))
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
        let home = SmartHome::new(vec![(
            "кухня".to_string(),
            Room::new(vec![(
                "термометр 1".to_string(),
                SmartDevice::Thermometer(Thermometer::new(22.0)),
            )]),
        )]);
        let not_found_room = home.get_room("спальня");
        assert!(not_found_room.is_none());
    }

    #[test]
    fn test_add_room() {
        let mut home = SmartHome::new(vec![]);
        home.add_room("спальня".to_string(), Room::new(vec![]));
        assert!(home.get_room("спальня").is_some());
        assert_eq!(home.rooms.len(), 1);
    }

    #[test]
    fn test_remove_room() {
        let mut home = SmartHome::new(vec![("спальня".to_string(), Room::new(vec![]))]);
        assert!(home.remove_room("спальня").is_some());
        assert!(home.remove_room("спальня").is_none());
        assert!(home.rooms.is_empty());
    }

    #[test]
    fn test_get_room_device() {
        let home = SmartHome::new(vec![(
            "кухня".to_string(),
            Room::new(vec![(
                "термометр 1".to_string(),
                SmartDevice::Thermometer(Thermometer::new(22.0)),
            )]),
        )]);

        assert!(matches!(
            home.get_room_device("кухня".to_string(), "термометр 1".to_string()),
            Ok(SmartDevice::Thermometer(_))
        ));
    }

    #[test]
    fn test_get_room_device_room_not_found() {
        let home = SmartHome::new(vec![]);

        assert_eq!(
            home.get_room_device("кладовка".to_string(), "термометр 1".to_string())
                .unwrap_err(),
            GetDeviceError::RoomNotFound("кладовка".to_string())
        );
    }

    #[test]
    fn test_get_room_device_device_not_found() {
        let home = SmartHome::new(vec![("кухня".to_string(), Room::new(vec![]))]);

        assert_eq!(
            home.get_room_device("кухня".to_string(), "розетка 1".to_string())
                .unwrap_err(),
            GetDeviceError::DeviceNotFound {
                room: "кухня".to_string(),
                device: "розетка 1".to_string()
            }
        );
    }
}
